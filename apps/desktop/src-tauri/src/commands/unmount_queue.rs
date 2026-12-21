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
    let prefix = match name {
        Some(name) if !name.trim().is_empty() => Some(format!("{}:", name.trim())),
        Some(_) => return Err("remote name is required".to_owned()),
        None => None,
    };
    let mut out = Vec::new();
    for entry in &plan {
        if entry.ambiguous() {
            continue;
        }
        if !belongs_to(entry.fs(), prefix.as_deref()) {
            continue;
        }
        // A mount with no observable queue contributes an unobservable entry:
        // the UI must not claim everything was saved, and a drain must wait.
        match state.vfs_queue(Some(entry.fs())).await {
            Ok(snapshot) => {
                if rclone_domain::prompt_for(Some(&snapshot)) == rclone_domain::UnmountPrompt::Warn
                {
                    out.push(UnmountQueueDto::new(
                        entry.fs(),
                        entry.mount_point(),
                        &snapshot,
                    ));
                }
            }
            Err(_) => out.push(UnmountQueueDto::unobservable(
                entry.fs(),
                entry.mount_point(),
            )),
        }
    }
    Ok(out)
}

/// Whether an fs belongs to the named remote (`demo:` never matches `demo2:`).
fn belongs_to(fs: &str, prefix: Option<&str>) -> bool {
    prefix.is_none_or(|prefix| fs.starts_with(prefix))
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

#[cfg(test)]
mod tests {
    use super::belongs_to;

    #[test]
    fn remote_prefix_never_matches_a_longer_name() {
        assert!(belongs_to("demo:/mnt", Some("demo:")));
        assert!(!belongs_to("demo2:/mnt", Some("demo:")));
        assert!(belongs_to("anything", None));
    }
}
