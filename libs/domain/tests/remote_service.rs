//! Behavioural tests for remote-management delegation.
//!
//! Landing 1 deliberately stubs every `RemoteService` operation with
//! `Err(StatusError::Unavailable)` before it delegates, so the delegation
//! cases below are RED until real RC calls land. Validation already works and
//! must stay green.

use std::collections::BTreeMap;
use std::future::{ready, Future};
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

use rclone_domain::{
    BindMode, CopyOutcome, DiskUsage, ManagedPath, MountEntry, MountOptionsDraft,
    MountOptionsSchema, PathStatus, RcClient, RcConfig, RemoteConfig, RemoteQuota, RemoteService,
    StatusError, TransferSnapshot, VfsCacheStats,
};

/// Drives an immediately-ready future without a runtime dependency.
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn remote(name: &str, provider: &str) -> RemoteConfig {
    let mut parameters = BTreeMap::new();
    parameters.insert("token".to_owned(), "super-secret-value".to_owned());
    RemoteConfig::new(name, provider, parameters)
}

/// In-memory client returning canned values and errors, recording every call.
struct FakeRcClient {
    config: RcConfig,
    remotes: Vec<String>,
    added: Mutex<Vec<RemoteConfig>>,
    updated: Mutex<Vec<RemoteConfig>>,
    removed: Mutex<Vec<String>>,
    fail: bool,
}

impl FakeRcClient {
    fn new(remotes: &[&str]) -> Self {
        Self {
            config: RcConfig::new("127.0.0.1:5572", BindMode::AuthenticatedLoopback, true),
            remotes: remotes.iter().map(|name| (*name).to_owned()).collect(),
            added: Mutex::new(Vec::new()),
            updated: Mutex::new(Vec::new()),
            removed: Mutex::new(Vec::new()),
            fail: false,
        }
    }

    fn failing() -> Self {
        Self {
            fail: true,
            ..Self::new(&[])
        }
    }
}

impl RcClient for FakeRcClient {
    fn config(&self) -> &RcConfig {
        &self.config
    }

    fn query_status(
        &self,
        _paths: &[ManagedPath],
    ) -> impl Future<Output = Result<Vec<PathStatus>, StatusError>> + Send {
        ready(Err(StatusError::Unavailable))
    }

    async fn list_remotes(&self) -> Result<Vec<String>, StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Ok(self.remotes.clone())
    }

    async fn list_mounts(&self) -> Result<Vec<MountEntry>, StatusError> {
        ready(()).await;
        Ok(Vec::new())
    }

    async fn add_remote(&self, config: &RemoteConfig) -> Result<(), StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        self.added.lock().unwrap().push(config.clone());
        Ok(())
    }

    async fn update_remote(&self, config: &RemoteConfig) -> Result<(), StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        self.updated.lock().unwrap().push(config.clone());
        Ok(())
    }

    async fn update_remote_parameters(
        &self,
        _name: &str,
        _parameters: &BTreeMap<String, String>,
    ) -> Result<(), StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Ok(())
    }

    async fn remove_remote(&self, name: &str) -> Result<(), StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        self.removed.lock().unwrap().push(name.to_owned());
        Ok(())
    }

    async fn mount_remote(&self, _name: &str, _mount_point: &str) -> Result<(), StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Ok(())
    }

    async fn unmount_remote(&self, _mount_point: &str) -> Result<(), StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Ok(())
    }

    async fn copy_file(
        &self,
        _src_fs: &str,
        _src_remote: &str,
        _dst_fs: &str,
        _dst_remote: &str,
    ) -> Result<CopyOutcome, StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Err(StatusError::Unavailable)
    }

    async fn transfer_snapshot(&self) -> Result<TransferSnapshot, StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Err(StatusError::Unavailable)
    }

    async fn stop_job(&self, _job_id: &str) -> Result<(), StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Err(StatusError::Unavailable)
    }

    async fn remote_quota(&self, _fs: &str) -> Result<Option<RemoteQuota>, StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Err(StatusError::Unavailable)
    }

    async fn vfs_list(&self) -> Result<Vec<MountEntry>, StatusError> {
        ready(()).await;
        if self.fail {
            return Err(StatusError::Unauthorized);
        }
        Ok(Vec::new())
    }

    async fn vfs_stats(&self, _fs: &str) -> Result<VfsCacheStats, StatusError> {
        ready(()).await;
        Err(StatusError::Unavailable)
    }

    async fn disk_usage(&self, _path: &str) -> Result<DiskUsage, StatusError> {
        ready(()).await;
        Err(StatusError::Unavailable)
    }

    async fn mount_options_schema(&self) -> Result<MountOptionsSchema, StatusError> {
        ready(()).await;
        Err(StatusError::Unavailable)
    }

    async fn mount_remote_with_options(
        &self,
        _name: &str,
        _mount_point: &str,
        _options: &MountOptionsDraft,
    ) -> Result<(), StatusError> {
        ready(()).await;
        Err(StatusError::Unavailable)
    }
}

#[test]
fn list_returns_configured_remote_names() {
    let client = FakeRcClient::new(&["drive", "s3"]);
    let service = RemoteService::new(&client);

    assert_eq!(
        block_on(service.list()),
        Ok(vec!["drive".to_owned(), "s3".to_owned()])
    );
}

#[test]
fn add_delegates_the_supplied_config() {
    let client = FakeRcClient::new(&[]);
    let service = RemoteService::new(&client);
    let expected = remote("drive", "drive");

    assert_eq!(block_on(service.add(&expected)), Ok(()));
    let added = client.added.lock().unwrap();
    assert_eq!(added.len(), 1);
    assert_eq!(added[0], expected);
}

#[test]
fn update_delegates_the_supplied_config() {
    let client = FakeRcClient::new(&[]);
    let service = RemoteService::new(&client);
    let expected = remote("s3", "s3");

    assert_eq!(block_on(service.update(&expected)), Ok(()));
    let updated = client.updated.lock().unwrap();
    assert_eq!(updated.len(), 1);
    assert_eq!(updated[0], expected);
}

#[test]
fn remove_delegates_the_supplied_name() {
    let client = FakeRcClient::new(&[]);
    let service = RemoteService::new(&client);

    assert_eq!(block_on(service.remove("drive")), Ok(()));
    let removed = client.removed.lock().unwrap();
    assert_eq!(removed.len(), 1);
    assert_eq!(removed[0], "drive");
}

#[test]
fn client_errors_are_propagated_by_add() {
    let client = FakeRcClient::failing();
    let service = RemoteService::new(&client);

    assert!(matches!(
        block_on(service.add(&remote("drive", "drive"))),
        Err(StatusError::Unauthorized)
    ));
}

#[test]
fn empty_name_is_rejected_by_add() {
    let client = FakeRcClient::new(&[]);
    let service = RemoteService::new(&client);

    assert!(matches!(
        block_on(service.add(&remote("", "drive"))),
        Err(StatusError::InvalidConfig { .. })
    ));
}

#[test]
fn empty_provider_is_rejected_by_update() {
    let client = FakeRcClient::new(&[]);
    let service = RemoteService::new(&client);

    assert!(matches!(
        block_on(service.update(&remote("drive", ""))),
        Err(StatusError::InvalidConfig { .. })
    ));
}

#[test]
fn debug_never_prints_parameter_values() {
    let rendered = format!("{:?}", remote("drive", "drive"));

    assert!(rendered.contains("drive"), "{rendered}");
    assert!(!rendered.contains("super-secret-value"), "{rendered}");
}
