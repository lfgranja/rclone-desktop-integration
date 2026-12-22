//! File-maintenance commands (spec 021).
//!
//! Read-only reports plus the revocation of a public link the app created.
//! The app drives rclone through the RC API and shows the result.

use tauri::State;

use crate::{
    commands::remotes::validate_remote_name,
    dto::{CheckReportDto, HashLineDto, PathMeasureDto},
    state::AppState,
};

/// Fixed, secret-free failure messages.
const CHECK_FAILED: &str = "unable to verify the paths";
const HASHSUM_FAILED: &str = "unable to hash the path";
const SIZE_FAILED: &str = "unable to measure the path";
const UNLINK_FAILED: &str = "unable to revoke the public link";
const INVALID_PATH: &str = "invalid remote path";

/// Validates the remote name and normalizes the path under it.
fn target(remote: &str, path: &str) -> Result<(String, String), String> {
    let remote = validate_remote_name(remote)?;
    let relative =
        rclone_domain::normalize_relative_path(path).ok_or_else(|| INVALID_PATH.to_owned())?;
    Ok((format!("{remote}:{relative}"), relative))
}

/// IPC command: verifies a source path against a destination path.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon cannot run the check.
#[tauri::command]
pub async fn verify_remote_paths(
    state: State<'_, AppState>,
    remote: String,
    src: String,
    dst_remote: String,
    dst: String,
) -> Result<CheckReportDto, String> {
    let (src_fs, _) = target(&remote, &src)?;
    let (dst_fs, _) = target(&dst_remote, &dst)?;
    let report = state
        .operations_check(&src_fs, &dst_fs)
        .await
        .map_err(|_| CHECK_FAILED.to_owned())?;
    Ok(CheckReportDto::from(&report))
}

/// IPC command: hashes one path with an announced hash type.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon cannot hash it.
#[tauri::command]
pub async fn hash_remote_path(
    state: State<'_, AppState>,
    remote: String,
    path: String,
    hash_type: String,
) -> Result<Vec<HashLineDto>, String> {
    let (fs, _) = target(&remote, &path)?;
    let lines = state
        .operations_hashsum(&fs, hash_type.trim())
        .await
        .map_err(|_| HASHSUM_FAILED.to_owned())?;
    Ok(lines.iter().map(HashLineDto::from).collect())
}

/// IPC command: measures one path.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon cannot measure it.
#[tauri::command]
pub async fn measure_remote_path(
    state: State<'_, AppState>,
    remote: String,
    path: String,
) -> Result<PathMeasureDto, String> {
    let (fs, _) = target(&remote, &path)?;
    let measure = state
        .operations_size(&fs)
        .await
        .map_err(|_| SIZE_FAILED.to_owned())?;
    Ok(PathMeasureDto::from(measure))
}

/// IPC command: revokes the public link of one item.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid remote/path or when the
/// daemon cannot revoke the link.
#[tauri::command]
pub async fn revoke_public_link(
    state: State<'_, AppState>,
    remote: String,
    path: String,
) -> Result<(), String> {
    let (fs, relative) = target(&remote, &path)?;
    state
        .public_link_unlink(&fs, &relative)
        .await
        .map_err(|_| UNLINK_FAILED.to_owned())
}
