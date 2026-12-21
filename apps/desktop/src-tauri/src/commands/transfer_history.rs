//! Transfer history and daemon-wide actions (spec 016).

use tauri::State;

use crate::{dto::TransferHistoryDto, state::AppState};

/// Fixed, secret-free failure messages.
const UNAVAILABLE: &str = "transfer history unavailable";
const RESET_FAILED: &str = "unable to reset transfer stats";
const UNMOUNT_ALL_FAILED: &str = "unable to unmount all remotes";

/// Read-only IPC command: completed transfers reported by the daemon.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the history cannot be read.
#[tauri::command]
pub async fn query_transfer_history(
    state: State<'_, AppState>,
) -> Result<TransferHistoryDto, String> {
    let history = state
        .transferred()
        .await
        .map_err(|_| UNAVAILABLE.to_owned())?;
    Ok(TransferHistoryDto::from(&history))
}

/// IPC command: resets the daemon's transfer counters.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the daemon refuses.
#[tauri::command]
pub async fn reset_transfer_stats(state: State<'_, AppState>) -> Result<(), String> {
    state
        .reset_stats()
        .await
        .map_err(|_| RESET_FAILED.to_owned())
}

/// IPC command: unmounts every mount of the daemon.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the daemon refuses.
#[tauri::command]
pub async fn unmount_all_remotes(state: State<'_, AppState>) -> Result<(), String> {
    state
        .unmount_all()
        .await
        .map_err(|_| UNMOUNT_ALL_FAILED.to_owned())
}
