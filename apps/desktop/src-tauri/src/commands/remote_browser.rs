//! Remote browser commands (spec 020).
//!
//! The app drives rclone through the RC API and shows the result; it never
//! implements its own sync engine (FR-010). Destructive operations are
//! confirmed in the UI before these commands are called.

use tauri::State;

use crate::{
    commands::remotes::validate_remote_name,
    dto::RemoteEntryDto,
    state::AppState,
};

/// Fixed, secret-free failure messages.
const LIST_FAILED: &str = "unable to list the remote";
const OPERATION_FAILED: &str = "unable to run the remote operation";
const INVALID_PATH: &str = "invalid remote path";

/// Validates the remote name and normalizes the path under it.
fn target(remote: &str, path: &str) -> Result<(String, String), String> {
    let remote = validate_remote_name(remote)?;
    let relative = rclone_domain::normalize_relative_path(path)
        .ok_or_else(|| INVALID_PATH.to_owned())?;
    Ok((format!("{remote}:"), relative))
}

/// IPC command: lists one directory of a remote.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon cannot list the directory.
#[tauri::command]
pub async fn list_remote_entries(
    state: State<'_, AppState>,
    remote: String,
    path: String,
) -> Result<Vec<RemoteEntryDto>, String> {
    let (fs, relative) = target(&remote, &path)?;
    let entries = state
        .operations_list(&fs, &relative)
        .await
        .map_err(|_| LIST_FAILED.to_owned())?;
    Ok(entries.iter().map(RemoteEntryDto::from).collect())
}

/// IPC command: creates a directory on a remote.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon refuses.
#[tauri::command]
pub async fn remote_mkdir(
    state: State<'_, AppState>,
    remote: String,
    path: String,
) -> Result<(), String> {
    let (fs, relative) = target(&remote, &path)?;
    state
        .operations_mkdir(&fs, &relative)
        .await
        .map_err(|_| OPERATION_FAILED.to_owned())
}

/// IPC command: moves one item inside a remote (confirm in the UI first).
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon refuses.
#[tauri::command]
pub async fn remote_move(
    state: State<'_, AppState>,
    remote: String,
    src: String,
    dst: String,
) -> Result<(), String> {
    let (fs, src) = target(&remote, &src)?;
    let (_, dst) = target(&remote, &dst)?;
    state
        .operations_movefile(&fs, &src, &fs, &dst)
        .await
        .map_err(|_| OPERATION_FAILED.to_owned())
}

/// IPC command: deletes one item of a remote (confirm in the UI first).
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon refuses.
#[tauri::command]
pub async fn remote_delete(
    state: State<'_, AppState>,
    remote: String,
    path: String,
) -> Result<(), String> {
    let (fs, relative) = target(&remote, &path)?;
    state
        .operations_delete(&fs, &relative)
        .await
        .map_err(|_| OPERATION_FAILED.to_owned())
}

/// IPC command: starts an asynchronous copy between two remote paths.
///
/// The job is followed by the transfers panel; this command returns as soon as
/// the daemon accepts it.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon refuses.
#[tauri::command]
pub async fn remote_copy(
    state: State<'_, AppState>,
    remote: String,
    src: String,
    dst_remote: String,
    dst: String,
) -> Result<(), String> {
    let (src_fs, src) = target(&remote, &src)?;
    let (dst_fs, dst) = target(&dst_remote, &dst)?;
    state
        .sync_copy_async(&format!("{src_fs}{src}"), &format!("{dst_fs}{dst}"))
        .await
        .map_err(|_| OPERATION_FAILED.to_owned())
}
