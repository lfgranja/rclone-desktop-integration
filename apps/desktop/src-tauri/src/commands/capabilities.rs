//! Capability discovery commands (spec 019).

use tauri::State;

use crate::{
    commands::remotes::validate_remote_name,
    dto::{CapabilitiesDto, RemoteFeaturesDto},
    state::AppState,
};

/// Fixed, secret-free failure messages.
const CAPABILITIES_UNAVAILABLE: &str = "capabilities unavailable";
const FEATURES_UNAVAILABLE: &str = "remote features unavailable";

/// IPC command: the RC methods the daemon serves.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the daemon cannot be read.
#[tauri::command]
pub async fn query_capabilities(state: State<'_, AppState>) -> Result<CapabilitiesDto, String> {
    let methods = state
        .rc_list_methods()
        .await
        .map_err(|_| CAPABILITIES_UNAVAILABLE.to_owned())?;
    Ok(CapabilitiesDto { methods })
}

/// IPC command: features and hashes of one remote.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an invalid name or when the daemon
/// cannot be read.
#[tauri::command]
pub async fn query_remote_features(
    state: State<'_, AppState>,
    remote: String,
) -> Result<RemoteFeaturesDto, String> {
    let remote = validate_remote_name(&remote)?;
    let fs = format!("{remote}:");
    let features = state
        .fs_info(&fs)
        .await
        .map_err(|_| FEATURES_UNAVAILABLE.to_owned())?;
    Ok(RemoteFeaturesDto::from_features(&features))
}
