#![forbid(unsafe_code)]

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use rclone_domain::{AuthProvider, BindMode, CredentialRef, PathClassifier, RcClient, RcConfig};
use rclone_infra::{
    broker_socket_path, classify_credential_bytes, BrokerServer, CredentialCheck, FileAuthProvider,
    HttpRcClient, OverlayProjectionPublisher, RcContractConfig, RcOverlayActionService,
};

mod commands;
mod dto;
mod state;

use commands::overlay::{
    install_dolphin_overlay, install_python_overlay, overlay_availability, overlay_support,
    python_overlay_installed, remove_dolphin_overlay, remove_python_overlay,
};
use commands::parity::{
    cancel_copy, confirm_copy, list_transfers, pending_copy_request, remote_quota, stop_transfer,
};
use commands::remotes::{
    create_remote, list_remotes, mount_remote, remote_lifecycle, remote_lifecycles, remove_remote,
    unmount_remote, update_remote,
};
use commands::setup::{endpoint_ready, setup_diagnostics};
use commands::status::{discover_paths, query_status};
use state::{
    block_on_poll, refresh_republisher, AppState, ErasedRcClient, ErasedStatusSource,
    UnavailableStatusSource,
};

/// Resolves the shipped credential contract (`RCLONE_CREDENTIAL_ROOT` +
/// `rclone-rc` as UTF-8 `username:password`, no trimming).
///
/// Returns `None` on every failure mode — missing env, unreadable or
/// escaping file, group/world-readable file, non-UTF-8 material, or a
/// missing separator. The detailed classification for the pre-flight
/// panel lives in `diagnose_credential`; this helper only answers the
/// startup question "can the ready path proceed?", with the exact same
/// resolution the pre-spec-009 startup performed.
fn resolve_credential_material() -> Option<(String, String)> {
    // Single source of truth for readiness (ACR PR #596 BLOCKER-1 +
    // round-2 residual): normalize the root exactly like the diagnostics
    // command does (empty env counts as missing — never as the cwd),
    // read the material once, and classify those very bytes with the
    // same predicate the panel reports. No second read, no seam where
    // the backend could be ready while the panel says pre-flight.
    let credential_root = std::env::var("RCLONE_CREDENTIAL_ROOT")
        .ok()
        .filter(|value| !value.is_empty())?;
    let provider = FileAuthProvider::new(PathBuf::from(credential_root));
    let reference = CredentialRef::new("rclone-rc");
    let material = provider.resolve(&reference).ok()?;
    if classify_credential_bytes(&material) != CredentialCheck::Ok {
        return None;
    }
    let text = std::str::from_utf8(&material).ok()?;
    let (username, password) = text.split_once(':')?;
    Some((username.to_owned(), password.to_owned()))
}

fn main() -> Result<(), Box<dyn Error>> {
    let endpoint =
        std::env::var("RCLONE_RC_ENDPOINT").unwrap_or_else(|_| "http://127.0.0.1:5572".to_owned());
    let config = RcConfig::new(endpoint.clone(), BindMode::AuthenticatedLoopback, true);
    // Strict gate (spec 009 FR-001/BLOCKER-1): domain `validate` alone
    // accepts port 0 and authenticated non-loopback endpoints that the
    // shipped adapter rejects before any socket; `endpoint_ready` is
    // the same predicate the diagnostics panel reports.
    let endpoint_valid = endpoint_ready(&endpoint);

    let mount_root =
        std::env::var("RCLONE_DESKTOP_MOUNT_ROOT").unwrap_or_else(|_| "/mnt/rclone".to_owned());

    // Spec 009: an invalid endpoint or credential precondition no longer
    // kills the process before any window exists. The desktop opens in
    // pre-flight mode instead — diagnostics only, no RC client, no
    // broker, and an invoke handler containing exactly one read-only
    // command. The ready path below is byte-for-byte the pre-009 flow.
    let material = if endpoint_valid {
        resolve_credential_material()
    } else {
        None
    };

    let Some((username, password)) = material else {
        let state = AppState::new(
            Arc::new(UnavailableStatusSource),
            vec![(PathBuf::from(&mount_root), "rclone".to_owned())],
        )
        .with_mount_root(PathBuf::from(mount_root));
        return tauri::Builder::default()
            .manage(state)
            .invoke_handler(tauri::generate_handler![setup_diagnostics])
            .run(tauri::generate_context!())
            .map_err(Into::into);
    };

    let client = Arc::new(HttpRcClient::new(
        config,
        &username,
        &password,
        RcContractConfig::from_env(),
    ));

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
    // File-manager action broker (spec 005): lives exactly as long as the
    // app, listens only under the session runtime dir, and republishes
    // the projection after a REFRESH through the shared generation
    // allocator. Mounts are a startup snapshot (best-effort): with the RC
    // endpoint down the broker simply gates everything off fail-closed.
    let generation = Arc::new(AtomicU64::new(0));
    let broker_mounts = block_on_poll(RcClient::list_mounts(&*client)).unwrap_or_default();
    let hook = refresh_republisher(
        Arc::clone(&status_source),
        PathClassifier::new(vec![(PathBuf::from(&mount_root), "rclone".to_owned())]),
        Arc::clone(&generation),
        overlay_projection.clone(),
    );
    let broker_service = Arc::new(
        RcOverlayActionService::new(client.clone(), broker_mounts).with_refresh_hook(hook),
    );
    let broker_service_for_state = Arc::clone(&broker_service);
    let action_broker = std::env::var("XDG_RUNTIME_DIR")
        .ok()
        .filter(|value| !value.is_empty())
        .and_then(|runtime| {
            BrokerServer::serve(broker_socket_path(Path::new(&runtime)), broker_service).ok()
        });

    let state = AppState::new(
        status_source,
        vec![(PathBuf::from(&mount_root), "rclone".to_owned())],
    )
    .with_generation(generation)
    .with_action_broker(action_broker)
    .with_action_service(Some(broker_service_for_state))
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
            overlay_availability,
            pending_copy_request,
            confirm_copy,
            cancel_copy,
            list_transfers,
            stop_transfer,
            remote_quota,
            setup_diagnostics
        ])
        .run(tauri::generate_context!())
        .map_err(Into::into)
}
