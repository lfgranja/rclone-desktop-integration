//! Parity-action commands for the Tauri bridge (spec 006): app-side
//! download-copy confirmation for broker-parked requests, transfer
//! snapshot/stop, and gated remote quota. Every failure returns fixed
//! secret-free text: no endpoint, credential, source or destination path
//! crosses the IPC boundary in an error.

use std::path::PathBuf;

use rclone_domain::OverlayActionError;
use tauri::State;

use crate::dto::{CopyOutcomeDto, RemoteQuotaDto, TransferSnapshotDto};
use crate::state::AppState;

fn action_error_message(error: &OverlayActionError) -> String {
    match error {
        OverlayActionError::InvalidRequest => "copy request is invalid".to_owned(),
        OverlayActionError::Unsupported => "copy is not supported by this backend".to_owned(),
        OverlayActionError::Unavailable => "copy is unavailable right now".to_owned(),
        OverlayActionError::OverwriteConfirmationRequired => {
            "copy destination exists and needs confirmation".to_owned()
        }
    }
}

/// Returns the source path parked by a file-manager download-copy request,
/// when one is fresh. The destination is chosen by the user in the app
/// picker and confirmed via [`confirm_copy`]; plugins never send it.
///
/// # Errors
///
/// Never fails: without an action service (or with nothing parked) the
/// answer is `None`, so the panel simply shows no picker.
#[tauri::command]
pub async fn pending_copy_request(state: State<'_, AppState>) -> Result<Option<String>, String> {
    pending_copy_request_impl(&state).await
}

/// Testable command body without the Tauri runtime state wrapper.
///
/// # Errors
///
/// Never fails: without an action service (or with nothing parked) the
/// answer is `None`.
pub async fn pending_copy_request_impl(state: &AppState) -> Result<Option<String>, String> {
    std::future::ready(()).await;
    Ok(state
        .action_service()
        .and_then(|service| service.pending_download())
        .map(|path| path.to_string_lossy().into_owned()))
}

/// Executes the parked download-copy against the app-chosen local
/// destination. The destination was entered in the app (never sent by the
/// plugin); validation failures keep the request confirmable.
///
/// # Errors
///
/// Returns fixed secret-free strings for every failure mode.
#[tauri::command]
pub async fn confirm_copy(
    state: State<'_, AppState>,
    destination: String,
    allow_overwrite: bool,
) -> Result<CopyOutcomeDto, String> {
    confirm_copy_impl(&state, destination, allow_overwrite).await
}

/// Testable command body without the Tauri runtime state wrapper.
///
/// # Errors
///
/// See [`confirm_copy`]. Failures carry only fixed, secret-free strings.
pub async fn confirm_copy_impl(
    state: &AppState,
    destination: String,
    allow_overwrite: bool,
) -> Result<CopyOutcomeDto, String> {
    std::future::ready(()).await;
    let service = state
        .action_service()
        .ok_or_else(|| "file-manager actions are unavailable".to_owned())?;
    if destination.trim().is_empty() {
        return Err("copy destination is invalid".to_owned());
    }
    let outcome = service
        .confirm_download_copy(&PathBuf::from(destination), allow_overwrite)
        .map_err(|error| action_error_message(&error))?;
    Ok(CopyOutcomeDto::from(&outcome))
}

/// Discards any parked download-copy request.
///
/// # Errors
///
/// Never fails: without an action service there is nothing to discard.
#[tauri::command]
pub async fn cancel_copy(state: State<'_, AppState>) -> Result<(), String> {
    cancel_copy_impl(&state).await
}

/// Testable command body without the Tauri runtime state wrapper.
///
/// # Errors
///
/// Never fails: without an action service there is nothing to discard.
pub async fn cancel_copy_impl(state: &AppState) -> Result<(), String> {
    std::future::ready(()).await;
    if let Some(service) = state.action_service() {
        service.cancel_download_copy();
    }
    Ok(())
}

/// Snapshots endpoint jobs and in-flight transfers.
///
/// # Errors
///
/// Returns fixed secret-free strings when the endpoint configuration is
/// invalid or the snapshot cannot be read.
#[tauri::command]
pub async fn list_transfers(state: State<'_, AppState>) -> Result<TransferSnapshotDto, String> {
    list_transfers_impl(&state).await
}

/// Testable command body without the Tauri runtime state wrapper.
///
/// # Errors
///
/// See [`list_transfers`]. Failures carry only fixed, secret-free strings.
pub async fn list_transfers_impl(state: &AppState) -> Result<TransferSnapshotDto, String> {
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    let snapshot = state
        .transfers()
        .await
        .map_err(|_| "unable to list transfers".to_owned())?;
    Ok(TransferSnapshotDto::from(&snapshot))
}

/// Stops one transfer job. Stopping is final and is never labelled pause.
///
/// # Errors
///
/// Returns fixed secret-free strings for every failure mode.
#[tauri::command]
pub async fn stop_transfer(state: State<'_, AppState>, job_id: String) -> Result<(), String> {
    stop_transfer_impl(&state, job_id).await
}

/// Testable command body without the Tauri runtime state wrapper.
///
/// # Errors
///
/// See [`stop_transfer`]. Failures carry only fixed, secret-free strings.
pub async fn stop_transfer_impl(state: &AppState, job_id: String) -> Result<(), String> {
    if job_id.trim().is_empty() {
        return Err("transfer identifier is invalid".to_owned());
    }
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    state
        .stop_transfer(job_id.trim())
        .await
        .map_err(|_| "unable to stop transfer".to_owned())
}

/// Returns the quota snapshot for one remote, or `None` when the backend
/// has no quota feature (explicit unavailability, never zeros).
///
/// # Errors
///
/// Returns fixed secret-free strings when the endpoint configuration is
/// invalid or the quota cannot be read.
#[tauri::command]
pub async fn remote_quota(
    state: State<'_, AppState>,
    fs: String,
) -> Result<Option<RemoteQuotaDto>, String> {
    remote_quota_impl(&state, fs).await
}

/// Testable command body without the Tauri runtime state wrapper.
///
/// # Errors
///
/// See [`remote_quota`]. Failures carry only fixed, secret-free strings.
pub async fn remote_quota_impl(
    state: &AppState,
    fs: String,
) -> Result<Option<RemoteQuotaDto>, String> {
    if fs.trim().is_empty() {
        return Err("remote is invalid".to_owned());
    }
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    let quota = state
        .quota(fs.trim())
        .await
        .map_err(|_| "unable to read remote quota".to_owned())?;
    Ok(quota.as_ref().map(RemoteQuotaDto::from))
}

/// IPC command: the daemon bandwidth limit (spec 022).
///
/// # Errors
///
/// Returns a fixed, secret-free message when the daemon cannot be read.
#[tauri::command]
pub async fn query_bandwidth(
    state: State<'_, AppState>,
) -> Result<crate::dto::BandwidthStateDto, String> {
    let state = state
        .bandwidth_state()
        .await
        .map_err(|_| "bandwidth unavailable".to_owned())?;
    Ok(crate::dto::BandwidthStateDto::from(&state))
}

/// IPC command: applies a bandwidth limit (spec 022).
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid rate or when the daemon
/// refuses.
#[tauri::command]
pub async fn set_bandwidth(
    state: State<'_, AppState>,
    rate: String,
) -> Result<crate::dto::BandwidthStateDto, String> {
    let rate = rclone_domain::parse_bandwidth_rate(&rate)
        .ok_or_else(|| "invalid bandwidth rate".to_owned())?;
    let state = state
        .set_bandwidth(&rate)
        .await
        .map_err(|_| "unable to apply the bandwidth limit".to_owned())?;
    Ok(crate::dto::BandwidthStateDto::from(&state))
}
