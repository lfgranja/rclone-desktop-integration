//! Cross-format conformance suite for the two ADAPT status contracts.
//!
//! The three JSON fixtures beside this file are compiled in with `include_str!`:
//! no network, no clock and no IO outside those fixtures is performed. Both
//! contract adapters must turn the equivalent payloads into the exact same
//! twenty canonical `PathStatus` values, in the order declared by `cases.json`.

use std::path::Path;

use rclone_domain::{CanonicalState, PathStatus};
use rclone_infra::rc::contract::{parse_contract, parse_fork, parse_upstream, RcContractConfig};

const CASES: &str = include_str!("cases.json");
const FORK: &str = include_str!("status_fork.json");
const UPSTREAM: &str = include_str!("status_upstream.json");

/// Decodes one embedded JSON document.
fn decode(source: &str, label: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(source).map_err(|error| format!("{label}: invalid JSON: {error}"))
}

/// Parses a fixture through the externally selected contract adapter.
fn via_contract(
    value: &serde_json::Value,
    config: RcContractConfig,
    label: &str,
) -> Result<Vec<PathStatus>, String> {
    parse_contract(&config, value).map_err(|error| format!("{label}: parse failed: {error}"))
}

/// One expected observation declared in `cases.json`, including its metadata.
struct ExpectedCase {
    id: String,
    path: String,
    mount_id: String,
    state: CanonicalState,
    percentage: Option<u8>,
    stale: bool,
    observed_at: u64,
    generation: u64,
}

/// Maps the canonical state names used in `cases.json` to the domain enum.
fn state_from_name(name: &str) -> Option<CanonicalState> {
    match name {
        "LocalAvailable" => Some(CanonicalState::LocalAvailable),
        "RemoteOnly" => Some(CanonicalState::RemoteOnly),
        "Partial" => Some(CanonicalState::Partial),
        "PendingUpload" => Some(CanonicalState::PendingUpload),
        "Uploading" => Some(CanonicalState::Uploading),
        "Error" => Some(CanonicalState::Error),
        "Unavailable" => Some(CanonicalState::Unavailable),
        "Disconnected" => Some(CanonicalState::Disconnected),
        "CacheRestarting" => Some(CanonicalState::CacheRestarting),
        "Unmanaged" => Some(CanonicalState::Unmanaged),
        _ => None,
    }
}

/// Reads a required object field without panicking.
fn field<'a>(
    value: &'a serde_json::Value,
    key: &str,
    label: &str,
) -> Result<&'a serde_json::Value, String> {
    value
        .get(key)
        .ok_or_else(|| format!("{label}: missing field '{key}'"))
}

/// Reads a required string field without panicking.
fn string_field(value: &serde_json::Value, key: &str, label: &str) -> Result<String, String> {
    field(value, key, label)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("{label}: field '{key}' must be a string"))
}

/// Reads a required unsigned integer field without panicking.
fn u64_field(value: &serde_json::Value, key: &str, label: &str) -> Result<u64, String> {
    field(value, key, label)?
        .as_u64()
        .ok_or_else(|| format!("{label}: field '{key}' must be a non-negative integer"))
}

/// Reads a required boolean field without panicking.
fn bool_field(value: &serde_json::Value, key: &str, label: &str) -> Result<bool, String> {
    field(value, key, label)?
        .as_bool()
        .ok_or_else(|| format!("{label}: field '{key}' must be a boolean"))
}

/// Reads all twenty expected cases from the canonical fixture.
fn expected_cases(root: &serde_json::Value) -> Result<Vec<ExpectedCase>, String> {
    let cases = field(root, "cases", "cases.json")?
        .as_array()
        .ok_or_else(|| "cases.json: field 'cases' must be an array".to_owned())?;

    cases
        .iter()
        .enumerate()
        .map(|(index, case)| {
            let label = format!("cases.json case #{index}");
            let id = string_field(case, "id", &label)?;
            let path = string_field(case, "path", &label)?;
            let expected = field(case, "expected", &label)?;
            let mount_id = string_field(expected, "mount_id", &label)?;
            let name = string_field(expected, "state", &label)?;
            let state = state_from_name(&name)
                .ok_or_else(|| format!("{label}: unknown canonical state '{name}'"))?;
            let raw_percentage = field(expected, "percentage", &label)?;
            let percentage =
                if raw_percentage.is_null() {
                    None
                } else {
                    let number = raw_percentage.as_u64().ok_or_else(|| {
                        format!("{label}: field 'percentage' must be an integer or null")
                    })?;
                    Some(u8::try_from(number).map_err(|_| {
                        format!("{label}: field 'percentage' must be within 0..=100")
                    })?)
                };
            Ok(ExpectedCase {
                id,
                path,
                mount_id,
                state,
                percentage,
                stale: bool_field(expected, "stale", &label)?,
                observed_at: u64_field(expected, "observed_at", &label)?,
                generation: u64_field(expected, "generation", &label)?,
            })
        })
        .collect()
}

/// Compares one adapter's output field by field with the canonical fixture.
fn check_vector(
    label: &str,
    statuses: &[PathStatus],
    expected: &[ExpectedCase],
    expected_tick: u64,
) -> Result<(), String> {
    if statuses.len() != expected.len() {
        return Err(format!(
            "{label}: expected {} statuses, got {}",
            expected.len(),
            statuses.len()
        ));
    }
    for (status, case) in statuses.iter().zip(expected) {
        let where_ = format!("{label} [{}]", case.id);
        if status.path().as_path() != Path::new(&case.path) {
            return Err(format!("{where_}: path mismatch"));
        }
        if status.mount_id() != case.mount_id {
            return Err(format!("{where_}: mount id mismatch"));
        }
        if status.state() != case.state {
            return Err(format!("{where_}: canonical state mismatch"));
        }
        if status.percentage() != case.percentage {
            return Err(format!("{where_}: percentage mismatch"));
        }
        if status.stale() != case.stale {
            return Err(format!("{where_}: stale mismatch"));
        }
        if status.observed_at() != case.observed_at {
            return Err(format!("{where_}: observed_at mismatch"));
        }
        if status.generation() != case.generation {
            return Err(format!("{where_}: generation mismatch"));
        }
        let presentable = status.is_current_as_of(expected_tick);
        if presentable == case.stale {
            return Err(format!(
                "{where_}: is_current_as_of({expected_tick}) = {presentable}, expected {}",
                !case.stale
            ));
        }
    }
    Ok(())
}

/// SC-004: 20 cases, two formats, one canonical result, no observable diff.
#[test]
fn both_contracts_converge_on_twenty_canonical_statuses() -> Result<(), String> {
    let cases_root = decode(CASES, "cases.json")?;
    let expected_tick = u64_field(&cases_root, "expected_tick", "cases.json")?;
    let cases = expected_cases(&cases_root)?;
    if cases.len() != 20 {
        return Err(format!(
            "cases.json: expected 20 cases, got {}",
            cases.len()
        ));
    }

    let fork_value = decode(FORK, "status_fork.json")?;
    let upstream_value = decode(UPSTREAM, "status_upstream.json")?;

    let fork = via_contract(&fork_value, RcContractConfig::Fork, "fork")?;
    let upstream = via_contract(&upstream_value, RcContractConfig::Upstream, "upstream")?;

    // The direct adapters and the configuration-driven dispatcher must agree.
    let fork_direct = parse_fork(&fork_value).map_err(|error| format!("fork: {error}"))?;
    let upstream_direct =
        parse_upstream(&upstream_value).map_err(|error| format!("upstream: {error}"))?;
    if fork != fork_direct || upstream != upstream_direct {
        return Err("direct adapter and dispatcher disagree".to_owned());
    }

    check_vector("fork", &fork, &cases, expected_tick)?;
    check_vector("upstream", &upstream, &cases, expected_tick)?;
    if fork != upstream {
        return Err("fork and upstream canonical vectors differ".to_owned());
    }

    println!("CONFORMANCE fork: 20/20 PASS");
    println!("CONFORMANCE upstream: 20/20 PASS");
    println!("CONFORMANCE fork == upstream: 20/20 PASS (no observable difference)");
    Ok(())
}
