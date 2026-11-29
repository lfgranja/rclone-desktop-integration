//! Adapter for the rclone fork status contract (`paths` / `statuses`).
//!
//! This shape is one of two interchangeable contracts, never a stable API.
//! All conversion to the canonical model happens here, in the access layer.

use rclone_domain::{CanonicalState, PathStatus, StatusError};
use serde_json::Value;

use super::{
    build_status, flag, invalid_config, optional_string, percentage, required_string,
    state_for_key, STATE_KEYS,
};

/// Decodes the fork `paths`/`statuses` payload into canonical statuses.
///
/// # Errors
///
/// Returns [`StatusError::InvalidConfig`] when `paths` is missing, an entry
/// is not an object, `path` is not a string, `statuses` is not an object or a
/// known field has the wrong type.
pub fn parse_fork(value: &Value) -> Result<Vec<PathStatus>, StatusError> {
    let paths = value
        .get("paths")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_config("fork payload must contain a 'paths' array"))?;

    paths
        .iter()
        .enumerate()
        .map(|(index, entry)| parse_entry(value, entry, index))
        .collect()
}

fn parse_entry(root: &Value, entry: &Value, index: usize) -> Result<PathStatus, StatusError> {
    let context = format!("paths[{index}]");
    if !entry.is_object() {
        return Err(invalid_config(format!("{context} must be an object")));
    }

    let path = required_string(entry, "path", &context)?;
    let empty = Value::Object(serde_json::Map::new());
    let statuses = entry.get("statuses").unwrap_or(&empty);
    if !statuses.is_object() {
        return Err(invalid_config(format!(
            "{context}.statuses must be an object"
        )));
    }

    let state = state_from_statuses(statuses, &context)?;
    let progress = percentage(statuses, "percentage", &context)?.or(percentage(
        entry,
        "percentage",
        &context,
    )?);

    build_status(root, entry, Some(statuses), path, state, progress, &context)
}

/// Applies the shared state priority to the fork flag vocabulary.
fn state_from_statuses(statuses: &Value, context: &str) -> Result<CanonicalState, StatusError> {
    for (key, state) in STATE_KEYS {
        // `remote_only` has no boolean flag in the fork vocabulary; it is
        // carried by `bytes` (or an explicit `status` string) below.
        if key == "remote_only" {
            continue;
        }
        if flag(statuses, key, context)? {
            return Ok(state);
        }
    }

    if let Some(status) = optional_string(statuses, "status", context)? {
        return Ok(state_for_key(status));
    }
    if flag(statuses, "remote_only", context)? || bytes_indicate_remote_only(statuses, context)? {
        return Ok(CanonicalState::RemoteOnly);
    }

    Ok(CanonicalState::Unavailable)
}

/// `bytes` is true (or a positive byte count) only for remote-only files;
/// `false`, `0` and absence mean no remote-only observation.
fn bytes_indicate_remote_only(statuses: &Value, context: &str) -> Result<bool, StatusError> {
    match statuses.get("bytes") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        Some(Value::Number(number)) => Ok(number.as_u64().is_some_and(|bytes| bytes > 0)),
        Some(_) => Err(invalid_config(format!(
            "{context}.statuses.bytes must be a boolean or a non-negative integer"
        ))),
    }
}
