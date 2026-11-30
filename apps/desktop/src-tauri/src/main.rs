#![forbid(unsafe_code)]

use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;

use rclone_domain::{AuthProvider, BindMode, CredentialRef, RcConfig};
use rclone_infra::{FileAuthProvider, HttpRcClient, RcContractConfig};

mod commands;
mod dto;
mod state;

use commands::status::query_status;
use state::AppState;

fn main() -> Result<(), Box<dyn Error>> {
    let endpoint =
        std::env::var("RCLONE_RC_ENDPOINT").unwrap_or_else(|_| "http://127.0.0.1:5572".to_owned());
    let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);
    config.validate()?;

    let credential_root = std::env::var("RCLONE_CREDENTIAL_ROOT")
        .map_err(|_| "RCLONE_CREDENTIAL_ROOT is required for the authenticated loopback RC")?;
    let provider = FileAuthProvider::new(PathBuf::from(credential_root));
    let reference = CredentialRef::new("rclone-rc");
    let material = provider.resolve(&reference)?;
    let material =
        std::str::from_utf8(&material).map_err(|_| "credential material must be valid UTF-8")?;
    let (username, password) = material
        .split_once(':')
        .ok_or("credential material must be username:password")?;
    let client = HttpRcClient::new(config, username, password, RcContractConfig::from_env());

    let mount_root =
        std::env::var("RCLONE_DESKTOP_MOUNT_ROOT").unwrap_or_else(|_| "/mnt/rclone".to_owned());
    let state = AppState::new(
        Arc::new(client),
        vec![(PathBuf::from(mount_root), "rclone".to_owned())],
    );

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![query_status])
        .run(tauri::generate_context!())
        .map_err(Into::into)
}
