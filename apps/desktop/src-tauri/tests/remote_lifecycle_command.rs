//! Deterministic tests for the `remote_lifecycle` IPC command.
//!
//! The RC bridge fake exposes only the two read-only operations the command
//! is allowed to use, and the status source is in memory. No rclone process,
//! socket, credential file or state store participates: a shell-out or a
//! persisted-state write is not reachable from this wiring. Call counters pin
//! the exact read operations the command performs.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use rclone_desktop::commands::remotes::remote_lifecycle_impl;
use rclone_desktop::state::{ErasedRcClient, ErasedStatusSource};
use rclone_desktop::AppState;
use rclone_domain::{BindMode, CanonicalState, ManagedPath, MountEntry, RcConfig, StatusError};
use rclone_infra::FakeStatusSource;

const MOUNT_ROOT: &str = "/mnt/rclone";
const MOUNT_ID: &str = "remote-1";
const VFS_PATH: &str = "/mnt/rclone/file.txt";

#[derive(Debug, Default)]
struct BridgeCalls {
    config: usize,
    validate: usize,
    list_remotes: usize,
}

/// RC bridge double for a read-only command: removal is a stub and there is no
/// process-spawning surface.
struct FakeRcBridge {
    config: RcConfig,
    remotes: Vec<String>,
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
        let remotes = self.remotes.clone();
        Box::pin(async move { Ok(remotes) })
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
        // The read-only lifecycle command never exercises creation.
        Box::pin(async { Ok(()) })
    }

    fn update_remote_parameters<'a>(
        &'a self,
        _name: &'a str,
        _parameters: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The read-only lifecycle command never exercises parameter updates.
        Box::pin(async { Ok(()) })
    }

    fn remove_remote<'a>(
        &'a self,
        _name: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The read-only lifecycle command never exercises removal.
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
    remotes: Vec<String>,
    stale_observation: bool,
) -> (AppState, Arc<Mutex<BridgeCalls>>) {
    let source = FakeStatusSource::new(
        [
            (
                ManagedPath::new(MOUNT_ROOT),
                CanonicalState::LocalAvailable,
                None,
            ),
            (
                ManagedPath::new(VFS_PATH),
                CanonicalState::LocalAvailable,
                None,
            ),
        ],
        1,
    )
    .with_mount_id(MOUNT_ID)
    .with_observed_at(1)
    .with_stale(stale_observation);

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
    assert_eq!(
        snapshot.config, 0,
        "the command must not read raw endpoint config"
    );
    assert_eq!(snapshot.validate, validate);
    assert_eq!(snapshot.list_remotes, list_remotes);
}

#[tokio::test]
async fn connected_when_current_mount_and_matching_vfs_are_present() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        vec![MOUNT_ID.to_owned()],
        false,
    );
    let paths = vec![MOUNT_ROOT.to_owned(), VFS_PATH.to_owned()];

    let first = remote_lifecycle_impl(&state, MOUNT_ID.to_owned(), paths.clone())
        .await
        .expect("lifecycle projection must succeed");
    assert_eq!(first, "Connected");
    assert_calls(&calls, 1, 1);

    // Projection is stateless: replaying the same inputs yields the same
    // outcome without writing or reusing any operational state.
    let second = remote_lifecycle_impl(&state, MOUNT_ID.to_owned(), paths)
        .await
        .expect("replayed projection must succeed");
    assert_eq!(second, first);
    assert_calls(&calls, 2, 2);
}

#[tokio::test]
async fn unknown_remote_name_is_invalid() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        vec!["other-remote".to_owned()],
        false,
    );

    let outcome = remote_lifecycle_impl(
        &state,
        MOUNT_ID.to_owned(),
        vec![MOUNT_ROOT.to_owned(), VFS_PATH.to_owned()],
    )
    .await
    .expect("a missing remote is a lifecycle outcome, not an IPC error");

    assert_eq!(outcome, "Invalid");
    assert_calls(&calls, 1, 1);
}

#[tokio::test]
async fn current_mount_without_vfs_is_disconnected() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        vec![MOUNT_ID.to_owned()],
        false,
    );

    let outcome = remote_lifecycle_impl(&state, MOUNT_ID.to_owned(), vec![MOUNT_ROOT.to_owned()])
        .await
        .expect("lifecycle projection must succeed");

    assert_eq!(outcome, "Disconnected");
    assert_calls(&calls, 1, 1);
}

#[tokio::test]
async fn stale_observations_are_disconnected_instead_of_reused() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        vec![MOUNT_ID.to_owned()],
        true,
    );

    let outcome = remote_lifecycle_impl(
        &state,
        MOUNT_ID.to_owned(),
        vec![MOUNT_ROOT.to_owned(), VFS_PATH.to_owned()],
    )
    .await
    .expect("stale observations are a lifecycle outcome, not an IPC error");

    assert_eq!(outcome, "Disconnected");
    assert_calls(&calls, 1, 1);
}

#[tokio::test]
async fn invalid_endpoint_is_rejected_before_listing_remotes() {
    let (state, calls) = make_state(rc_config(""), vec![MOUNT_ID.to_owned()], false);

    let error = remote_lifecycle_impl(
        &state,
        MOUNT_ID.to_owned(),
        vec![MOUNT_ROOT.to_owned(), VFS_PATH.to_owned()],
    )
    .await
    .expect_err("an invalid endpoint must be rejected before any RC query");

    assert_eq!(error, "RC endpoint configuration is invalid");
    assert!(
        !error.contains("http"),
        "endpoint text must never cross IPC"
    );
    assert_calls(&calls, 1, 0);
}
