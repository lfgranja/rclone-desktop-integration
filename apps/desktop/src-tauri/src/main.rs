#![forbid(unsafe_code)]

use std::error::Error;
use std::path::PathBuf;
use std::sync::Arc;

use rclone_domain::{AuthProvider, BindMode, CredentialRef, RcConfig};
use rclone_infra::{FileAuthProvider, HttpRcClient, OverlayProjectionPublisher, RcContractConfig};

mod commands;
mod dto;
mod state;

use commands::overlay::{
    install_dolphin_overlay, install_python_overlay, overlay_availability, overlay_support,
    python_overlay_installed, remove_dolphin_overlay, remove_python_overlay,
};
use commands::remotes::{
    create_remote, list_remotes, mount_remote, remote_lifecycle, remote_lifecycles, remove_remote,
    unmount_remote, update_remote,
};
use commands::status::{discover_paths, query_status};
use state::{AppState, ErasedRcClient, ErasedStatusSource};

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
    let client = Arc::new(HttpRcClient::new(
        config,
        username,
        password,
        RcContractConfig::from_env(),
    ));

    let mount_root =
        std::env::var("RCLONE_DESKTOP_MOUNT_ROOT").unwrap_or_else(|_| "/mnt/rclone".to_owned());
    let status_source: Arc<dyn ErasedStatusSource> = client.clone();
    let rc_client: Arc<dyn ErasedRcClient> = client.clone();
    // Ephemeral overlay projection (ADR 0005): only when the session runtime
    // directory exists; otherwise the app publishes nothing (FR-007).
    let overlay_projection = std::env::var("XDG_RUNTIME_DIR")
        .ok()
        .filter(|value| !value.is_empty())
        .map(|runtime| {
            Arc::new(OverlayProjectionPublisher::new(
                PathBuf::from(runtime)
                    .join("rclone-desktop-integration")
                    .join("overlay-projection.json"),
                vec![PathBuf::from(&mount_root)],
            ))
        });
    let state = AppState::new(
        status_source,
        vec![(PathBuf::from(&mount_root), "rclone".to_owned())],
    )
    .with_rc_client(rc_client)
    .with_mount_root(PathBuf::from(mount_root))
    .with_overlay_projection(overlay_projection);

    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            query_status,
            discover_paths,
            remote_lifecycle,
            list_remotes,
            remote_lifecycles,
            create_remote,
            remove_remote,
            update_remote,
            mount_remote,
            unmount_remote,
            overlay_support,
            install_dolphin_overlay,
            remove_dolphin_overlay,
            install_python_overlay,
            remove_python_overlay,
            python_overlay_installed,
            overlay_availability
        ])
        .run(tauri::generate_context!())
        .map_err(Into::into)
}
