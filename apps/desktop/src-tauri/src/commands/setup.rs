//! Read-only first-run diagnostics (spec 009).
//!
//! Every probe here is side-effect free: the rclone binary is detected by
//! PATH existence (never executed), the daemon port by a short TCP connect
//! to the already-validated loopback endpoint, and the credential
//! precondition by [`diagnose_credential`], which classifies without
//! exposing bytes. This module registers the single command reachable in
//! pre-flight mode, so it must never grow a privileged sibling.

use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::time::Duration;

use rclone_domain::{BindMode, RcConfig};
use rclone_infra::{diagnose_credential, CredentialCheck};

use crate::dto::{SetupCheckDto, SetupDiagnosticsDto};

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
    let endpoint =
        std::env::var("RCLONE_RC_ENDPOINT").unwrap_or_else(|_| DEFAULT_ENDPOINT.to_owned());
    let (endpoint_status, probe_target) = endpoint_probe(&endpoint);

    let credential_root = std::env::var("RCLONE_CREDENTIAL_ROOT")
        .ok()
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    let credential = diagnose_credential(credential_root.as_deref());

    let binary_status = if rclone_binary_present() {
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
        ],
    }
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

fn rclone_binary_present() -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    binary_in_dirs(&std::env::split_paths(&path).collect::<Vec<_>>())
}

fn binary_in_dirs(dirs: &[PathBuf]) -> bool {
    dirs.iter().any(|dir| {
        let candidate = dir.join("rclone");
        let Ok(metadata) = std::fs::metadata(&candidate) else {
            return false;
        };
        if !metadata.is_file() {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            metadata.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        {
            true
        }
    })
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
