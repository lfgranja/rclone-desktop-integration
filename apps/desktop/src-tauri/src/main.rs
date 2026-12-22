#![forbid(unsafe_code)]

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use rclone_domain::{AuthProvider, BindMode, CredentialRef, PathClassifier, RcClient, RcConfig};
use rclone_infra::MountProfileStore;
use rclone_infra::{
    broker_socket_path, classify_credential_bytes, effective_credential_root, provisioned_binary,
    BrokerServer, CredentialCheck, FileAuthProvider, HttpRcClient, OverlayProjectionPublisher,
    RcContractConfig, RcOverlayActionService,
};

mod commands;
mod dto;
mod state;

use tauri::{Emitter, Manager};

use commands::capabilities::{query_capabilities, query_remote_features};
use commands::file_tools::{
    hash_remote_path, measure_remote_path, revoke_public_link, verify_remote_paths,
};
use commands::mount_profile::{mount_intent_set, mount_profile_get, mount_reconcile};
use commands::oauth::{
    oauth_wizard_cancel, oauth_wizard_start, oauth_wizard_status, open_oauth_url,
};
use commands::overlay::{
    install_dolphin_overlay, install_python_overlay, overlay_availability, overlay_support,
    python_overlay_installed, remove_dolphin_overlay, remove_python_overlay,
};
use commands::parity::{
    cancel_copy, confirm_copy, list_transfers, pending_copy_request, query_bandwidth, remote_quota,
    set_bandwidth, stop_transfer,
};
use commands::remote_browser::{
    list_remote_entries, remote_copy, remote_delete, remote_mkdir, remote_move,
};
use commands::remotes::{
    create_remote, list_remotes, mount_remote, mount_remote_with_options, query_mount_options,
    query_provider_options, remote_lifecycle, remote_lifecycles, remove_remote, unmount_remote,
    update_remote,
};
use commands::setup::{
    endpoint_ready, resolve_close_decision, session_daemon_started, setup_diagnostics,
    setup_generate_credential, setup_provision_binary, setup_start_daemon, setup_stop_daemon,
    stop_daemon_started_this_session,
};
use commands::status::{discover_paths, query_status};
use commands::transfer_history::{
    query_transfer_history, reset_transfer_stats, unmount_all_remotes,
};
use commands::unmount_queue::{bring_upload_expiry_forward, query_unmount_queue};
use commands::vfs_health::query_vfs_health;
use state::{
    block_on_poll, block_on_poll_for, refresh_republisher, AppState, ErasedRcClient,
    ErasedStatusSource, UnavailableStatusSource,
};

/// Pending "keep or stop the daemon?" question from a close request.
static CLOSE_QUESTION_PENDING: AtomicBool = AtomicBool::new(false);

/// Whether this close request must be intercepted to ask about the daemon.
///
/// The first request asks; a second one while the question is still pending
/// closes anyway, so a lost frontend answer (crashed webview, stale IPC) can
/// never leave the window unclosable. Adopted or manual daemons never hold.
fn should_hold_close(session_started: bool, pending: &AtomicBool) -> bool {
    session_started && !pending.swap(true, Ordering::SeqCst)
}

/// Shared window hooks for both startup modes (spec 010 FR-004, spec 011
/// FR-006/T015): ask before stopping a daemon this session started, and
/// cancel an active OAuth flow with a bounded budget on destroy.
fn handle_window_event(window: &tauri::Window, event: &tauri::WindowEvent) {
    match event {
        tauri::WindowEvent::CloseRequested { api, .. } => {
            // Only a daemon this session started is asked about;
            // adopted/manual daemons are never prompted nor stopped.
            if should_hold_close(session_daemon_started(), &CLOSE_QUESTION_PENDING) {
                api.prevent_close();
                let _ = window.emit("daemon-close-question", ());
            }
        }
        tauri::WindowEvent::Destroyed => {
            stop_daemon_started_this_session();
            // Best effort with a short cap: never hang the close on a
            // stuck daemon.
            if let Some(wizard) = window.app_handle().state::<AppState>().oauth_wizard() {
                let _ = block_on_poll_for(
                    wizard.wizard_cancel_erased(),
                    std::time::Duration::from_secs(2),
                );
            }
        }
        _ => {}
    }
}

/// Resolves the shipped credential contract (`rclone-rc` as UTF-8
/// `username:password`, no trimming) under the effective credential
/// root (spec 010 Q1: `RCLONE_CREDENTIAL_ROOT` when set and non-empty,
/// otherwise the per-user default; with the env present the resolution
/// is byte-for-byte the pre-010 shipped one).
///
/// Returns `None` on every failure mode — no resolvable root,
/// unreadable or escaping file, group/world-readable file, non-UTF-8
/// material, or a missing separator. The detailed classification for
/// the pre-flight panel lives in `diagnose_credential`; this helper
/// only answers the startup question "can the ready path proceed?",
/// with the exact same resolution the panel reports.
fn resolve_credential_material() -> Option<(String, String)> {
    // Single source of truth for readiness (ACR PR #596 BLOCKER-1 +
    // round-2 residual): normalize the root exactly like the diagnostics
    // command does (empty env counts as missing — never as the cwd),
    // read the material once, and classify those very bytes with the
    // same predicate the panel reports. No second read, no seam where
    // the backend could be ready while the panel says pre-flight.
    let credential_root = effective_credential_root()?;
    let provider = FileAuthProvider::new(credential_root);
    let reference = CredentialRef::new("rclone-rc");
    let material = provider.resolve(&reference).ok()?;
    if classify_credential_bytes(&material) != CredentialCheck::Ok {
        return None;
    }
    let text = std::str::from_utf8(&material).ok()?;
    let (username, password) = text.split_once(':')?;
    Some((username.to_owned(), password.to_owned()))
}

/// Effective RC contract (spec 010 FR-006): an explicit non-empty
/// `RCLONE_RC_CONTRACT` always wins (an invalid value keeps the
/// shipped Fork fallback); without it, a per-user provisioned pinned
/// binary selects Upstream, and everything else keeps Fork.
fn effective_contract() -> RcContractConfig {
    contract_from_explicit(
        std::env::var("RCLONE_RC_CONTRACT").ok().as_deref(),
        provisioned_binary().is_some(),
    )
}

fn contract_from_explicit(explicit: Option<&str>, provisioned: bool) -> RcContractConfig {
    use std::str::FromStr as _;
    match explicit.map(str::trim).filter(|value| !value.is_empty()) {
        Some(raw) => RcContractConfig::from_str(raw).unwrap_or_default(),
        None if provisioned => RcContractConfig::Upstream,
        None => RcContractConfig::Fork,
    }
}

/// Pre-flight window (specs 009/010): diagnostics plus the setup
/// actions only — no RC client, no broker, no status/remotes/overlay/
/// transfers commands in the handler.
fn run_preflight(mount_root: &str) -> Result<(), Box<dyn Error>> {
    let state = AppState::new(
        Arc::new(UnavailableStatusSource),
        vec![(PathBuf::from(mount_root), "rclone".to_owned())],
    )
    .with_mount_root(PathBuf::from(mount_root));
    tauri::Builder::default()
        .manage(state)
        .on_window_event(handle_window_event)
        .invoke_handler(tauri::generate_handler![
            setup_diagnostics,
            setup_generate_credential,
            setup_provision_binary,
            setup_start_daemon,
            setup_stop_daemon,
            resolve_close_decision
        ])
        .run(tauri::generate_context!())
        .map_err(Into::into)
}

/// Ephemeral overlay projection (ADR 0005): only when the session
/// runtime directory exists; otherwise the app publishes nothing.
fn overlay_projection_for(mount_root: &str) -> Option<Arc<OverlayProjectionPublisher>> {
    std::env::var("XDG_RUNTIME_DIR")
        .ok()
        .filter(|value| !value.is_empty())
        .map(|runtime| {
            Arc::new(OverlayProjectionPublisher::new(
                PathBuf::from(runtime)
                    .join("rclone-desktop-integration")
                    .join("overlay-projection.json"),
                vec![PathBuf::from(mount_root)],
            ))
        })
}

/// App-local mount intent profile path (spec 017).
///
/// It is intent, not operational state: `XDG_DATA_HOME` wins only when
/// absolute, then the home fallback, then the temp directory.
fn mount_profile_path() -> PathBuf {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("rclone-desktop-integration").join("mounts.json")
}

#[expect(
    clippy::too_many_lines,
    reason = "the Tauri builder and state wiring read as one setup flow"
)]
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

    // Spec 009/010: an invalid endpoint or credential precondition no
    // longer kills the process before any window exists. The desktop
    // opens in pre-flight mode instead — diagnostics plus the spec-010
    // setup actions only, no RC client, no broker, and no status,
    // remotes, overlay or transfer commands. The ready path below is
    // byte-for-byte the pre-009 flow (with the env present).
    let material = if endpoint_valid {
        resolve_credential_material()
    } else {
        None
    };

    let Some((username, password)) = material else {
        return run_preflight(&mount_root);
    };

    let client = Arc::new(HttpRcClient::new(
        config,
        &username,
        &password,
        effective_contract(),
    ));

    let status_source: Arc<dyn ErasedStatusSource> = client.clone();
    let rc_client: Arc<dyn ErasedRcClient> = client.clone();
    let overlay_projection = overlay_projection_for(&mount_root);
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
    .with_oauth_wizard(client.clone())
    .with_mount_root(PathBuf::from(mount_root))
    .with_overlay_projection(overlay_projection)
    .with_mount_profile_store(MountProfileStore::new(mount_profile_path()));

    tauri::Builder::default()
        .manage(state)
        .on_window_event(handle_window_event)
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
            mount_remote_with_options,
            query_mount_options,
            query_provider_options,
            list_remote_entries,
            remote_mkdir,
            remote_move,
            remote_delete,
            remote_copy,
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
            query_bandwidth,
            set_bandwidth,
            query_vfs_health,
            query_unmount_queue,
            query_transfer_history,
            reset_transfer_stats,
            unmount_all_remotes,
            bring_upload_expiry_forward,
            mount_profile_get,
            mount_intent_set,
            mount_reconcile,
            query_capabilities,
            verify_remote_paths,
            hash_remote_path,
            measure_remote_path,
            revoke_public_link,
            query_remote_features,
            setup_diagnostics,
            setup_generate_credential,
            setup_provision_binary,
            setup_start_daemon,
            setup_stop_daemon,
            resolve_close_decision,
            oauth_wizard_start,
            oauth_wizard_status,
            oauth_wizard_cancel,
            open_oauth_url
        ])
        .run(tauri::generate_context!())
        .map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::{contract_from_explicit, should_hold_close, RcContractConfig};
    use std::sync::atomic::AtomicBool;

    #[test]
    fn a_second_close_request_always_closes() {
        let pending = AtomicBool::new(false);
        assert!(should_hold_close(true, &pending));
        assert!(!should_hold_close(true, &pending));
    }

    #[test]
    fn adopted_daemons_never_hold_the_close() {
        assert!(!should_hold_close(false, &AtomicBool::new(false)));
    }

    #[test]
    fn contract_selection_prefers_explicit_env_then_provisioned() {
        assert_eq!(
            contract_from_explicit(Some("fork"), true),
            RcContractConfig::Fork
        );
        assert_eq!(
            contract_from_explicit(Some("upstream"), false),
            RcContractConfig::Upstream
        );
        assert_eq!(
            contract_from_explicit(Some(" UPSTREAM "), false),
            RcContractConfig::Upstream
        );
        assert_eq!(
            contract_from_explicit(Some("bogus"), true),
            RcContractConfig::Fork,
            "an invalid explicit value keeps the shipped Fork fallback"
        );
        assert_eq!(
            contract_from_explicit(Some(""), true),
            RcContractConfig::Upstream,
            "an empty value counts as absent"
        );
        assert_eq!(
            contract_from_explicit(None, true),
            RcContractConfig::Upstream
        );
        assert_eq!(contract_from_explicit(None, false), RcContractConfig::Fork);
    }
}
