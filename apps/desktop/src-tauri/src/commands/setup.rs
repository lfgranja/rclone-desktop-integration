//! First-run diagnostics and setup actions (specs 009/010).
//!
//! Probes are side-effect free (binary by existence, daemon port by a
//! short TCP connect, credential by classification without exposing
//! bytes). The setup actions added in spec 010 — generate credential,
//! provision the pinned binary, start/stop the supervised daemon — are the
//! only mutating commands reachable in pre-flight mode; status, remotes,
//! overlay and transfer commands stay absent there by construction.
//! Every secret stays in Rust-side files: no action payload carries a
//! path, a value, or any credential byte.

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::time::Duration;

use rclone_domain::{
    BinaryProvisioner, BindMode, DaemonError, DaemonSupervisor, ProvisionError, RcConfig,
};
use rclone_infra::{
    diagnose_credential, effective_credential_root, find_binary, write_credential_no_clobber,
    CredentialCheck, CredentialWriteError, PinnedProvisioner, SystemdUserDaemon,
};

use tauri::Manager;

use crate::dto::{SetupActionDto, SetupCheckDto, SetupDiagnosticsDto};

const DEFAULT_ENDPOINT: &str = "http://127.0.0.1:5572";
const PROBE_TIMEOUT: Duration = Duration::from_millis(500);

/// Read-only IPC command consumed by the first-run panel (spec 009).
///
/// Stateless by design: every call recomputes from env, filesystem
/// metadata and a loopback TCP probe, so "check again" after fixing a
/// precondition in a terminal observes the fix without a restart. The
/// payload carries only closed codes — never a path or a secret.
#[tauri::command]
#[must_use]
pub fn setup_diagnostics() -> SetupDiagnosticsDto {
    setup_diagnostics_impl()
}

/// Testable body of [`setup_diagnostics`] without the Tauri runtime.
#[must_use]
pub fn setup_diagnostics_impl() -> SetupDiagnosticsDto {
    let endpoint = current_endpoint();
    let (endpoint_status, probe_target) = endpoint_probe(&endpoint);

    // Effective root (spec 010): env when set, else the per-user
    // default — the same resolution the startup gate uses, so the
    // panel and the ready path can never disagree about which file
    // counts. `credential_env` now means "a root resolved".
    let credential_root = effective_credential_root();
    let credential = diagnose_credential(credential_root.as_deref());

    let binary_status = if find_binary().is_some() {
        "ok"
    } else {
        "missing"
    };
    let env_status = if credential_root.is_some() {
        "ok"
    } else {
        "missing"
    };

    let ready = endpoint_status == "ok" && credential == CredentialCheck::Ok;
    SetupDiagnosticsDto {
        ready,
        family: detect_family(),
        checks: vec![
            SetupCheckDto {
                id: "rclone_binary",
                status: binary_status,
            },
            SetupCheckDto {
                id: "credential_env",
                status: env_status,
            },
            SetupCheckDto {
                id: "credential_file",
                status: credential.code(),
            },
            SetupCheckDto {
                id: "endpoint",
                status: endpoint_status,
            },
            SetupCheckDto {
                id: "daemon_port",
                status: daemon_status(&probe_target),
            },
            SetupCheckDto {
                id: "systemd",
                status: if SystemdUserDaemon::systemd_available() {
                    "ok"
                } else {
                    "unavailable"
                },
            },
        ],
    }
}

fn action(ok: bool, code: &'static str) -> SetupActionDto {
    SetupActionDto { ok, code }
}

fn credential_write_code(error: &CredentialWriteError) -> &'static str {
    match error {
        CredentialWriteError::AlreadyExists => "already_exists",
        CredentialWriteError::IoFailed => "io_failed",
    }
}

fn provision_code(error: &ProvisionError) -> &'static str {
    match error {
        ProvisionError::DownloadFailed => "download_failed",
        ProvisionError::ChecksumMismatch => "checksum_mismatch",
        ProvisionError::ExtractFailed => "extract_failed",
        ProvisionError::UnsupportedArch => "unsupported_arch",
        ProvisionError::IoFailed => "io_failed",
    }
}

fn daemon_code(error: &DaemonError) -> &'static str {
    match error {
        DaemonError::SystemdUnavailable => "systemd_unavailable",
        DaemonError::UnitWriteFailed => "unit_write_failed",
        DaemonError::CredentialUnavailable => "credential_unavailable",
        DaemonError::StartFailed => "start_failed",
        DaemonError::StopFailed => "stop_failed",
    }
}

fn current_endpoint() -> String {
    std::env::var("RCLONE_RC_ENDPOINT").unwrap_or_else(|_| DEFAULT_ENDPOINT.to_owned())
}

/// Generates the RC credential under the effective root (spec 010
/// FR-002). The secret is created in Rust and written straight to a
/// `0600` file; it never appears in the payload, the UI, or an error.
/// An existing file is never overwritten.
#[tauri::command]
#[must_use]
pub fn setup_generate_credential() -> SetupActionDto {
    generate_credential_impl(effective_credential_root().as_deref())
}

fn generate_credential_impl(root: Option<&std::path::Path>) -> SetupActionDto {
    let Some(root) = root else {
        return action(false, "no_root");
    };
    match write_credential_no_clobber(root) {
        Ok(_) => action(true, "generated"),
        Err(error) => action(false, credential_write_code(&error)),
    }
}

/// Provisions the pinned rclone binary per user when none is usable
/// (spec 010 FR-003). An already usable binary is returned as-is and
/// never replaced; the download is checksum-verified before install.
#[tauri::command]
pub async fn setup_provision_binary() -> SetupActionDto {
    provision_binary_impl().await
}

async fn provision_binary_impl() -> SetupActionDto {
    provision_binary_with(&PinnedProvisioner::new()).await
}

async fn provision_binary_with<P: BinaryProvisioner + ?Sized>(provisioner: &P) -> SetupActionDto {
    let already_present = provisioner.installed_binary().is_some();
    match provisioner.ensure_binary().await {
        Ok(_) => {
            let code = if already_present {
                "already_present"
            } else {
                "provisioned"
            };
            action(true, code)
        }
        Err(error) => action(false, provision_code(&error)),
    }
}

/// Starts the supervised authenticated daemon (spec 010 FR-004), or
/// adopts the daemon already listening on the endpoint. Adoption is
/// by accepting port only: a manual daemon is never disputed or
/// killed, and a divergent credential on it surfaces later as an
/// honest authentication failure in the ready path instead of a
/// silent retry on another port.
#[tauri::command]
pub async fn setup_start_daemon() -> SetupActionDto {
    start_daemon_impl().await
}

async fn start_daemon_impl() -> SetupActionDto {
    let endpoint = current_endpoint();
    let (endpoint_status, targets) = endpoint_probe(&endpoint);
    let binary = find_binary();
    let root = effective_credential_root();
    let credential = diagnose_credential(root.as_deref());
    if let Some(short_circuit) = daemon_start_precondition(
        binary.is_some(),
        credential,
        endpoint_status,
        daemon_status(&targets),
    ) {
        return short_circuit;
    }
    // The precondition passed, so binary and root both resolve; the
    // fallback only keeps the type checker honest about the two probes.
    let (Some(binary), Some(root)) = (binary, root) else {
        return action(false, "io_failed");
    };
    let supervisor = SystemdUserDaemon::new(binary, root, endpoint);
    let result = start_supervised_with(&supervisor).await;
    if result.ok {
        // FR-004: closing the app window stops the daemon this
        // session started (see stop_daemon_started_this_session).
        // An adopted daemon never sets this flag.
        mark_session_daemon_started();
    }
    result
}

/// Whether this app session started the supervised daemon and has not
/// stopped it since (FR-004). Process-local by design: adoption of a
/// manual daemon never sets it.
static SESSION_DAEMON_STARTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn mark_session_daemon_started() {
    SESSION_DAEMON_STARTED.store(true, std::sync::atomic::Ordering::SeqCst);
}

fn clear_session_daemon_started() {
    SESSION_DAEMON_STARTED.store(false, std::sync::atomic::Ordering::SeqCst);
}

fn take_session_daemon_started() -> bool {
    SESSION_DAEMON_STARTED.swap(false, std::sync::atomic::Ordering::SeqCst)
}

/// Whether this session started the supervised daemon (read-only peek;
/// the close question uses it without consuming the flag).
pub fn session_daemon_started() -> bool {
    SESSION_DAEMON_STARTED.load(std::sync::atomic::Ordering::SeqCst)
}

/// Stops the supervised daemon iff this session started it. Called by
/// the window-close hook in both startup modes; a no-op otherwise, so
/// a manual or adopted daemon is never stopped by app shutdown.
pub fn stop_daemon_started_this_session() {
    if !take_session_daemon_started() {
        return;
    }
    let supervisor = SystemdUserDaemon::new(
        find_binary().unwrap_or_else(|| PathBuf::from("rclone")),
        effective_credential_root().unwrap_or_default(),
        current_endpoint(),
    );
    let _ = crate::state::block_on_poll(supervisor.stop());
}

fn daemon_start_precondition(
    binary_present: bool,
    credential: CredentialCheck,
    endpoint_status: &str,
    port_status: &str,
) -> Option<SetupActionDto> {
    if !binary_present {
        return Some(action(false, "binary_missing"));
    }
    if credential != CredentialCheck::Ok {
        return Some(action(false, "credential_unavailable"));
    }
    if endpoint_status != "ok" {
        return Some(action(false, "endpoint_invalid"));
    }
    if port_status == "accepting" {
        return Some(action(true, "adopted"));
    }
    None
}

async fn start_supervised_with<S: DaemonSupervisor + ?Sized>(supervisor: &S) -> SetupActionDto {
    match supervisor.start().await {
        Ok(()) => action(true, "started"),
        Err(error) => action(false, daemon_code(&error)),
    }
}

/// Stops the supervised daemon by unit name (spec 010 FR-004). Only
/// the unit this app generates is addressed; a manual daemon is never
/// stopped through this command.
#[tauri::command]
pub async fn setup_stop_daemon() -> SetupActionDto {
    stop_daemon_impl().await
}

async fn stop_daemon_impl() -> SetupActionDto {
    // Stopping addresses the generated unit by name only; the binary
    // and credential root stored in the supervisor go unused on this
    // path, so inert placeholders stand in when they do not resolve.
    let endpoint = current_endpoint();
    let (_, targets) = endpoint_probe(&endpoint);
    let port_accepting = daemon_status(&targets) == "accepting";
    let supervisor = SystemdUserDaemon::new(
        find_binary().unwrap_or_else(|| PathBuf::from("rclone")),
        effective_credential_root().unwrap_or_default(),
        endpoint,
    );
    let result = stop_supervised_with(
        &supervisor,
        SystemdUserDaemon::systemd_available(),
        port_accepting,
    )
    .await;
    if result.ok {
        clear_session_daemon_started();
    }
    result
}

async fn stop_supervised_with<S: DaemonSupervisor + ?Sized>(
    supervisor: &S,
    systemd_available: bool,
    port_accepting: bool,
) -> SetupActionDto {
    // Honest idempotence: when no supervised daemon is running there
    // was nothing to stop — report that instead of a false "stopped"
    // (an adopted manual daemon on the port stays untouched). If the
    // port accepts but systemd cannot be queried, the state is unknown:
    // name that instead of claiming `not_running` (spec 011 US1).
    if !supervisor.is_running().await {
        if port_accepting && !systemd_available {
            return action(false, "systemd_unavailable");
        }
        return action(true, "not_running");
    }
    match supervisor.stop().await {
        Ok(()) => action(true, "stopped"),
        Err(error) => action(false, daemon_code(&error)),
    }
}

/// Resolves the window-close question (spec 011 FR-006): keep the daemon
/// this session started running until logout, or stop it now. "Keep" only
/// clears the session flag (the unit is never enabled for login and the
/// choice is not persisted); the next app open adopts the daemon by port.
/// The window is destroyed afterwards so the prevented close completes.
#[tauri::command]
pub async fn resolve_close_decision(app: tauri::AppHandle, keep_daemon: bool) -> SetupActionDto {
    let result = resolve_close_action(keep_daemon).await;
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.destroy();
    }
    result
}

async fn resolve_close_action(keep_daemon: bool) -> SetupActionDto {
    if keep_daemon {
        clear_session_daemon_started();
        return action(true, "kept");
    }
    let result = stop_daemon_impl().await;
    // One attempt only: a failed stop must not be retried by the
    // Destroyed hook and delay the close.
    clear_session_daemon_started();
    result
}

/// Whether the endpoint satisfies the strict startup contract the
/// diagnostics panel reports: domain-valid, `http://`, loopback host and
/// a non-zero port. This is the single source of truth for the ready
/// gate — `main` must not widen it (ACR PR #596 BLOCKER-1: the domain
/// `validate` alone accepts port 0 and authenticated non-loopback
/// endpoints that the shipped adapter and the panel both reject).
#[must_use]
pub fn endpoint_ready(endpoint: &str) -> bool {
    endpoint_probe(endpoint).0 == "ok"
}

/// Validates the endpoint, then resolves every loopback probe target.
/// A non-loopback host yields no target: the shipped adapter refuses
/// non-loopback endpoints before any socket, and the diagnostic mirrors
/// that instead of probing the network.
fn endpoint_probe(endpoint: &str) -> (&'static str, Vec<SocketAddr>) {
    let config = RcConfig::new(endpoint.to_owned(), BindMode::AuthenticatedLoopback, true);
    if config.validate().is_err() {
        return ("invalid", Vec::new());
    }
    let targets = loopback_sockets(endpoint);
    if targets.is_empty() {
        ("invalid", targets)
    } else {
        ("ok", targets)
    }
}

fn loopback_sockets(endpoint: &str) -> Vec<SocketAddr> {
    let Some(authority) = endpoint.strip_prefix("http://") else {
        return Vec::new();
    };
    let Some(authority) = authority.split('/').next() else {
        return Vec::new();
    };
    let parsed = if let Some(rest) = authority.strip_prefix('[') {
        rest.split_once(']').and_then(|(host, rest)| {
            rest.strip_prefix(':')
                .and_then(|port| port.parse::<u16>().ok())
                .map(|port| (host.to_owned(), port))
        })
    } else {
        authority
            .rsplit_once(':')
            .and_then(|(host, port)| port.parse::<u16>().ok().map(|port| (host.to_owned(), port)))
    };
    let Some((host, port)) = parsed else {
        return Vec::new();
    };
    if port == 0 || !matches!(host.as_str(), "127.0.0.1" | "localhost" | "::1") {
        return Vec::new();
    }
    // `localhost` may resolve to ::1 first while the daemon listens on
    // 127.0.0.1 (and vice versa): probe every loopback answer, not just
    // the first (ACR PR #596 ADVISORY-1).
    match format!("{host}:{port}").to_socket_addrs() {
        Ok(addrs) => addrs.filter(|addr| addr.ip().is_loopback()).collect(),
        Err(_) => Vec::new(),
    }
}

fn daemon_status(targets: &[SocketAddr]) -> &'static str {
    if targets.is_empty() {
        return "unknown";
    }
    if targets
        .iter()
        .any(|addr| TcpStream::connect_timeout(addr, PROBE_TIMEOUT).is_ok())
    {
        "accepting"
    } else {
        "refused"
    }
}

fn detect_family() -> &'static str {
    match std::fs::read_to_string("/etc/os-release") {
        Ok(content) => family_from_os_release(&content),
        Err(_) => "unknown",
    }
}

/// Maps `/etc/os-release` content to the install-command family. Pure and
/// total: anything unrecognized is `unknown`, which the UI renders as
/// both families labeled instead of guessing.
#[must_use]
pub fn family_from_os_release(content: &str) -> &'static str {
    for line in content.lines() {
        if let Some(value) = line.strip_prefix("ID=") {
            return match value.trim().trim_matches('"').trim_matches('\'') {
                "fedora" => "fedora",
                "debian" | "ubuntu" => "debian",
                _ => "unknown",
            };
        }
    }
    "unknown"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_parsing_covers_fedora_debian_and_unknown() {
        assert_eq!(family_from_os_release("ID=fedora\nNAME=X\n"), "fedora");
        assert_eq!(family_from_os_release("NAME=X\nID=debian\n"), "debian");
        assert_eq!(family_from_os_release("ID=ubuntu\n"), "debian");
        assert_eq!(family_from_os_release("ID=\"fedora\"\n"), "fedora");
        assert_eq!(family_from_os_release("ID=arch\n"), "unknown");
        assert_eq!(family_from_os_release("NAME=NoId\n"), "unknown");
        assert_eq!(family_from_os_release(""), "unknown");
    }

    #[test]
    fn endpoint_probe_accepts_loopback_and_rejects_the_rest() {
        let (status, target) = endpoint_probe("http://127.0.0.1:5572");
        assert_eq!(status, "ok");
        assert!(!target.is_empty() && target.iter().all(|addr| addr.ip().is_loopback()));

        let (status, target) = endpoint_probe("http://localhost:5572");
        assert_eq!(status, "ok");
        assert!(!target.is_empty() && target.iter().all(|addr| addr.ip().is_loopback()));

        for endpoint in [
            "http://8.8.8.8:5572",
            "http://user:pass@127.0.0.1:5572",
            "https://127.0.0.1:5572",
            "http://127.0.0.1:0",
            "not-a-url",
        ] {
            let (status, target) = endpoint_probe(endpoint);
            assert_eq!(status, "invalid", "endpoint: {endpoint}");
            assert!(target.is_empty(), "endpoint: {endpoint}");
        }
    }

    #[test]
    fn binary_detection_requires_an_executable_file() {
        use rclone_infra::binary_in_dirs;
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("rclone-setup-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let candidate = dir.join("rclone");
        std::fs::write(&candidate, b"fixture").expect("write fixture");
        assert!(!binary_in_dirs(std::slice::from_ref(&dir)));
        std::fs::set_permissions(&candidate, std::fs::Permissions::from_mode(0o755))
            .expect("chmod fixture");
        assert!(binary_in_dirs(std::slice::from_ref(&dir)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn action_error_codes_are_closed() {
        assert_eq!(
            credential_write_code(&CredentialWriteError::AlreadyExists),
            "already_exists"
        );
        assert_eq!(
            credential_write_code(&CredentialWriteError::IoFailed),
            "io_failed"
        );
        assert_eq!(
            provision_code(&ProvisionError::DownloadFailed),
            "download_failed"
        );
        assert_eq!(
            provision_code(&ProvisionError::ChecksumMismatch),
            "checksum_mismatch"
        );
        assert_eq!(
            provision_code(&ProvisionError::ExtractFailed),
            "extract_failed"
        );
        assert_eq!(
            provision_code(&ProvisionError::UnsupportedArch),
            "unsupported_arch"
        );
        assert_eq!(provision_code(&ProvisionError::IoFailed), "io_failed");
        assert_eq!(
            daemon_code(&DaemonError::SystemdUnavailable),
            "systemd_unavailable"
        );
        assert_eq!(
            daemon_code(&DaemonError::UnitWriteFailed),
            "unit_write_failed"
        );
        assert_eq!(
            daemon_code(&DaemonError::CredentialUnavailable),
            "credential_unavailable"
        );
        assert_eq!(daemon_code(&DaemonError::StartFailed), "start_failed");
        assert_eq!(daemon_code(&DaemonError::StopFailed), "stop_failed");
    }

    #[test]
    fn generate_credential_impl_is_no_clobber_and_root_checked() {
        assert_eq!(
            generate_credential_impl(None),
            SetupActionDto {
                ok: false,
                code: "no_root"
            }
        );
        let dir = std::env::temp_dir().join(format!("rclone-setup-gen-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("cred");
        assert_eq!(
            generate_credential_impl(Some(&root)),
            SetupActionDto {
                ok: true,
                code: "generated"
            }
        );
        let file = root.join("rclone-rc");
        let bytes = std::fs::read(&file).expect("generated credential");
        assert_eq!(
            generate_credential_impl(Some(&root)),
            SetupActionDto {
                ok: false,
                code: "already_exists"
            }
        );
        assert_eq!(
            std::fs::read(&file).expect("credential after refused regeneration"),
            bytes,
            "refused regeneration must leave the existing file untouched"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    struct FakeProvisioner {
        installed: Option<PathBuf>,
        ensure: Result<PathBuf, ProvisionError>,
    }

    impl rclone_domain::BinaryProvisioner for FakeProvisioner {
        fn installed_binary(&self) -> Option<PathBuf> {
            self.installed.clone()
        }

        fn ensure_binary(
            &self,
        ) -> impl std::future::Future<Output = Result<PathBuf, ProvisionError>> + Send {
            let ensure = self.ensure.clone();
            async move { ensure }
        }
    }

    #[test]
    fn provision_binary_with_reports_closed_codes_without_network() {
        use crate::state::block_on_poll;

        let fresh = FakeProvisioner {
            installed: None,
            ensure: Ok(PathBuf::from("rclone")),
        };
        assert_eq!(
            block_on_poll(provision_binary_with(&fresh)),
            SetupActionDto {
                ok: true,
                code: "provisioned"
            }
        );
        let existing = FakeProvisioner {
            installed: Some(PathBuf::from("rclone")),
            ensure: Ok(PathBuf::from("rclone")),
        };
        assert_eq!(
            block_on_poll(provision_binary_with(&existing)),
            SetupActionDto {
                ok: true,
                code: "already_present"
            }
        );
        let failing = FakeProvisioner {
            installed: None,
            ensure: Err(ProvisionError::ChecksumMismatch),
        };
        assert_eq!(
            block_on_poll(provision_binary_with(&failing)),
            SetupActionDto {
                ok: false,
                code: "checksum_mismatch"
            }
        );
    }

    #[test]
    fn daemon_start_precondition_short_circuits_before_any_spawn() {
        assert_eq!(
            daemon_start_precondition(false, CredentialCheck::Ok, "ok", "refused"),
            Some(action(false, "binary_missing"))
        );
        assert_eq!(
            daemon_start_precondition(true, CredentialCheck::FileMissing, "ok", "refused"),
            Some(action(false, "credential_unavailable"))
        );
        assert_eq!(
            daemon_start_precondition(true, CredentialCheck::Ok, "invalid", "unknown"),
            Some(action(false, "endpoint_invalid"))
        );
        assert_eq!(
            daemon_start_precondition(true, CredentialCheck::Ok, "ok", "accepting"),
            Some(action(true, "adopted"))
        );
        assert_eq!(
            daemon_start_precondition(true, CredentialCheck::Ok, "ok", "refused"),
            None
        );
    }

    #[derive(Clone)]
    struct FakeDaemon {
        start: Result<(), DaemonError>,
        stop: Result<(), DaemonError>,
        running: bool,
    }

    impl rclone_domain::DaemonSupervisor for FakeDaemon {
        fn start(&self) -> impl std::future::Future<Output = Result<(), DaemonError>> + Send {
            let start = self.start.clone();
            async move { start }
        }

        fn stop(&self) -> impl std::future::Future<Output = Result<(), DaemonError>> + Send {
            let stop = self.stop.clone();
            async move { stop }
        }

        fn is_running(&self) -> impl std::future::Future<Output = bool> + Send {
            std::future::ready(self.running)
        }
    }

    #[test]
    fn supervised_start_stop_report_closed_codes() {
        use crate::state::block_on_poll;

        let ok = FakeDaemon {
            start: Ok(()),
            stop: Ok(()),
            running: true,
        };
        assert_eq!(
            block_on_poll(start_supervised_with(&ok)),
            SetupActionDto {
                ok: true,
                code: "started"
            }
        );
        assert_eq!(
            block_on_poll(stop_supervised_with(&ok, true, true)),
            SetupActionDto {
                ok: true,
                code: "stopped"
            }
        );
        let failing = FakeDaemon {
            start: Err(DaemonError::SystemdUnavailable),
            stop: Err(DaemonError::StopFailed),
            running: true,
        };
        assert_eq!(
            block_on_poll(start_supervised_with(&failing)),
            SetupActionDto {
                ok: false,
                code: "systemd_unavailable"
            }
        );
        assert_eq!(
            block_on_poll(stop_supervised_with(&failing, true, true)),
            SetupActionDto {
                ok: false,
                code: "stop_failed"
            }
        );
        let idle = FakeDaemon {
            start: Ok(()),
            stop: Ok(()),
            running: false,
        };
        assert_eq!(
            block_on_poll(stop_supervised_with(&idle, true, true)),
            SetupActionDto {
                ok: true,
                code: "not_running"
            },
            "stopping an idle supervisor must not claim a daemon was stopped"
        );
        assert_eq!(
            block_on_poll(stop_supervised_with(&idle, false, true)),
            SetupActionDto {
                ok: false,
                code: "systemd_unavailable"
            },
            "an unqueryable supervisor on an accepting port is unknown, not success"
        );
        assert_eq!(
            block_on_poll(stop_supervised_with(&idle, false, false)),
            SetupActionDto {
                ok: true,
                code: "not_running"
            },
            "with nothing on the port there is genuinely nothing to stop"
        );
    }

    #[test]
    fn session_daemon_flag_marks_and_clears() {
        // Single test touching the process-local flag; take() resets
        // it so order against other tests cannot leak state.
        assert!(!take_session_daemon_started());
        mark_session_daemon_started();
        assert!(take_session_daemon_started());
        assert!(!take_session_daemon_started());
        mark_session_daemon_started();
        clear_session_daemon_started();
        assert!(!take_session_daemon_started());

        // The close question's "keep" branch (spec 011 FR-006) clears the
        // flag without touching systemd, so the Destroyed hook will not
        // stop the daemon afterwards.
        mark_session_daemon_started();
        assert!(session_daemon_started());
        assert!(
            session_daemon_started(),
            "the close gate must peek, not consume the ownership flag"
        );
        let kept = crate::state::block_on_poll(resolve_close_action(true));
        assert_eq!(
            kept,
            SetupActionDto {
                ok: true,
                code: "kept"
            }
        );
        assert!(!take_session_daemon_started());
    }

    #[test]
    fn diagnostics_impl_obeys_the_wire_contract() {
        // ACR PR #596 ADVISORY-5: exercise the real impl instead of
        // asserting a hand-built literal against itself. Invariants are
        // environment-independent: exact ids in order, closed status
        // vocabulary per id, ready consistency with the two gating
        // checks, and codes-only payload (no path/secret-shaped field).
        const ALLOWED: &[(&str, &[&str])] = &[
            ("rclone_binary", &["ok", "missing"]),
            ("credential_env", &["ok", "missing"]),
            (
                "credential_file",
                &[
                    "ok",
                    "env_missing",
                    "file_missing",
                    "unsafe_path",
                    "permission_too_open",
                    "not_utf8",
                    "bad_format",
                    "trailing_newline",
                ],
            ),
            ("endpoint", &["ok", "invalid"]),
            ("daemon_port", &["accepting", "refused", "unknown"]),
            ("systemd", &["ok", "unavailable"]),
        ];
        let dto = setup_diagnostics_impl();
        assert_eq!(dto.checks.len(), ALLOWED.len());
        for (check, (id, statuses)) in dto.checks.iter().zip(ALLOWED.iter()) {
            assert_eq!(check.id, *id);
            assert!(
                statuses.contains(&check.status),
                "status {} for {id} outside closed vocabulary",
                check.status
            );
        }
        let by_id = |id: &str| {
            dto.checks
                .iter()
                .find(|check| check.id == id)
                .map(|check| check.status)
        };
        assert_eq!(
            dto.ready,
            by_id("endpoint") == Some("ok") && by_id("credential_file") == Some("ok"),
            "ready must mirror endpoint+credential validity: {dto:?}"
        );
        assert!(matches!(dto.family, "fedora" | "debian" | "unknown"));
    }
}
