//! Adapter for the upstream proposal status contract (`cases` / `status`).
//!
//! The upstream endpoint (rclone issue #8779) is still unsettled: this module
//! is the single place where its vocabulary is absorbed into the canonical
//! model, so presentation never depends on it. Both the flat `status` shape
//! and the nested `vfs/dir-status` object are accepted.

use rclone_domain::{PathStatus, StatusError};
use serde_json::Value;

use super::{build_status, invalid_config, percentage, required_string, state_for_key};

/// Decodes the upstream `cases` payload into canonical statuses.
///
/// Each entry carries `status` and `percentage` either directly (flat shape)
/// or inside a `vfs/dir-status` object (nested shape). Mount and observation
/// metadata stay on the entry, so both shapes produce the same canonical
/// status.
///
/// # Errors
///
/// Returns [`StatusError::InvalidConfig`] when `cases` is missing, an entry
/// is not an object, `path`/`status` is not a string, or `vfs/dir-status` is
/// present but not an object. Invalid `percentage` values are ignored. An
/// unrecognized `status` degrades to `CanonicalState::Unavailable`.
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
    // The nested object carries the status vocabulary; mount and observation
    // metadata stay on the entry and are resolved by `build_status`.
    let detail = entry.get("vfs/dir-status");
    let status_object = match detail {
        Some(value @ Value::Object(_)) => value,
        Some(_) => {
            return Err(invalid_config(format!(
                "{context}.vfs/dir-status must be an object"
            )))
        }
        None => entry,
    };
    let status = required_string(status_object, "status", &context)?;
    let state = state_for_key(status);
    let progress = percentage(status_object, "percentage");

    build_status(root, entry, detail, path, state, progress, &context)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rclone_domain::CanonicalState;
    use serde_json::json;

    #[test]
    fn nested_dir_status_matches_flat_shape() -> Result<(), StatusError> {
        let nested = parse_upstream(&json!({
            "cases": [{
                "path": "/mnt/drive/upload.txt",
                "mount_id": "mount-7",
                "vfs/dir-status": { "status": "uploading", "percentage": 40 },
                "stale": false,
                "observed_at": 7,
                "generation": 9
            }]
        }))?;
        let flat = parse_upstream(&json!({
            "cases": [{
                "path": "/mnt/drive/upload.txt",
                "mount_id": "mount-7",
                "status": "uploading",
                "percentage": 40,
                "stale": false,
                "observed_at": 7,
                "generation": 9
            }]
        }))?;

        assert_eq!(nested, flat);
        assert_eq!(nested.len(), 1);
        let status = &nested[0];
        assert_eq!(status.state(), CanonicalState::Uploading);
        assert_eq!(status.mount_id(), "mount-7");
        assert_eq!(status.percentage(), Some(40));
        assert_eq!(status.observed_at(), 7);
        assert!(!status.stale());
        assert_eq!(status.generation(), 9);
        Ok(())
    }

    #[test]
    fn malformed_nested_dir_status_is_rejected() {
        let payload = json!({
            "cases": [{ "path": "/mnt/drive/upload.txt", "vfs/dir-status": "uploading" }]
        });
        assert!(parse_upstream(&payload).is_err());
    }
}
