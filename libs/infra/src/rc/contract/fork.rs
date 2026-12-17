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

/// Decodes the fork payload into canonical statuses.
///
/// Two shapes are accepted, `paths` first (legacy: `paths[].statuses` with
/// boolean flags), then `statuses` (current daemon: `statuses[]` with
/// `path`, `local`, `upload`, `bytes` and an optional `error` object).
///
/// # Errors
///
/// Returns [`StatusError::InvalidConfig`] when neither array is present, an
/// entry is not an object, `path` is not a string or a nested `statuses` is
/// not an object. Invalid `percentage` values are ignored, never rejected.
pub fn parse_fork(value: &Value) -> Result<Vec<PathStatus>, StatusError> {
    // Legacy fork shape: `paths[].statuses` with boolean flags.
    if let Some(paths) = value.get("paths").and_then(Value::as_array) {
        return paths
            .iter()
            .enumerate()
            .map(|(index, entry)| parse_entry(value, entry, index))
            .collect();
    }
    // Current fork shape (rclone fork `vfs/file-status`): `statuses[]` with
    // `path`, `local`, `upload`, `bytes` and an optional `error` object.
    if let Some(statuses) = value.get("statuses").and_then(Value::as_array) {
        return statuses
            .iter()
            .enumerate()
            .map(|(index, entry)| parse_current_entry(value, entry, index))
            .collect();
    }
    Err(invalid_config(
        "fork payload must contain a 'paths' or 'statuses' array",
    ))
}

/// Parses one entry of the current fork `statuses[]` payload.
fn parse_current_entry(
    root: &Value,
    entry: &Value,
    index: usize,
) -> Result<PathStatus, StatusError> {
    let context = format!("statuses[{index}]");
    if !entry.is_object() {
        return Err(invalid_config(format!("{context} must be an object")));
    }

    let path = required_string(entry, "path", &context)?;

    if let Some(error) = entry.get("error") {
        let code = error.get("code").and_then(Value::as_str).unwrap_or("");
        let state = if code == "outside_any_mount" {
            CanonicalState::Unmanaged
        } else {
            CanonicalState::Unavailable
        };
        return build_status(root, entry, Some(entry), path, state, None, &context);
    }

    let local = entry.get("local").and_then(Value::as_str).unwrap_or("");
    let upload = entry.get("upload").and_then(Value::as_str).unwrap_or("");
    let bytes = entry.get("bytes").cloned().unwrap_or(Value::Null);
    let total_held = bytes.get("total_held").and_then(Value::as_u64);
    let total_size = bytes.get("total_size").and_then(Value::as_u64);

    let state = current_state(local, upload);
    let progress = progress_from_bytes(state, total_held, total_size);

    build_status(root, entry, Some(entry), path, state, progress, &context)
}

/// Maps the current fork `local`/`upload` vocabulary onto the canonical states.
fn current_state(local: &str, upload: &str) -> CanonicalState {
    match upload {
        "uploading" => return CanonicalState::Uploading,
        "awaiting_upload" => return CanonicalState::PendingUpload,
        "upload_failed" => return CanonicalState::Error,
        _ => {}
    }
    match local {
        "fully_held" => CanonicalState::LocalAvailable,
        "partly_held" => CanonicalState::Partial,
        "download_failed" => CanonicalState::Error,
        // The daemon reports a missing path as an `error` entry, so
        // `not_held` means the file exists remotely even when the size is
        // zero or not determinable (empty file, unknown node size).
        "not_held" => CanonicalState::RemoteOnly,
        _ => CanonicalState::Unavailable,
    }
}

/// Derives upload progress only while the upload is actually running:
/// staged bytes of a pending upload are not upload progress.
fn progress_from_bytes(
    state: CanonicalState,
    total_held: Option<u64>,
    total_size: Option<u64>,
) -> Option<u8> {
    if state != CanonicalState::Uploading {
        return None;
    }
    let size = total_size?;
    if size == 0 {
        return None;
    }
    let held = total_held.unwrap_or(0).min(size);
    let percentage = held.saturating_mul(100) / size;
    Some(u8::try_from(percentage.min(100)).unwrap_or(100))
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
    let progress = percentage(statuses, "percentage").or(percentage(entry, "percentage"));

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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn competing_flags_resolve_in_state_keys_order() -> Result<(), String> {
        let mut statuses = json!({
            "unmanaged": true,
            "disconnected": true,
            "error": true,
            "cache_restarting": true,
            "upload": true,
            "pending": true,
            "partial": true,
            "local": true,
            "remote_only": true,
        });

        for (key, expected) in STATE_KEYS {
            assert_eq!(state_from_statuses(&statuses, "test"), Ok(expected));
            let _ = statuses
                .as_object_mut()
                .ok_or_else(|| "fixture must be an object".to_owned())?
                .remove(key);
        }
        assert_eq!(
            state_from_statuses(&statuses, "test"),
            Ok(CanonicalState::Unavailable)
        );
        Ok(())
    }

    #[test]
    fn current_statuses_shape_maps_local_and_upload() -> Result<(), String> {
        let value = json!({
            "statuses": [
                {"path": "/mnt/a/full.txt", "local": "fully_held", "upload": "not_tracked",
                 "bytes": {"total_held": 10, "total_size": 10, "unbroken_run": 0}},
                {"path": "/mnt/a/remote.txt", "local": "not_held", "upload": "not_tracked",
                 "bytes": {"total_held": 0, "total_size": 42, "unbroken_run": 0}},
                {"path": "/mnt/a/up.txt", "local": "partly_held", "upload": "uploading",
                 "bytes": {"total_held": 25, "total_size": 100, "unbroken_run": 0}},
                {"path": "/mnt/a/pending.txt", "local": "fully_held", "upload": "awaiting_upload",
                 "bytes": {"total_held": 100, "total_size": 100, "unbroken_run": 0}},
                {"path": "/mnt/a/failed.txt", "local": "fully_held", "upload": "upload_failed",
                 "bytes": {"total_held": 1, "total_size": 2, "unbroken_run": 0}},
                {"path": "/mnt/a/outside.txt",
                 "error": {"code": "outside_any_mount", "message": "nope"}},
                {"path": "/mnt/a/partial.txt", "local": "partly_held", "upload": "not_tracked",
                 "bytes": {"total_held": 1, "total_size": 2, "unbroken_run": 0}},
                {"path": "/mnt/a/download-failed.txt", "local": "download_failed",
                 "upload": "not_tracked", "bytes": {}},
                {"path": "/mnt/a/empty-remote.txt", "local": "not_held", "upload": "not_tracked",
                 "bytes": {"total_held": 0, "total_size": 0, "unbroken_run": 0}},
                {"path": "/mnt/a/underivable.txt", "local": "underivable",
                 "upload": "not_tracked", "bytes": {}},
                {"path": "/mnt/a/not-regular.txt", "local": "not_regular_file",
                 "upload": "not_tracked", "bytes": {}},
                {"path": "/mnt/a/not-found.txt",
                 "error": {"code": "not_found", "message": "missing"}},
            ]
        });

        let statuses = parse_fork(&value).map_err(|error| format!("{error:?}"))?;
        let states: Vec<_> = statuses.iter().map(PathStatus::state).collect();
        assert_eq!(
            states,
            [
                CanonicalState::LocalAvailable,
                CanonicalState::RemoteOnly,
                CanonicalState::Uploading,
                CanonicalState::PendingUpload,
                CanonicalState::Error,
                CanonicalState::Unmanaged,
                CanonicalState::Partial,
                CanonicalState::Error,
                CanonicalState::RemoteOnly,
                CanonicalState::Unavailable,
                CanonicalState::Unavailable,
                CanonicalState::Unavailable,
            ]
        );
        assert_eq!(statuses[2].percentage(), Some(25));
        assert_eq!(statuses[3].percentage(), None);
        assert_eq!(statuses[0].percentage(), None);
        Ok(())
    }
}
