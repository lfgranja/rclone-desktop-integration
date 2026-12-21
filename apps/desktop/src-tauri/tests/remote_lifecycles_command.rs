//! Deterministic tests for the `remote_lifecycles` IPC command.
//!
//! The RC bridge fake exposes only read-only operations and the status source
//! is in memory. No rclone process, socket, credential file or state store
//! participates. Call counters pin the exact read operations the command
//! performs: endpoint validation, remote listing and mount listing.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use rclone_desktop::commands::remotes::remote_lifecycles_impl;
use rclone_desktop::dto::RemoteLifecycleDto;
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
    list_mounts: usize,
}

/// RC bridge double for a read-only command: removal is a stub and there is no
/// process-spawning surface.
struct FakeRcBridge {
    config: RcConfig,
    remotes: Result<Vec<String>, StatusError>,
    mounts: Result<Vec<MountEntry>, StatusError>,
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
        self.calls
            .lock()
            .expect("call log must not be poisoned")
            .list_mounts += 1;
        let mounts = match &self.mounts {
            Ok(entries) => Ok(entries.clone()),
            Err(StatusError::Unauthorized) => Err(StatusError::Unauthorized),
            Err(StatusError::Unavailable) => Err(StatusError::Unavailable),
            Err(StatusError::Timeout) => Err(StatusError::Timeout),
            Err(StatusError::InvalidConfig { detail }) => Err(StatusError::InvalidConfig {
                detail: detail.clone(),
            }),
        };
        Box::pin(async move { mounts })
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
        // The read-only lifecycle listing command never exercises creation.
        Box::pin(async { Ok(()) })
    }

    fn update_remote_parameters<'a>(
        &'a self,
        _name: &'a str,
        _parameters: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The read-only lifecycle listing command never exercises parameter updates.
        Box::pin(async { Ok(()) })
    }

    fn remove_remote<'a>(
        &'a self,
        _name: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The read-only lifecycle listing command never exercises removal.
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
    mounts: Result<Vec<MountEntry>, StatusError>,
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
        mounts,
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

fn assert_calls(
    calls: &Mutex<BridgeCalls>,
    validate: usize,
    list_remotes: usize,
    list_mounts: usize,
) {
    let snapshot = calls.lock().expect("call log must not be poisoned");
    assert_eq!(snapshot.validate, validate);
    assert_eq!(snapshot.list_remotes, list_remotes);
    assert_eq!(snapshot.list_mounts, list_mounts);
}

fn lifecycle(name: &str, outcome: &'static str) -> RemoteLifecycleDto {
    RemoteLifecycleDto {
        name: name.to_owned(),
        lifecycle: outcome,
    }
}

#[tokio::test]
async fn projects_connected_and_disconnected_remotes_in_order() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        Ok(vec!["gdrive".to_owned(), "s3".to_owned()]),
        Ok(vec![MountEntry::new("gdrive:photos", "/mnt/gdrive")]),
    );

    let projected = remote_lifecycles_impl(&state)
        .await
        .expect("lifecycle projection must succeed");

    assert_eq!(
        projected,
        vec![
            lifecycle("gdrive", "Connected"),
            lifecycle("s3", "Disconnected")
        ]
    );
    assert_calls(&calls, 1, 1, 1);
}

#[tokio::test]
async fn mount_listing_failure_returns_fixed_error_without_leaking_details() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        Ok(vec!["gdrive".to_owned()]),
        Err(StatusError::Unavailable),
    );

    let error = remote_lifecycles_impl(&state)
        .await
        .expect_err("mount listing failure must be surfaced as a fixed error");

    assert_eq!(error, "unable to list rclone mounts");
    for secret in ["token", "password", "http", "/mnt"] {
        assert!(
            !error.to_lowercase().contains(secret),
            "mount details must never cross IPC"
        );
    }
    assert_calls(&calls, 1, 1, 1);
}

#[tokio::test]
async fn invalid_endpoint_is_rejected_before_listing() {
    let (state, calls) = make_state(
        rc_config(""),
        Ok(vec!["gdrive".to_owned()]),
        Ok(vec![MountEntry::new("gdrive:photos", "/mnt/gdrive")]),
    );

    let error = remote_lifecycles_impl(&state)
        .await
        .expect_err("an invalid endpoint must be rejected before any RC query");

    assert_eq!(error, "RC endpoint configuration is invalid");
    assert!(
        !error.contains("http"),
        "endpoint text must never cross IPC"
    );
    assert_calls(&calls, 1, 0, 0);
}
