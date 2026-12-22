use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use rclone_domain::service::{BatchCoalescer, RetryPolicy, StatusService};
use rclone_domain::{
    BandwidthState, CheckReport, DiskUsage, HashLine, ManagedPath, MountEntry, MountOptionsDraft,
    MountOptionsSchema, MountProfile, OAuthError, OAuthWizard, PathClassifier, PathMeasure,
    PathStatus, ProviderSchema, RcClient, RemoteConfig, RemoteEntry, RemoteFeatures, RemoteQuota,
    StatusError, StatusSource, StoreError, TransferHistory, TransferSnapshot, VfsCacheStats,
    VfsQueueSnapshot, WizardStatus,
};
use rclone_infra::{
    BrokerServer, MountProfileStore, OverlayProjectionPublisher, RcOverlayActionService,
};

/// Object-safe bridge over the RPITIT [`StatusSource`] port.
///
/// The boxed future is the minimum allocation needed to keep a concrete
/// adapter behind a single Tauri-managed state value.
pub trait ErasedStatusSource: Send + Sync {
    fn query_erased<'a>(
        &'a self,
        paths: &'a [ManagedPath],
    ) -> Pin<Box<dyn Future<Output = Result<Vec<PathStatus>, StatusError>> + Send + 'a>>;
}

impl<T: StatusSource> ErasedStatusSource for T {
    fn query_erased<'a>(
        &'a self,
        paths: &'a [ManagedPath],
    ) -> Pin<Box<dyn Future<Output = Result<Vec<PathStatus>, StatusError>> + Send + 'a>> {
        Box::pin(self.query(paths))
    }
}

/// Object-safe bridge over the RPITIT [`RcClient`] port.
///
/// Erases the operations the desktop needs: pure validation of the endpoint,
/// remote enumeration, mount enumeration, adding one remote, updating one
/// remote's parameters and removing one remote. The mutating surface is
/// limited to remote add, parameter update and remove; the endpoint and its
/// credentials remain owned by the concrete adapter behind this trait.
pub trait ErasedRcClient: Send + Sync {
    /// Validates the endpoint against its exposure policy without IO.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::InvalidConfig`] for an unusable endpoint.
    fn validate(&self) -> Result<(), StatusError>;

    /// Lists the names of all configured remotes.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn list_remotes<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, StatusError>> + Send + 'a>>;

    /// Lists the mounts currently configured on the endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn list_mounts<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<MountEntry>, StatusError>> + Send + 'a>>;

    /// Lists the VFS instances the endpoint reports.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn vfs_list<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<MountEntry>, StatusError>> + Send + 'a>>;

    /// Reads the VFS cache counters for one fs.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn vfs_stats<'a>(
        &'a self,
        fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<VfsCacheStats, StatusError>> + Send + 'a>>;

    /// Reads disk usage for one path.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn disk_usage<'a>(
        &'a self,
        path: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<DiskUsage, StatusError>> + Send + 'a>>;

    /// Reads the mount option schema announced by the endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn mount_options_schema<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<MountOptionsSchema, StatusError>> + Send + 'a>>;

    /// Mounts the named remote with the validated options.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot create the mount.
    fn mount_remote_with_options<'a>(
        &'a self,
        name: &'a str,
        mount_point: &'a str,
        options: &'a MountOptionsDraft,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>>;

    /// Reads the VFS writeback queue (spec 015).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn vfs_queue<'a>(
        &'a self,
        _fs: Option<&'a str>,
    ) -> Pin<Box<dyn Future<Output = Result<VfsQueueSnapshot, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Brings the expiry of one queued upload forward (spec 015).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn vfs_queue_set_expiry<'a>(
        &'a self,
        _id: i64,
        _expiry_secs: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Reads one provider's options (spec 018).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn config_providers<'a>(
        &'a self,
        _provider: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderSchema, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Lists the RC methods the daemon serves (spec 019).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn rc_list_methods<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Reads the features of one fs (spec 019).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn fs_info<'a>(
        &'a self,
        _fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<RemoteFeatures, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Lists one remote directory (spec 020).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn operations_list<'a>(
        &'a self,
        _fs: &'a str,
        _remote: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<RemoteEntry>, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Creates one remote directory (spec 020).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn operations_mkdir<'a>(
        &'a self,
        _fs: &'a str,
        _remote: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Moves one remote item (spec 020).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn operations_movefile<'a>(
        &'a self,
        _src_fs: &'a str,
        _src: &'a str,
        _dst_fs: &'a str,
        _dst: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Deletes one remote item (spec 020).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn operations_delete<'a>(
        &'a self,
        _fs: &'a str,
        _remote: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Starts an asynchronous copy (spec 020).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn sync_copy_async<'a>(
        &'a self,
        _src_fs: &'a str,
        _dst_fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Verifies two trees (spec 021).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn operations_check<'a>(
        &'a self,
        _src_fs: &'a str,
        _dst_fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<CheckReport, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Hashes one path (spec 021).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn operations_hashsum<'a>(
        &'a self,
        _fs: &'a str,
        _hash_type: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<HashLine>, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Measures one path (spec 021).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn operations_size<'a>(
        &'a self,
        _fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<PathMeasure, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Revokes one public link (spec 021).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn public_link_unlink<'a>(
        &'a self,
        _fs: &'a str,
        _remote: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Reads the daemon bandwidth limit (spec 022).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn bandwidth_state<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<BandwidthState, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Applies a bandwidth limit (spec 022).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn set_bandwidth<'a>(
        &'a self,
        _rate: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<BandwidthState, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Reads the completed transfers (spec 016).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn transferred<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<TransferHistory, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Resets the daemon's transfer counters (spec 016).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn reset_stats<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Unmounts every mount of the daemon (spec 016).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the request.
    fn unmount_all<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }

    /// Adds one remote built from the supplied configuration.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot create the remote.
    fn add_remote<'a>(
        &'a self,
        config: &'a RemoteConfig,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>>;

    /// Updates the parameters of the named remote.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot apply the update.
    fn update_remote_parameters<'a>(
        &'a self,
        name: &'a str,
        parameters: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>>;

    /// Removes the named remote from the endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot complete the removal.
    fn remove_remote<'a>(
        &'a self,
        name: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>>;

    /// Mounts the named remote at the supplied mount point.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot create the mount.
    fn mount_remote<'a>(
        &'a self,
        name: &'a str,
        mount_point: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>>;

    /// Unmounts the mount at the supplied mount point.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot remove the mount.
    fn unmount_remote<'a>(
        &'a self,
        mount_point: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>>;

    /// Snapshots endpoint jobs and in-flight transfers (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn transfer_snapshot<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<TransferSnapshot, StatusError>> + Send + 'a>>;

    /// Stops one job by identifier (spec 006). Stopping is final.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot stop the job.
    fn stop_job<'a>(
        &'a self,
        job_id: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>>;

    /// Returns the quota snapshot for `fs`, or `Ok(None)` when the backend
    /// has no quota feature (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint cannot answer the query.
    fn remote_quota<'a>(
        &'a self,
        fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Option<RemoteQuota>, StatusError>> + Send + 'a>>;
}

impl<T: RcClient> ErasedRcClient for T {
    fn validate(&self) -> Result<(), StatusError> {
        <T as RcClient>::validate(self)
    }

    fn list_remotes<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::list_remotes(self))
    }

    fn list_mounts<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<MountEntry>, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::list_mounts(self))
    }

    fn vfs_list<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<MountEntry>, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::vfs_list(self))
    }

    fn vfs_stats<'a>(
        &'a self,
        fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<VfsCacheStats, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::vfs_stats(self, fs))
    }

    fn disk_usage<'a>(
        &'a self,
        path: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<DiskUsage, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::disk_usage(self, path))
    }

    fn mount_options_schema<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<MountOptionsSchema, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::mount_options_schema(self))
    }

    fn mount_remote_with_options<'a>(
        &'a self,
        name: &'a str,
        mount_point: &'a str,
        options: &'a MountOptionsDraft,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::mount_remote_with_options(
            self,
            name,
            mount_point,
            options,
        ))
    }

    fn vfs_queue<'a>(
        &'a self,
        fs: Option<&'a str>,
    ) -> Pin<Box<dyn Future<Output = Result<VfsQueueSnapshot, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::vfs_queue(self, fs))
    }

    fn vfs_queue_set_expiry<'a>(
        &'a self,
        id: i64,
        expiry_secs: u64,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::vfs_queue_set_expiry(self, id, expiry_secs))
    }

    fn transferred<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<TransferHistory, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::transferred(self))
    }

    fn config_providers<'a>(
        &'a self,
        provider: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<ProviderSchema, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::config_providers(self, provider))
    }

    fn operations_check<'a>(
        &'a self,
        src_fs: &'a str,
        dst_fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<CheckReport, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::operations_check(self, src_fs, dst_fs))
    }

    fn operations_hashsum<'a>(
        &'a self,
        fs: &'a str,
        hash_type: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<HashLine>, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::operations_hashsum(self, fs, hash_type))
    }

    fn operations_size<'a>(
        &'a self,
        fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<PathMeasure, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::operations_size(self, fs))
    }

    fn public_link_unlink<'a>(
        &'a self,
        fs: &'a str,
        remote: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::public_link_unlink(self, fs, remote))
    }

    fn rc_list_methods<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<String>, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::rc_list_methods(self))
    }

    fn fs_info<'a>(
        &'a self,
        fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<RemoteFeatures, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::fs_info(self, fs))
    }

    fn bandwidth_state<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<BandwidthState, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::bandwidth_state(self))
    }

    fn set_bandwidth<'a>(
        &'a self,
        rate: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<BandwidthState, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::set_bandwidth(self, rate))
    }

    fn operations_list<'a>(
        &'a self,
        fs: &'a str,
        remote: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Vec<RemoteEntry>, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::operations_list(self, fs, remote))
    }

    fn operations_mkdir<'a>(
        &'a self,
        fs: &'a str,
        remote: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::operations_mkdir(self, fs, remote))
    }

    fn operations_movefile<'a>(
        &'a self,
        src_fs: &'a str,
        src: &'a str,
        dst_fs: &'a str,
        dst: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::operations_movefile(
            self, src_fs, src, dst_fs, dst,
        ))
    }

    fn operations_delete<'a>(
        &'a self,
        fs: &'a str,
        remote: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::operations_delete(self, fs, remote))
    }

    fn sync_copy_async<'a>(
        &'a self,
        src_fs: &'a str,
        dst_fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::sync_copy_async(self, src_fs, dst_fs))
    }

    fn reset_stats<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::reset_stats(self))
    }

    fn unmount_all<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::unmount_all(self))
    }

    fn add_remote<'a>(
        &'a self,
        config: &'a RemoteConfig,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::add_remote(self, config))
    }

    fn update_remote_parameters<'a>(
        &'a self,
        name: &'a str,
        parameters: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::update_remote_parameters(
            self, name, parameters,
        ))
    }

    fn remove_remote<'a>(
        &'a self,
        name: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::remove_remote(self, name))
    }

    fn mount_remote<'a>(
        &'a self,
        name: &'a str,
        mount_point: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::mount_remote(self, name, mount_point))
    }

    fn unmount_remote<'a>(
        &'a self,
        mount_point: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::unmount_remote(self, mount_point))
    }

    fn transfer_snapshot<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<TransferSnapshot, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::transfer_snapshot(self))
    }

    fn stop_job<'a>(
        &'a self,
        job_id: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<(), StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::stop_job(self, job_id))
    }

    fn remote_quota<'a>(
        &'a self,
        fs: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<Option<RemoteQuota>, StatusError>> + Send + 'a>> {
        Box::pin(<T as RcClient>::remote_quota(self, fs))
    }
}

/// Status source for pre-flight mode (spec 009): a desktop whose
/// credential precondition failed gets a window with diagnostics only —
/// no RC client exists in that mode, so every status query fails closed
/// with `Unavailable` and no network or credential is ever touched.
pub struct UnavailableStatusSource;

impl ErasedStatusSource for UnavailableStatusSource {
    fn query_erased<'a>(
        &'a self,
        _paths: &'a [ManagedPath],
    ) -> Pin<Box<dyn Future<Output = Result<Vec<PathStatus>, StatusError>> + Send + 'a>> {
        Box::pin(async { Err(StatusError::Unavailable) })
    }
}

struct SharedStatusSource(Arc<dyn ErasedStatusSource>);

impl StatusSource for SharedStatusSource {
    async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
        self.0.query_erased(paths).await
    }
}

/// Shared state for the status and remote-management commands.
/// Object-safe bridge over the RPITIT [`OAuthWizard`] port (spec 010
/// tranche 2), mirroring [`ErasedRcClient`].
pub trait ErasedOAuthWizard: Send + Sync {
    fn wizard_start_erased<'a>(
        &'a self,
        name: &'a str,
        remote_type: &'a str,
        parameters: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<String, OAuthError>> + Send + 'a>>;

    fn wizard_status_erased<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<WizardStatus, OAuthError>> + Send + 'a>>;

    fn wizard_cancel_erased<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<(), OAuthError>> + Send + 'a>>;
}

impl<T: OAuthWizard> ErasedOAuthWizard for T {
    fn wizard_start_erased<'a>(
        &'a self,
        name: &'a str,
        remote_type: &'a str,
        parameters: &'a BTreeMap<String, String>,
    ) -> Pin<Box<dyn Future<Output = Result<String, OAuthError>> + Send + 'a>> {
        Box::pin(self.wizard_start(name, remote_type, parameters))
    }

    fn wizard_status_erased<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<WizardStatus, OAuthError>> + Send + 'a>> {
        Box::pin(self.wizard_status())
    }

    fn wizard_cancel_erased<'a>(
        &'a self,
    ) -> Pin<Box<dyn Future<Output = Result<(), OAuthError>> + Send + 'a>> {
        Box::pin(self.wizard_cancel())
    }
}

pub struct AppState {
    source: SharedStatusSource,
    rc: Option<Arc<dyn ErasedRcClient>>,
    oauth_wizard: Option<Arc<dyn ErasedOAuthWizard>>,
    classifier: rclone_domain::PathClassifier,
    coalescer: BatchCoalescer,
    policy: RetryPolicy,
    generation: Arc<AtomicU64>,
    mount_root: Option<PathBuf>,
    overlay_projection: Option<Arc<OverlayProjectionPublisher>>,
    action_broker: Option<BrokerServer>,
    action_service: Option<Arc<RcOverlayActionService>>,
    profile: Option<MountProfileStore>,
    reconciled: Arc<AtomicBool>,
}

impl AppState {
    #[must_use]
    pub fn new(source: Arc<dyn ErasedStatusSource>, mounts: Vec<(PathBuf, String)>) -> Self {
        Self {
            source: SharedStatusSource(source),
            rc: None,
            oauth_wizard: None,
            classifier: rclone_domain::PathClassifier::new(mounts),
            coalescer: BatchCoalescer::default(),
            policy: RetryPolicy::default(),
            generation: Arc::new(AtomicU64::new(0)),
            mount_root: None,
            overlay_projection: None,
            action_broker: None,
            action_service: None,
            profile: None,
            reconciled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Attaches the app-local mount intent profile (spec 017).
    #[must_use]
    pub fn with_mount_profile_store(mut self, store: MountProfileStore) -> Self {
        self.profile = Some(store);
        self
    }

    /// Reads the mount intent profile (spec 017).
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when no profile is attached or the file is invalid.
    pub(crate) fn mount_profile(&self) -> Result<MountProfile, StoreError> {
        self.profile
            .as_ref()
            .ok_or_else(|| StoreError::InvalidPath("mount profile not configured".to_owned()))?
            .load()
    }

    /// Records one mount intent, keeping the newest update (spec 017).
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when no profile is attached or the file cannot be
    /// read or written.
    pub(crate) fn set_mount_intent(
        &self,
        remote: &str,
        desired: bool,
        updated_at: u64,
    ) -> Result<(), StoreError> {
        let store = self
            .profile
            .as_ref()
            .ok_or_else(|| StoreError::InvalidPath("mount profile not configured".to_owned()))?;
        let mut profile = store.load()?;
        profile.set(remote, desired, updated_at);
        store.save(&profile)
    }

    /// Claims the single startup reconciliation of this session (spec 017).
    ///
    /// Returns false when it already ran: a later call must not remount what
    /// the user unmounted during the session (FR-004).
    pub(crate) fn claim_reconciliation(&self) -> bool {
        !self.reconciled.swap(true, Ordering::SeqCst)
    }

    /// Overrides the shared generation allocator (spec 005: the broker's
    /// post-refresh republish must mint from the same allocator as panel
    /// queries — never a second one).
    #[must_use]
    pub fn with_generation(mut self, generation: Arc<AtomicU64>) -> Self {
        self.generation = generation;
        self
    }

    /// Attaches the running file-manager action broker (spec 005). It stops
    /// when this state is dropped at process exit; `None` keeps the app
    /// emblem-only exactly as before.
    #[must_use]
    pub fn with_action_broker(mut self, broker: Option<BrokerServer>) -> Self {
        self.action_broker = broker;
        self
    }

    /// Retains the app-side action service (spec 006) so commands can
    /// confirm parked download-copy requests and cancel them. The service
    /// is also owned by the running broker server.
    #[must_use]
    pub fn with_action_service(mut self, service: Option<Arc<RcOverlayActionService>>) -> Self {
        self.action_service = service;
        self
    }

    /// The retained action service, when the broker was built.
    #[must_use]
    pub(crate) fn action_service(&self) -> Option<&Arc<RcOverlayActionService>> {
        self.action_service.as_ref()
    }

    /// Attaches the erased RC bridge used by remote-management commands.
    #[must_use]
    pub fn with_rc_client(mut self, rc: Arc<dyn ErasedRcClient>) -> Self {
        self.rc = Some(rc);
        self
    }

    /// Attaches the erased OAuth wizard (spec 010 tranche 2) used by
    /// the wizard commands; the concrete adapter stays behind it.
    #[must_use]
    pub fn with_oauth_wizard(mut self, wizard: Arc<dyn ErasedOAuthWizard>) -> Self {
        self.oauth_wizard = Some(wizard);
        self
    }

    /// The retained OAuth wizard, when the ready path attached one.
    #[must_use]
    pub fn oauth_wizard(&self) -> Option<&Arc<dyn ErasedOAuthWizard>> {
        self.oauth_wizard.as_ref()
    }

    /// Sets the root directory used to derive mount points.
    #[must_use]
    pub fn with_mount_root(mut self, root: PathBuf) -> Self {
        self.mount_root = Some(root);
        self
    }

    /// Attaches the ephemeral overlay projection publisher (ADR 0005), when a
    /// runtime directory is available. Without one, queries simply publish
    /// nothing and the panel keeps reporting the FR-007 limitation.
    #[must_use]
    pub fn with_overlay_projection(
        mut self,
        publisher: Option<Arc<OverlayProjectionPublisher>>,
    ) -> Self {
        self.overlay_projection = publisher;
        self
    }

    /// The configured mount root, when one is set.
    #[must_use]
    pub(crate) fn mount_root(&self) -> Option<&std::path::Path> {
        self.mount_root.as_deref()
    }

    /// The mount point for one remote, when a root is configured.
    #[must_use]
    pub(crate) fn mount_point(&self, name: &str) -> Option<PathBuf> {
        self.mount_root.as_ref().map(|root| root.join(name))
    }

    /// Validates the RC endpoint before any remote query is performed.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's validation error for a rejected endpoint.
    pub(crate) fn validate_rc(&self) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .validate()
    }

    /// Enumerates remote names through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when remotes cannot be listed.
    pub(crate) async fn list_remotes(&self) -> Result<Vec<String>, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .list_remotes()
            .await
    }

    /// Lists configured mounts through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when mounts cannot be listed.
    pub(crate) async fn list_mounts(&self) -> Result<Vec<MountEntry>, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .list_mounts()
            .await
    }

    /// Enumerates VFS instances through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when VFS instances cannot be listed.
    pub(crate) async fn vfs_list(&self) -> Result<Vec<MountEntry>, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .vfs_list()
            .await
    }

    /// Reads the VFS cache counters of one fs through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the counters cannot be read.
    pub(crate) async fn vfs_stats(&self, fs: &str) -> Result<VfsCacheStats, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .vfs_stats(fs)
            .await
    }

    /// Reads disk usage of one path through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when disk usage cannot be read.
    pub(crate) async fn disk_usage(&self, path: &str) -> Result<DiskUsage, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .disk_usage(path)
            .await
    }

    /// Reads the VFS writeback queue through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the queue cannot be read.
    pub(crate) async fn vfs_queue(
        &self,
        fs: Option<&str>,
    ) -> Result<VfsQueueSnapshot, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .vfs_queue(fs)
            .await
    }

    /// Brings one queued upload's expiry forward through the attached bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the expiry cannot be set.
    pub(crate) async fn vfs_queue_set_expiry(
        &self,
        id: i64,
        expiry_secs: u64,
    ) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .vfs_queue_set_expiry(id, expiry_secs)
            .await
    }

    /// Reads the completed transfers through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the history cannot be read.
    pub(crate) async fn transferred(&self) -> Result<TransferHistory, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .transferred()
            .await
    }

    /// Resets the daemon counters through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the counters cannot be reset.
    pub(crate) async fn reset_stats(&self) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .reset_stats()
            .await
    }

    /// Unmounts every mount through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the unmount fails.
    pub(crate) async fn unmount_all(&self) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .unmount_all()
            .await
    }

    /// Reads one provider's options through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the schema cannot be read.
    pub(crate) async fn config_providers(
        &self,
        provider: &str,
    ) -> Result<ProviderSchema, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .config_providers(provider)
            .await
    }

    /// Verifies two trees through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the check cannot run.
    pub(crate) async fn operations_check(
        &self,
        src_fs: &str,
        dst_fs: &str,
    ) -> Result<CheckReport, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .operations_check(src_fs, dst_fs)
            .await
    }

    /// Hashes one path through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the hashes cannot be read.
    pub(crate) async fn operations_hashsum(
        &self,
        fs: &str,
        hash_type: &str,
    ) -> Result<Vec<HashLine>, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .operations_hashsum(fs, hash_type)
            .await
    }

    /// Measures one path through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the path cannot be measured.
    pub(crate) async fn operations_size(&self, fs: &str) -> Result<PathMeasure, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .operations_size(fs)
            .await
    }

    /// Revokes one public link through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the link cannot be revoked.
    pub(crate) async fn public_link_unlink(
        &self,
        fs: &str,
        remote: &str,
    ) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .public_link_unlink(fs, remote)
            .await
    }

    /// Lists the daemon's RC methods through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the list cannot be read.
    pub(crate) async fn rc_list_methods(&self) -> Result<Vec<String>, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .rc_list_methods()
            .await
    }

    /// Reads one fs's features through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the features cannot be read.
    pub(crate) async fn fs_info(&self, fs: &str) -> Result<RemoteFeatures, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .fs_info(fs)
            .await
    }

    /// Reads the daemon bandwidth limit through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the limit cannot be read.
    pub(crate) async fn bandwidth_state(&self) -> Result<BandwidthState, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .bandwidth_state()
            .await
    }

    /// Applies a bandwidth limit through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the limit cannot be applied.
    pub(crate) async fn set_bandwidth(&self, rate: &str) -> Result<BandwidthState, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .set_bandwidth(rate)
            .await
    }

    /// Lists one remote directory through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the directory cannot be read.
    pub(crate) async fn operations_list(
        &self,
        fs: &str,
        remote: &str,
    ) -> Result<Vec<RemoteEntry>, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .operations_list(fs, remote)
            .await
    }

    /// Creates one remote directory through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the directory cannot be created.
    pub(crate) async fn operations_mkdir(&self, fs: &str, remote: &str) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .operations_mkdir(fs, remote)
            .await
    }

    /// Moves one remote item through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the item cannot be moved.
    pub(crate) async fn operations_movefile(
        &self,
        src_fs: &str,
        src: &str,
        dst_fs: &str,
        dst: &str,
    ) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .operations_movefile(src_fs, src, dst_fs, dst)
            .await
    }

    /// Deletes one remote item through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the item cannot be deleted.
    pub(crate) async fn operations_delete(
        &self,
        fs: &str,
        remote: &str,
    ) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .operations_delete(fs, remote)
            .await
    }

    /// Starts an asynchronous copy through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the copy cannot be started.
    pub(crate) async fn sync_copy_async(
        &self,
        src_fs: &str,
        dst_fs: &str,
    ) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .sync_copy_async(src_fs, dst_fs)
            .await
    }

    /// Reads the mount option schema through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the schema cannot be read.
    pub(crate) async fn mount_options_schema(&self) -> Result<MountOptionsSchema, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .mount_options_schema()
            .await
    }

    /// Mounts one remote with validated options through the attached bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the mount cannot be created.
    pub(crate) async fn mount_remote_with_options(
        &self,
        name: &str,
        mount_point: &str,
        options: &MountOptionsDraft,
    ) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .mount_remote_with_options(name, mount_point, options)
            .await
    }

    /// Adds one remote through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the remote cannot be created.
    pub(crate) async fn create_remote(&self, config: &RemoteConfig) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .add_remote(config)
            .await
    }

    /// Updates one remote's parameters through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the remote cannot be updated.
    pub(crate) async fn update_remote(
        &self,
        name: &str,
        parameters: &BTreeMap<String, String>,
    ) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .update_remote_parameters(name, parameters)
            .await
    }

    /// Removes one configured remote through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the remote cannot be removed.
    pub(crate) async fn remove_remote(&self, name: &str) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .remove_remote(name)
            .await
    }

    /// Mounts one remote through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the mount cannot be created.
    pub(crate) async fn mount_remote(
        &self,
        name: &str,
        mount_point: &str,
    ) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .mount_remote(name, mount_point)
            .await
    }

    /// Unmounts one mount point through the attached RC bridge.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the mount cannot be removed.
    pub(crate) async fn unmount_remote(&self, mount_point: &str) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .unmount_remote(mount_point)
            .await
    }

    /// Snapshots jobs and transfers through the attached RC bridge (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the snapshot cannot be read.
    pub(crate) async fn transfers(&self) -> Result<TransferSnapshot, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .transfer_snapshot()
            .await
    }

    /// Stops one job through the attached RC bridge (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached or the
    /// job is unknown, or the bridge's error when it cannot be stopped.
    pub(crate) async fn stop_transfer(&self, job_id: &str) -> Result<(), StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .stop_job(job_id)
            .await
    }

    /// Reads the quota for `fs` through the attached RC bridge (spec 006).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when no bridge is attached, or the
    /// bridge's error when the quota cannot be read.
    pub(crate) async fn quota(&self, fs: &str) -> Result<Option<RemoteQuota>, StatusError> {
        self.rc
            .as_deref()
            .ok_or(StatusError::Unavailable)?
            .remote_quota(fs)
            .await
    }

    pub(crate) async fn query(&self, paths: &[ManagedPath], now: u64) -> Vec<PathStatus> {
        let service = StatusService::new_with_generation(
            &self.source,
            &self.classifier,
            self.coalescer,
            self.policy,
            Arc::clone(&self.generation),
        );
        let statuses = service.query(paths, now).await.into_statuses();
        // Best-effort projection for shell extensions (ADR 0005): derived
        // from this same cycle's statuses, never a new query. A publish
        // failure must not degrade the panel, so the result is observed
        // and intentionally not propagated into the IPC payload.
        if let Some(publisher) = &self.overlay_projection {
            let _published = publisher.publish_refreshed(&statuses, now);
        }
        statuses
    }
}

/// Polls a future on the current thread until it completes.
///
/// Used only by the broker thread and startup mount discovery, whose
/// futures are ready-immediately (the RC transport blocks on its socket);
/// no async runtime is introduced in the bridge. Used by the binary
/// target's broker wiring; dead in the lib target.
#[allow(dead_code)]
pub(crate) fn block_on_poll<F: Future>(future: F) -> F::Output {
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    let mut future: Pin<Box<F>> = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => return output,
            std::task::Poll::Pending => std::thread::sleep(Duration::from_millis(1)),
        }
    }
}

/// Like [`block_on_poll`] but gives up after `budget`. Teardown paths
/// (window close) must not delay the exit indefinitely on a stuck
/// daemon: abandoning the future drops the in-flight socket (spec 011
/// T015, best effort). Used by the binary target's window hook; dead in
/// the lib target.
#[allow(dead_code)]
pub(crate) fn block_on_poll_for<F: Future>(future: F, budget: Duration) -> Option<F::Output> {
    let deadline = std::time::Instant::now() + budget;
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    let mut future: Pin<Box<F>> = Box::pin(future);
    loop {
        match future.as_mut().poll(&mut context) {
            std::task::Poll::Ready(output) => return Some(output),
            std::task::Poll::Pending => {
                if std::time::Instant::now() >= deadline {
                    return None;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

/// Builds the broker's post-refresh hook (spec 005, T006): after a
/// successful `REFRESH`, re-query the refreshed path through the same
/// status service and republish the projection with the **shared**
/// generation allocator, so shells never paint a stale badge as current.
/// Best-effort like the panel path: publish failures are observed, never
/// propagated into the action result. Without a publisher it is a no-op.
/// Used by the binary target's broker wiring; dead in the lib target.
#[allow(dead_code)]
#[must_use]
pub(crate) fn refresh_republisher(
    source: Arc<dyn ErasedStatusSource>,
    classifier: PathClassifier,
    generation: Arc<AtomicU64>,
    publisher: Option<Arc<OverlayProjectionPublisher>>,
) -> Arc<dyn Fn(&std::path::Path) + Send + Sync> {
    Arc::new(move |path: &std::path::Path| {
        let Some(publisher) = &publisher else {
            return;
        };
        let shared = SharedStatusSource(Arc::clone(&source));
        let service = StatusService::new_with_generation(
            &shared,
            &classifier,
            BatchCoalescer::default(),
            RetryPolicy::default(),
            Arc::clone(&generation),
        );
        let now = crate::commands::status::now_ms();
        let statuses = block_on_poll(service.query(&[ManagedPath::new(path.to_path_buf())], now))
            .into_statuses();
        let _published = publisher.publish(&statuses, now);
    })
}

#[cfg(test)]
mod teardown_tests {
    use super::block_on_poll_for;
    use std::time::{Duration, Instant};

    #[test]
    fn bounded_poll_returns_none_after_the_budget() {
        let started = Instant::now();
        let output = block_on_poll_for(std::future::pending::<()>(), Duration::from_millis(20));
        assert_eq!(output, None);
        assert!(started.elapsed() >= Duration::from_millis(20));
    }

    #[test]
    fn bounded_poll_returns_ready_output() {
        assert_eq!(
            block_on_poll_for(std::future::ready(7u8), Duration::from_secs(1)),
            Some(7)
        );
    }
}
