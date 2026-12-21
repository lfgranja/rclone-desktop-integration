//! Mount profile commands (spec 017).
//!
//! The profile is app-local intent; rclone remains the operational truth and
//! reconciliation only ever mounts through the RC API.

use tauri::State;

use crate::{
    commands::{remotes::validate_remote_name, status::now_ms},
    dto::{MountIntentDto, ReconcileOutcomeDto},
    state::AppState,
};

/// Fixed, secret-free failure messages.
const PROFILE_UNAVAILABLE: &str = "mount profile unavailable";
const RECONCILE_UNAVAILABLE: &str = "mount reconciliation unavailable";

/// IPC command: the stored mount intents.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the profile cannot be read.
// Tauri injects `State` by value and owns the command arguments.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn mount_profile_get(state: State<'_, AppState>) -> Result<Vec<MountIntentDto>, String> {
    let profile = state
        .mount_profile()
        .map_err(|_| PROFILE_UNAVAILABLE.to_owned())?;
    Ok(profile.entries().iter().map(MountIntentDto::from).collect())
}

/// IPC command: records one mount intent.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the profile cannot be written.
// Tauri injects `State` by value and owns the command arguments.
#[allow(clippy::needless_pass_by_value)]
#[tauri::command]
pub fn mount_intent_set(
    state: State<'_, AppState>,
    remote: String,
    desired: bool,
) -> Result<(), String> {
    let remote = validate_remote_name(&remote)?;
    state
        .set_mount_intent(remote, desired, now_ms())
        .map_err(|_| PROFILE_UNAVAILABLE.to_owned())
}

/// IPC command: restores the desired mounts once per session.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the profile or the daemon cannot
/// be read; a failed mount is reported per remote in the outcome list.
#[tauri::command]
pub async fn mount_reconcile(
    state: State<'_, AppState>,
) -> Result<Vec<ReconcileOutcomeDto>, String> {
    mount_reconcile_impl(&state).await
}

/// Testable command body without Tauri runtime state.
///
/// # Errors
///
/// See [`mount_reconcile`].
pub async fn mount_reconcile_impl(state: &AppState) -> Result<Vec<ReconcileOutcomeDto>, String> {
    // One reconciliation per session: a later call must not remount what the
    // user unmounted during the session (FR-004).
    if !state.claim_reconciliation() {
        return Ok(Vec::new());
    }
    let profile = state
        .mount_profile()
        .map_err(|_| PROFILE_UNAVAILABLE.to_owned())?;
    let configured = state
        .list_remotes()
        .await
        .map_err(|_| RECONCILE_UNAVAILABLE.to_owned())?;
    let mounts = state
        .list_mounts()
        .await
        .map_err(|_| RECONCILE_UNAVAILABLE.to_owned())?;
    let mounted: Vec<String> = mounts.iter().map(|entry| entry.fs().to_owned()).collect();
    let plan = rclone_domain::plan_reconcile(&profile, &configured, &mounted);
    let mut outcomes = Vec::new();
    for orphan in plan.orphans() {
        outcomes.push(ReconcileOutcomeDto {
            remote: orphan.clone(),
            outcome: "orphan".to_owned(),
        });
    }
    for remote in plan.to_mount() {
        // The profile is a persisted input: re-validate before deriving a
        // mount point from it (the same guard the IPC path uses).
        let raw = remote.clone();
        let Ok(name) = validate_remote_name(&raw) else {
            outcomes.push(ReconcileOutcomeDto {
                remote: raw,
                outcome: "failed".to_owned(),
            });
            continue;
        };
        let outcome = match state.mount_point(name) {
            Some(point) => match state.mount_remote(name, &point.to_string_lossy()).await {
                Ok(()) => "mounted",
                Err(_) => "failed",
            },
            None => "failed",
        };
        outcomes.push(ReconcileOutcomeDto {
            remote: name.to_owned(),
            outcome: outcome.to_owned(),
        });
    }
    Ok(outcomes)
}
