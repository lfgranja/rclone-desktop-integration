//! Adapter for the upstream proposal status contract (`cases` / `status`).
//!
//! The upstream endpoint (rclone issue #8779) is still unsettled: this module
//! is the single place where its vocabulary is absorbed into the canonical
//! model, so presentation never depends on it.

use rclone_domain::{PathStatus, StatusError};
use serde_json::Value;

use super::{build_status, invalid_config, percentage, required_string, state_for_key};

/// Decodes the upstream `cases` payload into canonical statuses.
///
/// # Errors
///
/// Returns [`StatusError::InvalidConfig`] when `cases` is missing, an entry
/// is not an object, `path`/`status` is not a string, or `percentage` is not a
/// number. An unrecognized `status` degrades to `CanonicalState::Unavailable`.
pub fn parse_upstream(value: &Value) -> Result<Vec<PathStatus>, StatusError> {
    let cases = value
        .get("cases")
        .and_then(Value::as_array)
        .ok_or_else(|| invalid_config("upstream payload must contain a 'cases' array"))?;

    cases
        .iter()
        .enumerate()
        .map(|(index, entry)| parse_entry(value, entry, index))
        .collect()
}

fn parse_entry(root: &Value, entry: &Value, index: usize) -> Result<PathStatus, StatusError> {
    let context = format!("cases[{index}]");
    if !entry.is_object() {
        return Err(invalid_config(format!("{context} must be an object")));
    }

    let path = required_string(entry, "path", &context)?;
    let status = required_string(entry, "status", &context)?;
    let state = state_for_key(status);
    let progress = percentage(entry, "percentage", &context)?;

    build_status(root, entry, None, path, state, progress, &context)
}
