//! Unmount queue commands (spec 015).

use tauri::State;

use crate::{dto::UnmountQueueDto, state::AppState};

/// Fixed, secret-free failure message for the whole-command error.
const UNAVAILABLE: &str = "vfs queue unavailable";

/// Read-only IPC command: pending uploads per mount, optionally for one remote.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the endpoint cannot list mounts
/// or VFS instances.
#[tauri::command]
pub async fn query_unmount_queue(
    state: State<'_, AppState>,
    name: Option<String>,
) -> Result<Vec<UnmountQueueDto>, String> {
    query_unmount_queue_impl(&state, name.as_deref()).await
}

/// Testable command body without Tauri runtime state.
///
/// # Errors
///
/// See [`query_unmount_queue`].
pub async fn query_unmount_queue_impl(
    state: &AppState,
    name: Option<&str>,
) -> Result<Vec<UnmountQueueDto>, String> {
    let mounts = state
        .list_mounts()
        .await
        .map_err(|_| UNAVAILABLE.to_owned())?;
    let vfs = state.vfs_list().await.map_err(|_| UNAVAILABLE.to_owned())?;
    let plan = rclone_domain::plan_mounts(&mounts, &vfs);
    let target = match name {
        Some(name) => Some(
            state
                .mount_point(name)
                .ok_or_else(|| "mount root is not configured".to_owned())?
                .to_string_lossy()
                .into_owned(),
        ),
        None => None,
    };
    let mut out = Vec::new();
    for entry in &plan {
        if entry.ambiguous() {
            continue;
        }
        if let Some(target) = &target {
            if entry.mount_point() != target {
                continue;
            }
        }
        // A mount with no observable queue contributes nothing: the UI must
        // not claim everything was saved.
        if let Ok(snapshot) = state.vfs_queue(Some(entry.fs())).await {
            out.push(UnmountQueueDto::new(
                entry.fs(),
                entry.mount_point(),
                &snapshot,
            ));
        }
    }
    Ok(out)
}

/// Brings one queued upload's expiry forward (spec 015).
///
/// # Errors
///
/// Returns a fixed, secret-free message when the endpoint cannot answer.
#[tauri::command]
pub async fn bring_upload_expiry_forward(
    state: State<'_, AppState>,
    id: i64,
) -> Result<(), String> {
    state
        .vfs_queue_set_expiry(id, 0)
        .await
        .map_err(|_| "unable to update upload expiry".to_owned())
}
