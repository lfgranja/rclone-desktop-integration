//! Deterministic tests for the `create_remote` IPC command.
//!
//! The RC bridge fake records endpoint validation and the exact
//! [`RemoteConfig`] forwarded to creation, and its creation result is
//! configurable. The status source is in memory. No rclone process, socket,
//! credential file or state store participates.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use rclone_desktop::commands::remotes::create_remote_impl;
use rclone_desktop::state::{ErasedRcClient, ErasedStatusSource};
use rclone_desktop::AppState;
use rclone_domain::{
    BindMode, CanonicalState, ManagedPath, MountEntry, RcConfig, RemoteConfig, StatusError,
};
use rclone_infra::FakeStatusSource;

const MOUNT_ROOT: &str = "/mnt/rclone";
const MOUNT_ID: &str = "remote-1";

/// A parameter value that must never appear in an error or the captured config
/// debug output.
const SECRET_VALUE: &str = "s3cr3t-access-key";

#[derive(Debug, Default)]
struct BridgeCalls {
    validate: usize,
    add_remote: usize,
    created: Vec<RemoteConfig>,
}

/// Which result the fake bridge returns from `add_remote`.
#[derive(Clone, Copy)]
enum AddOutcome {
    Ok,
    Unauthorized,
    Unavailable,
    Timeout,
    InvalidConfig,
}

struct FakeRcBridge {
    config: RcConfig,
    outcome: AddOutcome,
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
        config: &'a RemoteConfig,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        {
            let mut calls = self.calls.lock().expect("call log must not be poisoned");
            calls.add_remote += 1;
            calls.created.push(config.clone());
        }
        let result = match self.outcome {
            AddOutcome::Ok => Ok(()),
            AddOutcome::Unauthorized => Err(StatusError::Unauthorized),
            AddOutcome::Unavailable => Err(StatusError::Unavailable),
            AddOutcome::Timeout => Err(StatusError::Timeout),
            AddOutcome::InvalidConfig => Err(StatusError::InvalidConfig {
                detail: format!(
                    "access_key_id={SECRET_VALUE} token=endpoint-token \
                     http://127.0.0.1:5572 password=hunter2"
                ),
            }),
        };
        Box::pin(async move { result })
    }

    fn update_remote_parameters<'a>(
        &'a self,
        _name: &'a str,
        _parameters: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The creation command never exercises parameter updates.
        Box::pin(async { Ok(()) })
    }

    fn remove_remote<'a>(
        &'a self,
        _name: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        // The creation command never exercises removal.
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

fn parameters() -> BTreeMap<String, String> {
    BTreeMap::from([
        ("access_key_id".to_owned(), "AKIAEXAMPLE".to_owned()),
        ("region".to_owned(), "us-east-1".to_owned()),
        ("secret_access_key".to_owned(), SECRET_VALUE.to_owned()),
    ])
}

fn make_state(config: RcConfig, outcome: AddOutcome) -> (AppState, Arc<Mutex<BridgeCalls>>) {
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
    for fragment in ["token", "password", "secret", "http", "/mnt", SECRET_VALUE] {
        assert!(
            !error.to_lowercase().contains(&fragment.to_lowercase()),
            "creation details must never cross IPC"
        );
    }
    assert!(!error.contains("AKIAEXAMPLE"));
    assert!(!error.contains("127.0.0.1"));
    assert!(!error.contains("access_key_id"));
    assert!(!error.contains("region"));
}

#[tokio::test]
async fn trims_name_and_provider_and_forwards_parameters_exactly() {
    let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), AddOutcome::Ok);

    create_remote_impl(
        &state,
        "  s3  ".to_owned(),
        "  s3 ".to_owned(),
        parameters(),
    )
    .await
    .expect("creation of a trimmed remote must succeed");

    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 1);
    assert_eq!(calls.add_remote, 1);
    assert_eq!(calls.created.len(), 1);
    let created = &calls.created[0];
    assert_eq!(created.name(), "s3");
    assert_eq!(created.provider(), "s3");
    assert_eq!(created.parameters(), &parameters());
}

#[tokio::test]
async fn blank_name_and_provider_are_rejected_before_any_rc_call() {
    for name in ["", "   ", "\t\n"] {
        let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), AddOutcome::Ok);

        let error = create_remote_impl(&state, name.to_owned(), "s3".to_owned(), parameters())
            .await
            .expect_err("a blank name must be rejected");

        assert_eq!(error, "remote name is required");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.add_remote, 0);
        assert_eq!(calls.created, Vec::<RemoteConfig>::new());
    }

    for provider in ["", "   ", "\t\n"] {
        let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), AddOutcome::Ok);

        let error = create_remote_impl(&state, "s3".to_owned(), provider.to_owned(), parameters())
            .await
            .expect_err("a blank provider must be rejected");

        assert_eq!(error, "remote provider is required");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.add_remote, 0);
        assert_eq!(calls.created, Vec::<RemoteConfig>::new());
    }
}

#[tokio::test]
async fn create_rejects_path_escape_names_before_any_rc_call() {
    for name in [".", "..", "../x", "a/b", "a\\b"] {
        let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), AddOutcome::Ok);

        let error = create_remote_impl(&state, name.to_owned(), "s3".to_owned(), parameters())
            .await
            .expect_err("an invalid name must be rejected");

        assert_eq!(error, "remote name is invalid");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.add_remote, 0);
        assert_eq!(calls.created, Vec::<RemoteConfig>::new());
    }
}

#[tokio::test]
async fn bridge_failures_return_one_fixed_error_without_leaking() {
    for outcome in [
        AddOutcome::Unauthorized,
        AddOutcome::Unavailable,
        AddOutcome::Timeout,
        AddOutcome::InvalidConfig,
    ] {
        let (state, calls) = make_state(rc_config("http://127.0.0.1:5572"), outcome);

        let error = create_remote_impl(&state, "s3".to_owned(), "s3".to_owned(), parameters())
            .await
            .expect_err("a bridge failure must be surfaced as a fixed error");

        assert_eq!(error, "unable to create rclone remote");
        assert_never_leaks(&error);
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 1);
        assert_eq!(calls.add_remote, 1);
    }
}

#[tokio::test]
async fn missing_rc_bridge_is_reported_as_invalid_endpoint() {
    let state = make_state_without_rc();

    let error = create_remote_impl(&state, "s3".to_owned(), "s3".to_owned(), parameters())
        .await
        .expect_err("a missing RC bridge must be reported");

    assert_eq!(error, "RC endpoint configuration is invalid");
    assert_never_leaks(&error);
}

#[tokio::test]
async fn invalid_endpoint_is_rejected_before_creation() {
    let (state, calls) = make_state(rc_config(""), AddOutcome::Ok);

    let error = create_remote_impl(&state, "s3".to_owned(), "s3".to_owned(), parameters())
        .await
        .expect_err("an invalid endpoint must be rejected before creation");

    assert_eq!(error, "RC endpoint configuration is invalid");
    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 1);
    assert_eq!(calls.add_remote, 0);
    assert_eq!(calls.created, Vec::<RemoteConfig>::new());
}
