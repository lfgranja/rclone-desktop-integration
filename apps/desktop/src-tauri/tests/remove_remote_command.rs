//! Deterministic tests for the `remove_remote` IPC command.
//!
//! The RC bridge fake records endpoint validation and the exact name passed to
//! removal, and its removal result is configurable. The status source is in
//! memory. No rclone process, socket, credential file or state store
//! participates.

#![forbid(unsafe_code)]

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use rclone_desktop::commands::remotes::remove_remote_impl;
use rclone_desktop::state::{ErasedRcClient, ErasedStatusSource};
use rclone_desktop::AppState;
use rclone_domain::{BindMode, CanonicalState, ManagedPath, MountEntry, RcConfig, StatusError};
use rclone_infra::FakeStatusSource;

const MOUNT_ROOT: &str = "/mnt/rclone";
const MOUNT_ID: &str = "remote-1";

#[derive(Debug, Default)]
struct BridgeCalls {
    validate: usize,
    remove_remote: usize,
    removed_names: Vec<String>,
}

/// Which result the fake bridge returns from `remove_remote`.
#[derive(Clone, Copy)]
enum RemoveOutcome {
    Ok,
    Unauthorized,
    Unavailable,
    Timeout,
    InvalidConfig,
}

struct FakeRcBridge {
    config: RcConfig,
    outcome: RemoveOutcome,
    calls: Arc<Mutex<BridgeCalls>>,
}

impl ErasedRcClient for FakeRcBridge {
    fn validate(&self) -> Result<(), StatusError> {
        self.calls
            .lock()
            .expect("call log must not be poisoned")
            .validate += 1;
        self.config.validate()
    }

    fn list_remotes<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn list_mounts<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<MountEntry>, StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn vfs_list<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<MountEntry>, StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn vfs_stats<'a>(
        &'a self,
        _fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<rclone_domain::VfsCacheStats, StatusError>> + Send + 'a>>
    {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    fn disk_usage<'a>(
        &'a self,
        _path: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<rclone_domain::DiskUsage, StatusError>> + Send + 'a>>
    {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    fn mount_options_schema<'a>(
        &'a self,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<rclone_domain::MountOptionsSchema, StatusError>> + Send + 'a,
        >,
    > {
        Box::pin(async { Ok(rclone_domain::MountOptionsSchema::default()) })
    }

    fn mount_remote_with_options<'a>(
        &'a self,
        _name: &'a str,
        _mount_point: &'a str,
        _options: &'a rclone_domain::MountOptionsDraft,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(()) })
    }

    fn add_remote<'a>(
        &'a self,
        _config: &'a rclone_domain::RemoteConfig,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The removal command never exercises creation.
        Box::pin(async { Ok(()) })
    }

    fn update_remote_parameters<'a>(
        &'a self,
        _name: &'a str,
        _parameters: &'a std::collections::BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The removal command never exercises parameter updates.
        Box::pin(async { Ok(()) })
    }

    fn remove_remote<'a>(
        &'a self,
        name: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        {
            let mut calls = self.calls.lock().expect("call log must not be poisoned");
            calls.remove_remote += 1;
            calls.removed_names.push(name.to_owned());
        }
        let result = match self.outcome {
            RemoveOutcome::Ok => Ok(()),
            RemoveOutcome::Unauthorized => Err(StatusError::Unauthorized),
            RemoveOutcome::Unavailable => Err(StatusError::Unavailable),
            RemoveOutcome::Timeout => Err(StatusError::Timeout),
            RemoveOutcome::InvalidConfig => Err(StatusError::InvalidConfig {
                detail: "token=secret http://127.0.0.1:5572 password=hunter2".to_owned(),
            }),
        };
        Box::pin(async move { result })
    }

    fn mount_remote<'a>(
        &'a self,
        _name: &'a str,
        _mount_point: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(()) })
    }

    fn unmount_remote<'a>(
        &'a self,
        _mount_point: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(()) })
    }

    fn transfer_snapshot<'a>(
        &'a self,
    ) -> Pin<
        Box<dyn Future<Output = Result<rclone_domain::TransferSnapshot, StatusError>> + Send + 'a>,
    > {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    fn stop_job<'a>(
        &'a self,
        _job_id: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    fn remote_quota<'a>(
        &'a self,
        _fs: &'a str,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<Option<rclone_domain::RemoteQuota>, StatusError>>
                + Send
                + 'a,
        >,
    > {
        Box::pin(async { Ok(None) })
    }
}

fn rc_config(endpoint: &str) -> RcConfig {
    RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true)
}

fn status_source() -> Arc<dyn ErasedStatusSource> {
    Arc::new(
        FakeStatusSource::new(
            [(
                ManagedPath::new(MOUNT_ROOT),
                CanonicalState::LocalAvailable,
                None,
            )],
            1,
        )
        .with_mount_id(MOUNT_ID)
        .with_observed_at(1),
    )
}

fn make_state(config: RcConfig, outcome: RemoveOutcome) -> (AppState, Arc<Mutex<BridgeCalls>>) {
    let calls = Arc::new(Mutex::new(BridgeCalls::default()));
    let bridge = FakeRcBridge {
        config,
        outcome,
        calls: Arc::clone(&calls),
    };
    let rc_client: Arc<dyn ErasedRcClient> = Arc::new(bridge);
    let app_state = AppState::new(
        status_source(),
        vec![(PathBuf::from(MOUNT_ROOT), MOUNT_ID.to_owned())],
    )
    .with_rc_client(rc_client);
    (app_state, calls)
}

fn make_state_without_rc() -> AppState {
    AppState::new(
        status_source(),
        vec![(PathBuf::from(MOUNT_ROOT), MOUNT_ID.to_owned())],
    )
}

fn assert_never_leaks(error: &str) {
    for fragment in ["token", "password", "secret", "http", "/mnt"] {
        assert!(
            !error.to_lowercase().contains(fragment),
            "removal details must never cross IPC"
        );
    }
    assert!(!error.contains("hunter2"));
    assert!(!error.contains("127.0.0.1"));
}

#[tokio::test]
async fn trims_name_and_removes_once() {
    let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), RemoveOutcome::Ok);

    remove_remote_impl(&state, "  s3  ".to_owned())
        .await
        .expect("removal of a trimmed name must succeed");

    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 1);
    assert_eq!(calls.remove_remote, 1);
    assert_eq!(calls.removed_names, vec!["s3".to_owned()]);
}

#[tokio::test]
async fn blank_names_are_rejected_before_any_rc_call() {
    for name in ["", "   ", "\t\n"] {
        let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), RemoveOutcome::Ok);

        let error = remove_remote_impl(&state, name.to_owned())
            .await
            .expect_err("a blank name must be rejected");

        assert_eq!(error, "remote name is required");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.remove_remote, 0);
        assert_eq!(calls.removed_names, Vec::<String>::new());
    }
}

#[tokio::test]
async fn remove_rejects_path_escape_names_before_any_rc_call() {
    for name in [".", "..", "../x", "a/b", "a\\b"] {
        let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), RemoveOutcome::Ok);

        let error = remove_remote_impl(&state, name.to_owned())
            .await
            .expect_err("an invalid name must be rejected");

        assert_eq!(error, "remote name is invalid");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.remove_remote, 0);
        assert_eq!(calls.removed_names, Vec::<String>::new());
    }
}

#[tokio::test]
async fn bridge_failures_return_one_fixed_error_without_leaking() {
    for outcome in [
        RemoveOutcome::Unauthorized,
        RemoveOutcome::Unavailable,
        RemoveOutcome::Timeout,
        RemoveOutcome::InvalidConfig,
    ] {
        let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), outcome);

        let error = remove_remote_impl(&state, "s3".to_owned())
            .await
            .expect_err("a bridge failure must be surfaced as a fixed error");

        assert_eq!(error, "unable to remove rclone remote");
        assert_never_leaks(&error);
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 1);
        assert_eq!(calls.remove_remote, 1);
    }
}

#[tokio::test]
async fn missing_rc_bridge_is_reported_as_invalid_endpoint() {
    let state = make_state_without_rc();

    let error = remove_remote_impl(&state, "s3".to_owned())
        .await
        .expect_err("a missing RC bridge must be reported");

    assert_eq!(error, "RC endpoint configuration is invalid");
    assert_never_leaks(&error);
}

#[tokio::test]
async fn invalid_endpoint_is_rejected_before_removal() {
    let (state, calls) = make_state(rc_config(""), RemoveOutcome::Ok);

    let error = remove_remote_impl(&state, "s3".to_owned())
        .await
        .expect_err("an invalid endpoint must be rejected before removal");

    assert_eq!(error, "RC endpoint configuration is invalid");
    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 1);
    assert_eq!(calls.remove_remote, 0);
}
