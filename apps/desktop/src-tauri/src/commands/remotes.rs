//! Lifecycle projection command for one rclone remote.
//!
//! Inputs come from the erased RC bridge and the existing status pipeline on
//! the same `AppState`. The outcome is computed by the pure domain projection;
//! no RC mutation, shell-out or persisted operational state is involved.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use rclone_domain::{project_lifecycle, ManagedPath, RemoteConfig, RemoteLifecycle};
use tauri::State;

use crate::state::AppState;

/// The pinned `RcClient` port exposes remote names but not their provider.
/// The RC daemon itself is the only provider known to this client, so this
/// non-empty label keeps the projected configuration valid without inventing
/// an endpoint, spawning rclone or reading credential material.
const RC_PROVIDER: &str = "rclone";

/// Lifecycle of one remote, derived from its RC configuration and the current
/// status observations for its mount.
///
/// # Errors
///
/// Returns an error when the RC endpoint fails exposure validation, when
/// remotes cannot be listed, or when this `AppState` has no RC bridge. Every
/// message is fixed text: no endpoint, credential or parameter value crosses
/// the IPC boundary.
#[tauri::command]
pub async fn remote_lifecycle(
    state: State<'_, AppState>,
    name: String,
    paths: Vec<String>,
) -> Result<String, String> {
    remote_lifecycle_impl(&state, name, paths).await
}

/// Testable command body without the Tauri runtime state wrapper.
///
/// # Errors
///
/// See [`remote_lifecycle`]. Failures carry only fixed, secret-free strings.
pub async fn remote_lifecycle_impl(
    state: &AppState,
    name: String,
    paths: Vec<String>,
) -> Result<String, String> {
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;

    let remotes = state
        .list_remotes()
        .await
        .map_err(|_| "unable to list rclone remotes".to_owned())?;
    // An unknown name means there is no configuration to project, which the
    // domain classifies as Invalid ahead of every observation.
    let config = if remotes.contains(&name) {
        Some(RemoteConfig::new(name, RC_PROVIDER, BTreeMap::new()))
    } else {
        None
    };

    let now = now_ms();
    let managed = paths.into_iter().map(ManagedPath::new).collect::<Vec<_>>();
    let mut statuses = state.query(&managed, now).await;

    // The status service already returns only current, managed observations.
    // The first carrying a mount id anchors the mount; the remaining entries
    // form the VFS sample. Caller ordering makes the choice deterministic.
    let mount = statuses
        .iter()
        .position(|status| status.is_current_as_of(now) && !status.mount_id().is_empty())
        .map(|index| statuses.remove(index));

    let outcome = project_lifecycle(config.as_ref(), mount.as_ref(), &statuses, now);
    Ok(lifecycle_name(outcome).to_owned())
}

fn lifecycle_name(outcome: RemoteLifecycle) -> &'static str {
    match outcome {
        RemoteLifecycle::Invalid => "Invalid",
        RemoteLifecycle::Connected => "Connected",
        RemoteLifecycle::Disconnected => "Disconnected",
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}
