//! Translation between the two RC status payload shapes and the canonical model.
//!
//! Both adapters share the state priority table and the observation-metadata
//! extraction below, so semantically equivalent payloads produce identical
//! [`PathStatus`] values. Contract selection is external to presentation; see
//! [`RcContractConfig`].

pub mod config;
pub mod fork;
pub mod upstream;

pub use config::{RcContractConfig, RCLONE_RC_CONTRACT_ENV};
pub use fork::parse_fork;
pub use upstream::parse_upstream;

use rclone_domain::{CanonicalState, ManagedPath, PathStatus, StatusError};
use serde_json::Value;

/// Status keys in normative priority order (first match wins).
///
/// `remote_only` is listed last: the fork shape encodes it as `bytes`, and the
/// upstream shape encodes it as a `status` string.
pub(crate) const STATE_KEYS: [(&str, CanonicalState); 9] = [
    ("unmanaged", CanonicalState::Unmanaged),
    ("disconnected", CanonicalState::Disconnected),
    ("error", CanonicalState::Error),
    ("cache_restarting", CanonicalState::CacheRestarting),
    ("upload", CanonicalState::Uploading),
    ("pending", CanonicalState::PendingUpload),
    ("partial", CanonicalState::Partial),
    ("local", CanonicalState::LocalAvailable),
    ("remote_only", CanonicalState::RemoteOnly),
];

/// Builds the domain's common configuration error without exposing secrets.
pub(crate) fn invalid_config(detail: impl Into<String>) -> StatusError {
    StatusError::InvalidConfig {
        detail: detail.into(),
    }
}

/// Maps a status vocabulary entry to a canonical state.
///
/// Unknown strings degrade to [`CanonicalState::Unavailable`]; they never
/// panic and never make a presentation component depend on the contract.
pub(crate) fn state_for_key(key: &str) -> CanonicalState {
    let normalized = key.trim().to_ascii_lowercase().replace('-', "_");
    match normalized.as_str() {
        "unmanaged" | "not_managed" | "outside_mount" => CanonicalState::Unmanaged,
        "disconnected" => CanonicalState::Disconnected,
        "error" | "failed" => CanonicalState::Error,
        "cache_restarting" | "cache_restart" => CanonicalState::CacheRestarting,
        "upload" | "uploading" => CanonicalState::Uploading,
        "pending" | "pending_upload" | "queued" => CanonicalState::PendingUpload,
        "partial" => CanonicalState::Partial,
        "local" | "local_available" => CanonicalState::LocalAvailable,
        "remote_only" | "remote" | "bytes" => CanonicalState::RemoteOnly,
        _ => CanonicalState::Unavailable,
    }
}

/// Reads a required string field.
pub(crate) fn required_string<'a>(
    object: &'a Value,
    key: &str,
    context: &str,
) -> Result<&'a str, StatusError> {
    match object.get(key) {
        Some(Value::String(value)) => Ok(value.as_str()),
        _ => Err(invalid_config(format!("{context}.{key} must be a string"))),
    }
}

/// Reads an optional string field; `null` is treated as absent.
pub(crate) fn optional_string<'a>(
    object: &'a Value,
    key: &str,
    context: &str,
) -> Result<Option<&'a str>, StatusError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.as_str())),
        Some(_) => Err(invalid_config(format!("{context}.{key} must be a string"))),
    }
}

/// Reads a boolean flag, defaulting to `false` when absent or null.
pub(crate) fn flag(object: &Value, key: &str, context: &str) -> Result<bool, StatusError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(invalid_config(format!("{context}.{key} must be a boolean"))),
    }
}

/// Reads a non-negative integer, defaulting to `None` when absent or null.
pub(crate) fn optional_u64(
    object: &Value,
    key: &str,
    context: &str,
) -> Result<Option<u64>, StatusError> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => number.as_u64().map(Some).ok_or_else(|| {
            invalid_config(format!("{context}.{key} must be a non-negative integer"))
        }),
        Some(_) => Err(invalid_config(format!(
            "{context}.{key} must be a non-negative integer"
        ))),
    }
}

/// Reads progress, discarding invalid values instead of rejecting the payload.
///
/// Non-integers, negative numbers and values outside `0..=100` are treated as
/// "no progress". [`optional_u64`] stays strict for metadata that must be
/// exact. The domain retains progress only for upload-capable states.
pub(crate) fn percentage(object: &Value, key: &str) -> Option<u8> {
    match object.get(key) {
        Some(Value::Number(number)) => number
            .as_u64()
            .and_then(|value| u8::try_from(value).ok())
            .filter(|value| *value <= 100),
        _ => None,
    }
}

/// Reads a metadata field from the entry, then the nested detail object, then
/// the payload root, so both adapters see the same observation metadata.
fn first_string<'a>(
    entry: &'a Value,
    detail: &'a Value,
    root: &'a Value,
    key: &str,
    context: &str,
) -> Result<Option<&'a str>, StatusError> {
    if let Some(value) = optional_string(entry, key, context)? {
        return Ok(Some(value));
    }
    if let Some(value) = optional_string(detail, key, context)? {
        return Ok(Some(value));
    }
    optional_string(root, key, "payload")
}

fn first_u64(
    entry: &Value,
    detail: &Value,
    root: &Value,
    key: &str,
    context: &str,
) -> Result<Option<u64>, StatusError> {
    if let Some(value) = optional_u64(entry, key, context)? {
        return Ok(Some(value));
    }
    if let Some(value) = optional_u64(detail, key, context)? {
        return Ok(Some(value));
    }
    optional_u64(root, key, "payload")
}

fn first_bool(
    entry: &Value,
    detail: &Value,
    root: &Value,
    key: &str,
    context: &str,
) -> Result<Option<bool>, StatusError> {
    for (source, source_context) in [(entry, context), (detail, context), (root, "payload")] {
        // An explicit null is absent, not false: keep looking so a
        // lower-priority source can supply the observation.
        match source.get(key) {
            None | Some(Value::Null) => {}
            Some(_) => return flag(source, key, source_context).map(Some),
        }
    }
    Ok(None)
}

/// Builds a canonical status carrying all observation metadata.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_status(
    root: &Value,
    entry: &Value,
    detail: Option<&Value>,
    path: &str,
    state: CanonicalState,
    progress: Option<u8>,
    context: &str,
) -> Result<PathStatus, StatusError> {
    let null = Value::Null;
    let detail = detail.unwrap_or(&null);
    let mount_id = first_string(entry, detail, root, "mount_id", context)?
        .unwrap_or("")
        .to_owned();
    let observed_at = match first_u64(entry, detail, root, "observed_at", context)? {
        Some(value) => value,
        None => first_u64(entry, detail, root, "tick", context)?.unwrap_or(0),
    };
    let is_stale = first_bool(entry, detail, root, "stale", context)?.unwrap_or(false);
    let generation = first_u64(entry, detail, root, "generation", context)?.unwrap_or(0);

    Ok(PathStatus::with_observation(
        ManagedPath::new(path),
        mount_id,
        state,
        progress,
        observed_at,
        is_stale,
        generation,
    ))
}

/// Dispatches a payload to the externally selected adapter.
///
/// # Errors
///
/// Propagates [`StatusError::InvalidConfig`] when the payload does not match
/// the selected contract shape.
pub fn parse_contract(
    config: &RcContractConfig,
    value: &Value,
) -> Result<Vec<PathStatus>, StatusError> {
    match config {
        RcContractConfig::Fork => parse_fork(value),
        RcContractConfig::Upstream => parse_upstream(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn state_keys_declare_exact_priority_order() {
        assert_eq!(
            STATE_KEYS,
            [
                ("unmanaged", CanonicalState::Unmanaged),
                ("disconnected", CanonicalState::Disconnected),
                ("error", CanonicalState::Error),
                ("cache_restarting", CanonicalState::CacheRestarting),
                ("upload", CanonicalState::Uploading),
                ("pending", CanonicalState::PendingUpload),
                ("partial", CanonicalState::Partial),
                ("local", CanonicalState::LocalAvailable),
                ("remote_only", CanonicalState::RemoteOnly),
            ]
        );
    }

    #[test]
    fn first_bool_treats_null_as_absent() {
        let entry = json!({ "stale": null });
        let detail = json!({ "stale": true });
        let root = json!({ "stale": false });
        let empty = json!({});

        // A null at entry must not shadow a detail or root observation.
        assert_eq!(
            first_bool(&entry, &detail, &root, "stale", "test"),
            Ok(Some(true))
        );
        assert_eq!(
            first_bool(&entry, &empty, &root, "stale", "test"),
            Ok(Some(false))
        );
        assert_eq!(
            first_bool(&entry, &empty, &empty, "stale", "test"),
            Ok(None)
        );
    }

    #[test]
    fn bad_percentage_does_not_reject_payload() -> Result<(), StatusError> {
        let invalid = [
            json!("seventy"),
            json!(-1),
            json!(101.5),
            json!(101),
            json!(null),
        ];
        for bad in invalid {
            let payload = json!({
                "paths": [{
                    "path": "/mnt/drive/upload.txt",
                    "mount_id": "m1",
                    "statuses": { "upload": true, "percentage": bad }
                }]
            });
            let statuses = parse_fork(&payload)?;
            assert_eq!(statuses.len(), 1);
            assert_eq!(statuses[0].state(), CanonicalState::Uploading);
            assert_eq!(statuses[0].percentage(), None);
        }
        Ok(())
    }
}
