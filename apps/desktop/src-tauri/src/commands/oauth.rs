//! OAuth configuration wizard commands (spec 010 tranche 2).
//!
//! The wizard runs against the ready-mode RC client only: none of these
//! commands is registered in pre-flight mode. Payloads carry a closed
//! status/code vocabulary; the authorization URL is a session value
//! validated to the rclone loopback origin before it crosses to the
//! frontend or to the browser opener.

use std::collections::BTreeMap;
use std::process::{Command, Stdio};

use rclone_domain::{OAuthError, WizardStatus};
use tauri::State;

use crate::dto::{OAuthWizardDto, SetupActionDto};
use crate::state::AppState;

fn wizard_dto(
    status: &'static str,
    auth_url: Option<String>,
    code: &'static str,
) -> OAuthWizardDto {
    OAuthWizardDto {
        status,
        auth_url,
        code,
    }
}

fn oauth_error_code(error: &OAuthError) -> &'static str {
    match error {
        OAuthError::AlreadyRunning => "already_running",
        OAuthError::NotRunning => "not_running",
        OAuthError::UnsupportedStep => "unsupported_step",
        OAuthError::AuthUrlUnavailable => "auth_url_unavailable",
        OAuthError::Transport => "transport",
        OAuthError::NameExists => "name_exists",
        OAuthError::PortUnavailable => "oauth_port_unavailable",
    }
}

fn status_dto(status: WizardStatus) -> OAuthWizardDto {
    match status {
        WizardStatus::Idle => wizard_dto("idle", None, "ok"),
        WizardStatus::Running { auth_url } => wizard_dto("running", auth_url, "ok"),
        WizardStatus::Done => wizard_dto("done", None, "ok"),
        WizardStatus::Failed => wizard_dto("failed", None, "failed"),
    }
}

/// Starts the OAuth wizard for a new remote. On success the payload
/// carries the loopback authorization URL for the browser; failures
/// are closed codes with no daemon detail.
///
/// # Errors
///
/// Currently always returns `Ok`; flow failures ride in the payload's
/// closed `code` instead of the IPC error channel.
#[tauri::command]
pub async fn oauth_wizard_start(
    state: State<'_, AppState>,
    name: String,
    remote_type: String,
    parameters: BTreeMap<String, String>,
) -> Result<OAuthWizardDto, String> {
    let Some(wizard) = state.oauth_wizard() else {
        return Ok(wizard_dto("failed", None, "transport"));
    };
    Ok(
        match wizard
            .wizard_start_erased(&name, &remote_type, &parameters)
            .await
        {
            Ok(auth_url) => wizard_dto("running", Some(auth_url), "started"),
            Err(error) => wizard_dto("failed", None, oauth_error_code(&error)),
        },
    )
}

/// Polls the active wizard flow's observable state.
///
/// # Errors
///
/// Currently always returns `Ok`; transport failures ride in the
/// payload's closed `code`.
#[tauri::command]
pub async fn oauth_wizard_status(state: State<'_, AppState>) -> Result<OAuthWizardDto, String> {
    let Some(wizard) = state.oauth_wizard() else {
        return Ok(wizard_dto("idle", None, "ok"));
    };
    Ok(match wizard.wizard_status_erased().await {
        Ok(status) => status_dto(status),
        Err(error) => wizard_dto("failed", None, oauth_error_code(&error)),
    })
}

/// Cancels the active wizard flow, if any.
///
/// # Errors
///
/// Currently always returns `Ok`; failures ride in the payload's
/// closed `code`.
#[tauri::command]
pub async fn oauth_wizard_cancel(state: State<'_, AppState>) -> Result<SetupActionDto, String> {
    let Some(wizard) = state.oauth_wizard() else {
        return Ok(SetupActionDto {
            ok: false,
            code: "not_running",
        });
    };
    Ok(match wizard.wizard_cancel_erased().await {
        Ok(()) => SetupActionDto {
            ok: true,
            code: "cancelled",
        },
        Err(error) => SetupActionDto {
            ok: false,
            code: oauth_error_code(&error),
        },
    })
}

/// Opens the wizard authorization URL in the user's browser.
///
/// Only the exact rclone loopback origin is accepted; anything else is
/// refused before any process is spawned. The opener is a fixed argv
/// (`xdg-open <url>`, no shell), so the URL cannot inject arguments
/// beyond the validated origin and path.
#[tauri::command]
#[must_use]
pub fn open_oauth_url(url: String) -> SetupActionDto {
    let valid = valid_open_target(&url);
    let opened = valid && spawn_browser(&url);
    drop(url);
    if opened {
        SetupActionDto {
            ok: true,
            code: "opened",
        }
    } else if valid {
        SetupActionDto {
            ok: false,
            code: "open_failed",
        }
    } else {
        SetupActionDto {
            ok: false,
            code: "invalid_url",
        }
    }
}

fn valid_open_target(url: &str) -> bool {
    url.starts_with("http://127.0.0.1:53682/")
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn spawn_browser(url: &str) -> bool {
    Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::valid_open_target;

    /// Regression guard for ACR PR #623 B1: the wizard commands belong
    /// to the ready-mode handler only (the wizard client is attached
    /// there), never to the pre-flight handler.
    #[test]
    fn wizard_commands_live_in_ready_handler_only() {
        let source = include_str!("../main.rs");
        let preflight_start = source.find("fn run_preflight").expect("preflight fn");
        let main_start = source.find("fn main()").expect("main fn");
        let preflight = &source[preflight_start..main_start];
        let ready = &source[main_start..];
        for command in [
            "oauth_wizard_start",
            "oauth_wizard_status",
            "oauth_wizard_cancel",
            "open_oauth_url",
        ] {
            assert!(
                !preflight.contains(command),
                "{command} must not be registered in pre-flight mode"
            );
            assert!(
                ready.contains(command),
                "{command} must be registered in ready mode"
            );
        }
    }

    #[test]
    fn open_target_is_exactly_the_rclone_loopback_origin() {
        assert!(valid_open_target(
            "http://127.0.0.1:53682/auth?state=abc123"
        ));
        assert!(!valid_open_target("http://127.0.0.1:9999/auth"));
        assert!(!valid_open_target("https://127.0.0.1:53682/auth"));
        assert!(!valid_open_target("http://127.0.0.1:53682.evil/auth"));
        assert!(!valid_open_target("http://user@127.0.0.1:53682/auth"));
        assert!(!valid_open_target("http://127.0.0.1:53682/auth?x=a b"));
    }
}
