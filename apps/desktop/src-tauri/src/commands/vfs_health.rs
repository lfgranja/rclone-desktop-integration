//! Read-only per-mount VFS health command (spec 013).

use std::collections::BTreeMap;

use tauri::State;

use crate::{dto::VfsHealthDto, state::AppState};

/// Fixed, secret-free failure message for the whole-command error.
const UNAVAILABLE: &str = "vfs health unavailable";

/// Read-only IPC command: per-mount VFS cache and disk health.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the endpoint cannot list mounts
/// or VFS instances. Per-mount failures degrade to `unavailable` cards.
#[tauri::command]
pub async fn query_vfs_health(state: State<'_, AppState>) -> Result<Vec<VfsHealthDto>, String> {
    query_vfs_health_impl(&state).await
}

/// Testable command body without Tauri runtime state.
///
/// # Errors
///
/// See [`query_vfs_health`].
pub async fn query_vfs_health_impl(state: &AppState) -> Result<Vec<VfsHealthDto>, String> {
    let mounts = state
        .list_mounts()
        .await
        .map_err(|_| UNAVAILABLE.to_owned())?;
    let vfs = state.vfs_list().await.map_err(|_| UNAVAILABLE.to_owned())?;
    let plan = rclone_domain::plan_mounts(&mounts, &vfs);
    let mut counters = BTreeMap::new();
    let mut disk = BTreeMap::new();
    for entry in &plan {
        if entry.ambiguous() {
            continue;
        }
        if let Ok(value) = state.vfs_stats(entry.fs()).await {
            // SC-002: a disabled cache is never asked for disk usage, and an
            // empty path is never forwarded to core/du.
            if value.cache_mode() != rclone_domain::VfsCacheMode::Off {
                if let Some(path) = value.disk_cache_path().filter(|path| !path.is_empty()) {
                    if let Ok(usage) = state.disk_usage(path).await {
                        disk.insert(path.to_owned(), usage);
                    }
                }
            }
            counters.insert(entry.fs().to_owned(), value);
        }
    }
    Ok(rclone_domain::assemble(&plan, &counters, &disk)
        .iter()
        .map(VfsHealthDto::from)
        .collect())
}
