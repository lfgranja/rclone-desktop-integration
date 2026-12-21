//! Deterministic tests for the `list_remotes` IPC command.
//!
//! The RC bridge fake exposes only read-only operations. No rclone process,
//! socket, credential file or state store participates.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use rclone_desktop::commands::remotes::list_remotes_impl;
use rclone_desktop::state::{ErasedRcClient, ErasedStatusSource};
use rclone_desktop::AppState;
use rclone_domain::{BindMode, CanonicalState, ManagedPath, MountEntry, RcConfig, StatusError};
use rclone_infra::FakeStatusSource;

const MOUNT_ROOT: &str = "/mnt/rclone";
const MOUNT_ID: &str = "remote-1";

#[derive(Debug, Default)]
struct BridgeCalls {
    validate: usize,
    list_remotes: usize,
}

struct FakeRcBridge {
    config: RcConfig,
    remotes: Result<Vec<String>, StatusError>,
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
        self.calls
            .lock()
            .expect("call log must not be poisoned")
            .list_remotes += 1;
        let remotes = match &self.remotes {
            Ok(names) => Ok(names.clone()),
            Err(StatusError::Unauthorized) => Err(StatusError::Unauthorized),
            Err(StatusError::Unavailable) => Err(StatusError::Unavailable),
            Err(StatusError::Timeout) => Err(StatusError::Timeout),
            Err(StatusError::InvalidConfig { detail }) => Err(StatusError::InvalidConfig {
                detail: detail.clone(),
            }),
        };
        Box::pin(async move { remotes })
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
        // The read-only listing command never exercises creation.
        Box::pin(async { Ok(()) })
    }

    fn update_remote_parameters<'a>(
        &'a self,
        _name: &'a str,
        _parameters: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The read-only listing command never exercises parameter updates.
        Box::pin(async { Ok(()) })
    }

    fn remove_remote<'a>(
        &'a self,
        _name: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The read-only listing command never exercises removal.
        Box::pin(async { Ok(()) })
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

fn make_state(
    config: RcConfig,
    remotes: Result<Vec<String>, StatusError>,
) -> (AppState, Arc<Mutex<BridgeCalls>>) {
    let source = FakeStatusSource::new(
        [(
            ManagedPath::new(MOUNT_ROOT),
            CanonicalState::LocalAvailable,
            None,
        )],
        1,
    )
    .with_mount_id(MOUNT_ID)
    .with_observed_at(1);
    let calls = Arc::new(Mutex::new(BridgeCalls::default()));
    let bridge = FakeRcBridge {
        config,
        remotes,
        calls: Arc::clone(&calls),
    };
    let status_source: Arc<dyn ErasedStatusSource> = Arc::new(source);
    let rc_client: Arc<dyn ErasedRcClient> = Arc::new(bridge);
    let app_state = AppState::new(
        status_source,
        vec![(PathBuf::from(MOUNT_ROOT), MOUNT_ID.to_owned())],
    )
    .with_rc_client(rc_client);
    (app_state, calls)
}

fn assert_calls(calls: &Mutex<BridgeCalls>, validate: usize, list_remotes: usize) {
    let snapshot = calls.lock().expect("call log must not be poisoned");
    assert_eq!(snapshot.validate, validate);
    assert_eq!(snapshot.list_remotes, list_remotes);
}

#[tokio::test]
async fn lists_remote_names_from_rc_bridge() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        Ok(vec!["alpha".to_owned(), "beta".to_owned()]),
    );

    let remotes = list_remotes_impl(&state)
        .await
        .expect("list_remotes must return remote names");

    assert_eq!(remotes, vec!["alpha".to_owned(), "beta".to_owned()]);
    assert_calls(&calls, 1, 1);
}

#[tokio::test]
async fn invalid_endpoint_is_rejected_before_listing() {
    let (state, calls) = make_state(rc_config(""), Ok(vec!["alpha".to_owned()]));

    let error = list_remotes_impl(&state)
        .await
        .expect_err("invalid endpoint must be rejected");

    assert_eq!(error, "RC endpoint configuration is invalid");
    assert!(
        !error.contains("http"),
        "endpoint text must never cross IPC"
    );
    assert_calls(&calls, 1, 0);
}

#[tokio::test]
async fn bridge_failure_returns_fixed_error_without_leaking_details() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        Err(StatusError::Unavailable),
    );

    let error = list_remotes_impl(&state)
        .await
        .expect_err("bridge failure must be surfaced as fixed error");

    assert_eq!(error, "unable to list rclone remotes");
    assert!(!error.to_lowercase().contains("token"));
    assert!(!error.to_lowercase().contains("password"));
    assert_calls(&calls, 1, 1);
}
