//! Remote-management read commands for the Tauri bridge.
//!
//! These commands expose read-only RC operations and pure lifecycle
//! projection on the same `AppState`. No RC mutation, shell-out, credential
//! material or persisted operational state crosses the IPC boundary.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use rclone_domain::{
    project_lifecycle, project_remote_lifecycles, ManagedPath, RemoteConfig, RemoteLifecycle,
};
use tauri::State;

use crate::dto::RemoteLifecycleDto;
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

/// Lists configured rclone remote names through the read-only RC bridge.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the RC endpoint is invalid, the
/// bridge is unavailable, or remotes cannot be listed.
#[tauri::command]
pub async fn list_remotes(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    list_remotes_impl(&state).await
}

/// Testable command body for [`list_remotes`].
///
/// # Errors
///
/// See [`list_remotes`]. Failures carry only fixed, secret-free strings.
pub async fn list_remotes_impl(state: &AppState) -> Result<Vec<String>, String> {
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    state
        .list_remotes()
        .await
        .map_err(|_| "unable to list rclone remotes".to_owned())
}

/// Lists every configured remote with its projected mount lifecycle.
///
/// The projection is pure: configured remotes are paired with the mounts the
/// endpoint currently reports. Nothing is executed, persisted or read from a
/// credential store.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the RC endpoint is invalid, the
/// bridge is unavailable, or remotes or mounts cannot be listed.
#[tauri::command]
pub async fn remote_lifecycles(
    state: State<'_, AppState>,
) -> Result<Vec<RemoteLifecycleDto>, String> {
    remote_lifecycles_impl(&state).await
}

/// Testable command body for [`remote_lifecycles`].
///
/// # Errors
///
/// See [`remote_lifecycles`]. Failures carry only fixed, secret-free strings.
pub async fn remote_lifecycles_impl(state: &AppState) -> Result<Vec<RemoteLifecycleDto>, String> {
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;

    let remotes = state
        .list_remotes()
        .await
        .map_err(|_| "unable to list rclone remotes".to_owned())?;
    let mounts = state
        .list_mounts()
        .await
        .map_err(|_| "unable to list rclone mounts".to_owned())?;

    Ok(project_remote_lifecycles(&remotes, &mounts)
        .iter()
        .map(RemoteLifecycleDto::from)
        .collect())
}
