//! Deterministic tests for the `mount_remote` and `unmount_remote` IPC commands.
//!
//! The RC bridge fake records validation and the exact arguments passed to the
//! bridge. Mount points are created inside a test-owned temp directory. No
//! rclone process, socket, credential file or state store participates.

#![forbid(unsafe_code)]

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use rclone_desktop::commands::remotes::{
    mount_remote_impl, mount_remote_with_options_impl, unmount_remote_impl,
};
use rclone_desktop::dto::MountSelectionDto;
use rclone_desktop::state::{ErasedRcClient, ErasedStatusSource};
use rclone_desktop::AppState;
use rclone_domain::{BindMode, CanonicalState, ManagedPath, MountEntry, RcConfig, StatusError};
use rclone_infra::FakeStatusSource;

static UNIQUE: AtomicU64 = AtomicU64::new(0);

const MOUNT_ID: &str = "remote-1";

#[derive(Debug, Default)]
struct BridgeCalls {
    validate: usize,
    mount_remote: usize,
    mount_with_options: usize,
    unmount_remote: usize,
    mounted: Vec<(String, String)>,
    mounted_with_options: Vec<(String, String, rclone_domain::MountOptionsDraft)>,
    unmounted: Vec<String>,
}

#[derive(Clone, Copy)]
enum Outcome {
    Ok,
    Unauthorized,
    Unavailable,
    Timeout,
    InvalidConfig,
}

struct FakeRcBridge {
    config: RcConfig,
    mount_outcome: Outcome,
    unmount_outcome: Outcome,
    schema: rclone_domain::MountOptionsSchema,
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
        let schema = self.schema.clone();
        Box::pin(async move { Ok(schema) })
    }

    fn mount_remote_with_options<'a>(
        &'a self,
        name: &'a str,
        mount_point: &'a str,
        options: &'a rclone_domain::MountOptionsDraft,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        {
            let mut calls = self.calls.lock().expect("call log must not be poisoned");
            calls.mount_with_options += 1;
            calls.mounted_with_options.push((
                name.to_owned(),
                mount_point.to_owned(),
                options.clone(),
            ));
        }
        Box::pin(async { Ok(()) })
    }

    fn add_remote<'a>(
        &'a self,
        _config: &'a rclone_domain::RemoteConfig,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(()) })
    }

    fn update_remote_parameters<'a>(
        &'a self,
        _name: &'a str,
        _parameters: &'a std::collections::BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(()) })
    }

    fn remove_remote<'a>(
        &'a self,
        _name: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Ok(()) })
    }

    fn mount_remote<'a>(
        &'a self,
        name: &'a str,
        mount_point: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        {
            let mut calls = self.calls.lock().expect("call log must not be poisoned");
            calls.mount_remote += 1;
            calls
                .mounted
                .push((name.to_owned(), mount_point.to_owned()));
        }
        let result = match self.mount_outcome {
            Outcome::Ok => Ok(()),
            Outcome::Unauthorized => Err(StatusError::Unauthorized),
            Outcome::Unavailable => Err(StatusError::Unavailable),
            Outcome::Timeout => Err(StatusError::Timeout),
            Outcome::InvalidConfig => Err(StatusError::InvalidConfig {
                detail: "token=secret http://127.0.0.1:5572 password=hunter2".to_owned(),
            }),
        };
        Box::pin(async move { result })
    }

    fn unmount_remote<'a>(
        &'a self,
        mount_point: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        {
            let mut calls = self.calls.lock().expect("call log must not be poisoned");
            calls.unmount_remote += 1;
            calls.unmounted.push(mount_point.to_owned());
        }
        let result = match self.unmount_outcome {
            Outcome::Ok => Ok(()),
            Outcome::Unauthorized => Err(StatusError::Unauthorized),
            Outcome::Unavailable => Err(StatusError::Unavailable),
            Outcome::Timeout => Err(StatusError::Timeout),
            Outcome::InvalidConfig => Err(StatusError::InvalidConfig {
                detail: "token=secret http://127.0.0.1:5572 password=hunter2".to_owned(),
            }),
        };
        Box::pin(async move { result })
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
                ManagedPath::new("/mnt/rclone"),
                CanonicalState::LocalAvailable,
                None,
            )],
            1,
        )
        .with_mount_id(MOUNT_ID)
        .with_observed_at(1),
    )
}

fn make_state(
    config: RcConfig,
    mount_outcome: Outcome,
    unmount_outcome: Outcome,
    mount_root: Option<PathBuf>,
) -> (AppState, Arc<Mutex<BridgeCalls>>) {
    make_state_with_schema(
        config,
        mount_outcome,
        unmount_outcome,
        mount_root,
        rclone_domain::MountOptionsSchema::default(),
    )
}

fn make_state_with_schema(
    config: RcConfig,
    mount_outcome: Outcome,
    unmount_outcome: Outcome,
    mount_root: Option<PathBuf>,
    schema: rclone_domain::MountOptionsSchema,
) -> (AppState, Arc<Mutex<BridgeCalls>>) {
    let calls = Arc::new(Mutex::new(BridgeCalls::default()));
    let bridge = FakeRcBridge {
        config,
        mount_outcome,
        unmount_outcome,
        schema,
        calls: Arc::clone(&calls),
    };
    let rc_client: Arc<dyn ErasedRcClient> = Arc::new(bridge);
    let mut app_state = AppState::new(
        status_source(),
        vec![(PathBuf::from("/mnt/rclone"), MOUNT_ID.to_owned())],
    )
    .with_rc_client(rc_client);
    if let Some(root) = mount_root {
        app_state = app_state.with_mount_root(root);
    }
    (app_state, calls)
}

fn temp_mount_root() -> PathBuf {
    let id = UNIQUE.fetch_add(1, Ordering::Relaxed);
    let root =
        std::env::temp_dir().join(format!("rclone-desktop-mount-{id}-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("temp mount root must be creatable");
    root
}

fn remove_dir(path: &Path) {
    let _ = std::fs::remove_dir_all(path);
}

fn assert_never_leaks(error: &str) {
    for fragment in ["token", "password", "secret", "http", "127.0.0.1"] {
        assert!(
            !error.to_lowercase().contains(fragment),
            "mount details must never cross IPC: {error}"
        );
    }
    assert!(!error.contains("hunter2"));
}

#[tokio::test]
async fn mount_trims_name_derives_mount_point_and_calls_bridge_once() {
    let root = temp_mount_root();
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        Outcome::Ok,
        Outcome::Ok,
        Some(root.clone()),
    );

    mount_remote_impl(&state, "  s3  ".to_owned())
        .await
        .expect("mount of a trimmed name must succeed");

    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 1);
    assert_eq!(calls.mount_remote, 1);
    assert_eq!(calls.mounted.len(), 1);
    assert_eq!(calls.mounted[0].0, "s3");
    assert_eq!(calls.mounted[0].1, root.join("s3").to_string_lossy());
    assert!(root.join("s3").is_dir(), "mount point must be prepared");
    remove_dir(&root);
}

#[tokio::test]
async fn mount_rejects_blank_names_before_any_rc_call() {
    let root = temp_mount_root();
    for name in ["", "   ", "\t\n"] {
        let (state, calls) = make_state(
            rc_config("http://127.0.0.1:5572"),
            Outcome::Ok,
            Outcome::Ok,
            Some(root.clone()),
        );

        let error = mount_remote_impl(&state, name.to_owned())
            .await
            .expect_err("a blank name must be rejected");

        assert_eq!(error, "remote name is required");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.mount_remote, 0);
    }
    remove_dir(&root);
}

#[tokio::test]
async fn mount_rejects_path_escape_names_before_any_rc_call() {
    let root = temp_mount_root();
    for name in [".", "..", "../x", "a/b", "a\\b"] {
        let (state, calls) = make_state(
            rc_config("http://127.0.0.1:5572"),
            Outcome::Ok,
            Outcome::Ok,
            Some(root.clone()),
        );

        let error = mount_remote_impl(&state, name.to_owned())
            .await
            .expect_err("an invalid name must be rejected");

        assert_eq!(error, "remote name is invalid");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.mount_remote, 0);
    }
    remove_dir(&root);
}

#[tokio::test]
async fn mount_fails_without_mount_root_before_bridge_call() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        Outcome::Ok,
        Outcome::Ok,
        None,
    );

    let error = mount_remote_impl(&state, "s3".to_owned())
        .await
        .expect_err("missing mount root must be rejected");

    assert_eq!(error, "mount root is not configured");
    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 1);
    assert_eq!(calls.mount_remote, 0);
}

#[tokio::test]
async fn mount_bridge_failures_return_fixed_error_without_leaking() {
    let root = temp_mount_root();
    for outcome in [
        Outcome::Unauthorized,
        Outcome::Unavailable,
        Outcome::Timeout,
        Outcome::InvalidConfig,
    ] {
        let (state, _calls) = make_state(
            rc_config("http://127.0.0.1:5572"),
            outcome,
            Outcome::Ok,
            Some(root.clone()),
        );

        let error = mount_remote_impl(&state, "s3".to_owned())
            .await
            .expect_err("bridge failure must be surfaced as fixed error");

        assert_eq!(error, "unable to mount rclone remote");
        assert_never_leaks(&error);
    }
    remove_dir(&root);
}

#[tokio::test]
async fn unmount_trims_name_derives_mount_point_and_calls_bridge_once() {
    let root = temp_mount_root();
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        Outcome::Ok,
        Outcome::Ok,
        Some(root.clone()),
    );

    let mount_point = unmount_remote_impl(&state, "  s3  ".to_owned())
        .await
        .expect("unmount of a trimmed name must succeed");
    assert_eq!(
        mount_point,
        root.join("s3").to_string_lossy().to_string(),
        "the command must report the invalidated mount point"
    );

    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 1);
    assert_eq!(calls.unmount_remote, 1);
    assert_eq!(
        calls.unmounted,
        vec![root.join("s3").to_string_lossy().to_string()]
    );
    remove_dir(&root);
}

#[tokio::test]
async fn unmount_rejects_blank_names_before_any_rc_call() {
    let root = temp_mount_root();
    for name in ["", "   ", "\t\n"] {
        let (state, calls) = make_state(
            rc_config("http://127.0.0.1:5572"),
            Outcome::Ok,
            Outcome::Ok,
            Some(root.clone()),
        );

        let error = unmount_remote_impl(&state, name.to_owned())
            .await
            .expect_err("a blank name must be rejected");

        assert_eq!(error, "remote name is required");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.unmount_remote, 0);
    }
    remove_dir(&root);
}

#[tokio::test]
async fn unmount_rejects_path_escape_names_before_any_rc_call() {
    let root = temp_mount_root();
    for name in [".", "..", "../x", "a/b", "a\\b"] {
        let (state, calls) = make_state(
            rc_config("http://127.0.0.1:5572"),
            Outcome::Ok,
            Outcome::Ok,
            Some(root.clone()),
        );

        let error = unmount_remote_impl(&state, name.to_owned())
            .await
            .expect_err("an invalid name must be rejected");

        assert_eq!(error, "remote name is invalid");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.validate, 0);
        assert_eq!(calls.unmount_remote, 0);
    }
    remove_dir(&root);
}

#[tokio::test]
async fn unmount_fails_without_mount_root_before_bridge_call() {
    let (state, calls) = make_state(
        rc_config("http://127.0.0.1:5572"),
        Outcome::Ok,
        Outcome::Ok,
        None,
    );

    let error = unmount_remote_impl(&state, "s3".to_owned())
        .await
        .expect_err("missing mount root must be rejected");

    assert_eq!(error, "mount root is not configured");
    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 1);
    assert_eq!(calls.unmount_remote, 0);
}

#[tokio::test]
async fn unmount_bridge_failures_return_fixed_error_without_leaking() {
    let root = temp_mount_root();
    for outcome in [
        Outcome::Unauthorized,
        Outcome::Unavailable,
        Outcome::Timeout,
        Outcome::InvalidConfig,
    ] {
        let (state, _calls) = make_state(
            rc_config("http://127.0.0.1:5572"),
            Outcome::Ok,
            outcome,
            Some(root.clone()),
        );

        let error = unmount_remote_impl(&state, "s3".to_owned())
            .await
            .expect_err("bridge failure must be surfaced as fixed error");

        assert_eq!(error, "unable to unmount rclone remote");
        assert_never_leaks(&error);
    }
    remove_dir(&root);
}

#[tokio::test]
async fn invalid_rc_endpoint_is_rejected_before_bridge_call() {
    let root = temp_mount_root();
    let (state, calls) = make_state(rc_config(""), Outcome::Ok, Outcome::Ok, Some(root.clone()));

    let mount_error = mount_remote_impl(&state, "s3".to_owned())
        .await
        .expect_err("invalid endpoint must be rejected");
    let unmount_error = unmount_remote_impl(&state, "s3".to_owned())
        .await
        .expect_err("invalid endpoint must be rejected");

    assert_eq!(mount_error, "RC endpoint configuration is invalid");
    assert_eq!(unmount_error, "RC endpoint configuration is invalid");
    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.validate, 2);
    assert_eq!(calls.mount_remote, 0);
    assert_eq!(calls.unmount_remote, 0);
    remove_dir(&root);
}

fn options_schema() -> rclone_domain::MountOptionsSchema {
    rclone_domain::MountOptionsSchema::new(
        Vec::new(),
        vec![
            rclone_domain::MountOption::new(
                "read-only",
                "ReadOnly",
                rclone_domain::MountOptionType::Bool,
                "false",
                "Make the mount read only",
                false,
                false,
            ),
            rclone_domain::MountOption::new(
                "fuse-flag",
                "FuseFlag",
                rclone_domain::MountOptionType::String,
                "",
                "Raw FUSE flags",
                false,
                false,
            ),
        ],
    )
}

fn selection(block: &str, field: &str, value: &str) -> MountSelectionDto {
    MountSelectionDto {
        block: block.to_owned(),
        field: field.to_owned(),
        value: value.to_owned(),
    }
}

#[tokio::test]
async fn mount_with_options_sends_only_the_validated_draft_to_the_bridge() {
    let root = temp_mount_root();
    let (state, calls) = make_state_with_schema(
        rc_config("http://127.0.0.1:5572"),
        Outcome::Ok,
        Outcome::Ok,
        Some(root.clone()),
        options_schema(),
    );

    mount_remote_with_options_impl(
        &state,
        "s3".to_owned(),
        vec![selection("mount", "ReadOnly", "true")],
    )
    .await
    .expect("a valid selection must mount");

    let calls = calls.lock().expect("call log must not be poisoned");
    assert_eq!(calls.mount_with_options, 1);
    let (name, mount_point, draft) = &calls.mounted_with_options[0];
    assert_eq!(name, "s3");
    assert_eq!(mount_point, &root.join("s3").to_string_lossy().to_string());
    assert_eq!(draft.mount().get("ReadOnly"), Some(&"true".to_owned()));
    assert!(draft.vfs().is_empty());
    remove_dir(&root);
}

#[tokio::test]
async fn mount_with_options_rejects_hostile_selections_before_the_bridge() {
    let root = temp_mount_root();
    for selections in [
        vec![selection("mount", "FuseFlag", "-o x")],
        vec![selection("mount", "Nope", "x")],
        vec![selection("elsewhere", "ReadOnly", "true")],
        vec![selection("mount", "ReadOnly", "yes")],
    ] {
        let (state, calls) = make_state_with_schema(
            rc_config("http://127.0.0.1:5572"),
            Outcome::Ok,
            Outcome::Ok,
            Some(root.clone()),
            options_schema(),
        );

        let error = mount_remote_with_options_impl(&state, "s3".to_owned(), selections)
            .await
            .expect_err("a hostile selection must be rejected");

        assert_eq!(error, "invalid mount option");
        let calls = calls.lock().expect("call log must not be poisoned");
        assert_eq!(calls.mount_with_options, 0);
    }
    remove_dir(&root);
}
