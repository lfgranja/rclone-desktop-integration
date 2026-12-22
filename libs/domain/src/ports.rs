//! Ports implemented by adapters outside the domain.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::PathBuf;

use crate::error::{
    AuthError, DaemonError, OAuthError, OverlayActionError, OverlayError, ProvisionError,
    StatusError, StoreError,
};
use crate::model::{
    AuthSession, BandwidthState, CheckReport, CopyOutcome, CredentialRef, DiskUsage, HashLine,
    ManagedPath, MenuActionItem, MountEntry, MountOptionsDraft, MountOptionsSchema,
    OverlayCapabilities, OverlayDecision, PathMeasure, PathStatus, Preference, ProviderSchema,
    RcConfig, RemoteConfig, RemoteEntry, RemoteFeatures, RemoteQuota, TransferHistory,
    TransferSnapshot, VfsCacheStats, VfsQueueSnapshot, WizardStatus,
};

/// Source of canonical per-path status; implemented by infrastructure adapters.
pub trait StatusSource: Send + Sync {
    /// Queries the given paths, returning one canonical [`PathStatus`] per path.
    ///
    /// Each answer carries the mount id, observation tick and staleness flag
    /// known to the adapter. A stale answer may be kept for diagnostics but
    /// callers MUST NOT present it as current (see
    /// [`PathStatus::current_state_as_of`]).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the source cannot answer the query.
    fn query(
        &self,
        paths: &[ManagedPath],
    ) -> impl Future<Output = Result<Vec<PathStatus>, StatusError>> + Send;
}

/// Client of the rclone RC endpoint; implemented by infrastructure adapters.
///
/// The domain only holds the endpoint configuration and the port; it never
/// connects to the endpoint or handles credential material itself.
pub trait RcClient: Send + Sync {
    /// The RC endpoint configuration this client was built with.
    fn config(&self) -> &RcConfig;

    /// Validates the configured endpoint against its exposure policy.
    ///
    /// This is a pure check: no network or filesystem access is performed.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::InvalidConfig`] when the endpoint is empty or a
    /// non-loopback bind is configured without authentication.
    fn validate(&self) -> Result<(), StatusError> {
        self.config().validate()
    }

    /// Queries the RC endpoint for the status of the given managed paths.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn query_status(
        &self,
        paths: &[ManagedPath],
    ) -> impl Future<Output = Result<Vec<PathStatus>, StatusError>> + Send;

    /// Lists the names of all configured remotes.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn list_remotes(&self) -> impl Future<Output = Result<Vec<String>, StatusError>> + Send;

    /// Lists the mounts currently configured on the RC endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn list_mounts(&self) -> impl Future<Output = Result<Vec<MountEntry>, StatusError>> + Send;

    /// Creates a remote from the supplied configuration.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn add_remote(
        &self,
        config: &RemoteConfig,
    ) -> impl Future<Output = Result<(), StatusError>> + Send;

    /// Updates an existing remote from the supplied configuration.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn update_remote(
        &self,
        config: &RemoteConfig,
    ) -> impl Future<Output = Result<(), StatusError>> + Send;

    /// Updates the parameters of the named remote.
    ///
    /// Parameters are opaque and forwarded verbatim; only the listed keys are
    /// changed. An absent remote is reported as [`StatusError::Unavailable`].
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn update_remote_parameters(
        &self,
        name: &str,
        parameters: &BTreeMap<String, String>,
    ) -> impl Future<Output = Result<(), StatusError>> + Send;

    /// Removes the named remote.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn remove_remote(&self, name: &str) -> impl Future<Output = Result<(), StatusError>> + Send;

    /// Mounts the named remote at the supplied mount point.
    ///
    /// The mount point is created by the caller; the adapter only forwards the
    /// request to the RC endpoint, which keeps ownership of the mount.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn mount_remote(
        &self,
        name: &str,
        mount_point: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send;

    /// Unmounts the mount at the supplied mount point.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn unmount_remote(
        &self,
        mount_point: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send;

    /// Copies one file from `src_fs`/`src_remote` to `dst_fs`/`dst_remote`
    /// (spec 006). The destination filesystem is supplied by the caller
    /// (app-side for local copies); adapters forward it verbatim and never
    /// derive it from the source.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn copy_file(
        &self,
        src_fs: &str,
        src_remote: &str,
        dst_fs: &str,
        dst_remote: &str,
    ) -> impl Future<Output = Result<CopyOutcome, StatusError>> + Send;

    /// Snapshots the endpoint's running/finished jobs and in-flight
    /// transfers (spec 006). This is a read-only observation: it never
    /// implies a paused or resumable transfer.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn transfer_snapshot(
        &self,
    ) -> impl Future<Output = Result<TransferSnapshot, StatusError>> + Send;

    /// Stops the job with the given identifier (spec 006). Stopping is
    /// final: no resume is promised by this port.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when the job is unknown to the
    /// endpoint, and [`StatusError`] otherwise on transport failure.
    fn stop_job(&self, job_id: &str) -> impl Future<Output = Result<(), StatusError>> + Send;

    /// Returns the quota/usage snapshot for `fs`, or `Ok(None)` when the
    /// backend has no quota feature (spec 006). `None` is an explicit
    /// unavailable state, never a zero measurement.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn remote_quota(
        &self,
        fs: &str,
    ) -> impl Future<Output = Result<Option<RemoteQuota>, StatusError>> + Send;

    /// Lists the VFS instances the endpoint reports (spec 013), each as an
    /// fs/mount-point pair. An empty list means no mount is tracked.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn vfs_list(&self) -> impl Future<Output = Result<Vec<MountEntry>, StatusError>> + Send;

    /// Reads the VFS cache counters for `fs` (spec 013).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out, the fs is not addressable or the
    /// response is invalid.
    fn vfs_stats(
        &self,
        fs: &str,
    ) -> impl Future<Output = Result<VfsCacheStats, StatusError>> + Send;

    /// Reads disk usage for `path` via `core/du` (spec 013).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out, the path is not readable or the
    /// response is invalid.
    fn disk_usage(&self, path: &str)
        -> impl Future<Output = Result<DiskUsage, StatusError>> + Send;

    /// Reads the mount option schema the endpoint announces for the `vfs`
    /// and `mount` blocks (spec 014).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn mount_options_schema(
        &self,
    ) -> impl Future<Output = Result<MountOptionsSchema, StatusError>> + Send;

    /// Mounts the named remote with the chosen options (spec 014).
    ///
    /// Options travel as `vfsOpt`/`mountOpt` keyed by Go field name; an
    /// empty draft mounts exactly like `mount_remote`.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn mount_remote_with_options(
        &self,
        name: &str,
        mount_point: &str,
        options: &MountOptionsDraft,
    ) -> impl Future<Output = Result<(), StatusError>> + Send;

    /// Reads the VFS writeback queue (spec 015).
    ///
    /// `fs` filters one mount; `None` reads every active VFS.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn vfs_queue(
        &self,
        fs: Option<&str>,
    ) -> impl Future<Output = Result<VfsQueueSnapshot, StatusError>> + Send {
        let _ = fs;
        async { Err(StatusError::Unavailable) }
    }

    /// Brings the expiry of one queued upload forward (spec 015).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out, the id is unknown or the response
    /// is invalid.
    fn vfs_queue_set_expiry(
        &self,
        id: i64,
        expiry_secs: u64,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let _ = (id, expiry_secs);
        async { Err(StatusError::Unavailable) }
    }

    /// Lists one directory of a remote (spec 020).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn operations_list(
        &self,
        fs: &str,
        remote: &str,
    ) -> impl Future<Output = Result<Vec<RemoteEntry>, StatusError>> + Send {
        let _ = (fs, remote);
        async { Err(StatusError::Unavailable) }
    }

    /// Inspects one item of a remote (spec 020).
    ///
    /// # Errors
    ///
    /// See [`operations_list`](RcClient::operations_list).
    fn operations_stat(
        &self,
        fs: &str,
        remote: &str,
    ) -> impl Future<Output = Result<RemoteEntry, StatusError>> + Send {
        let _ = (fs, remote);
        async { Err(StatusError::Unavailable) }
    }

    /// Creates a directory on a remote (spec 020).
    ///
    /// # Errors
    ///
    /// See [`operations_list`](RcClient::operations_list).
    fn operations_mkdir(
        &self,
        fs: &str,
        remote: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let _ = (fs, remote);
        async { Err(StatusError::Unavailable) }
    }

    /// Moves one item between remotes (spec 020).
    ///
    /// # Errors
    ///
    /// See [`operations_list`](RcClient::operations_list).
    fn operations_movefile(
        &self,
        src_fs: &str,
        src: &str,
        dst_fs: &str,
        dst: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let _ = (src_fs, src, dst_fs, dst);
        async { Err(StatusError::Unavailable) }
    }

    /// Deletes one item of a remote (spec 020).
    ///
    /// # Errors
    ///
    /// See [`operations_list`](RcClient::operations_list).
    fn operations_delete(
        &self,
        fs: &str,
        remote: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let _ = (fs, remote);
        async { Err(StatusError::Unavailable) }
    }

    /// Starts an asynchronous copy (spec 020).
    ///
    /// The job is tracked by the existing transfers panel through
    /// `core/stats`; this call never waits for it.
    ///
    /// # Errors
    ///
    /// See [`operations_list`](RcClient::operations_list).
    fn sync_copy_async(
        &self,
        src_fs: &str,
        dst_fs: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let _ = (src_fs, dst_fs);
        async { Err(StatusError::Unavailable) }
    }

    /// Verifies a source against a destination (spec 021).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn operations_check(
        &self,
        src_fs: &str,
        dst_fs: &str,
    ) -> impl Future<Output = Result<CheckReport, StatusError>> + Send {
        let _ = (src_fs, dst_fs);
        async { Err(StatusError::Unavailable) }
    }

    /// Hashes one path with an announced hash type (spec 021).
    ///
    /// # Errors
    ///
    /// See [`operations_check`](RcClient::operations_check).
    fn operations_hashsum(
        &self,
        fs: &str,
        hash_type: &str,
    ) -> impl Future<Output = Result<Vec<HashLine>, StatusError>> + Send {
        let _ = (fs, hash_type);
        async { Err(StatusError::Unavailable) }
    }

    /// Measures one path (spec 021).
    ///
    /// # Errors
    ///
    /// See [`operations_check`](RcClient::operations_check).
    fn operations_size(
        &self,
        fs: &str,
    ) -> impl Future<Output = Result<PathMeasure, StatusError>> + Send {
        let _ = fs;
        async { Err(StatusError::Unavailable) }
    }

    /// Revokes the public link of one item (spec 021).
    ///
    /// # Errors
    ///
    /// See [`operations_check`](RcClient::operations_check).
    fn public_link_unlink(
        &self,
        fs: &str,
        remote: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let _ = (fs, remote);
        async { Err(StatusError::Unavailable) }
    }

    /// Reads the completed transfers the daemon reports (spec 016).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn transferred(&self) -> impl Future<Output = Result<TransferHistory, StatusError>> + Send {
        async { Err(StatusError::Unavailable) }
    }

    /// Resets the daemon's transfer counters (spec 016).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected or the request times out.
    fn reset_stats(&self) -> impl Future<Output = Result<(), StatusError>> + Send {
        async { Err(StatusError::Unavailable) }
    }

    /// Unmounts every mount of the daemon (spec 016).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected or the request times out.
    fn unmount_all(&self) -> impl Future<Output = Result<(), StatusError>> + Send {
        async { Err(StatusError::Unavailable) }
    }

    /// Reads the options one provider announces (spec 018).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn config_providers(
        &self,
        provider: &str,
    ) -> impl Future<Output = Result<ProviderSchema, StatusError>> + Send {
        let _ = provider;
        async { Err(StatusError::Unavailable) }
    }

    /// Reads the daemon bandwidth limit (spec 022).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn bandwidth_state(&self) -> impl Future<Output = Result<BandwidthState, StatusError>> + Send {
        async { Err(StatusError::Unavailable) }
    }

    /// Applies a bandwidth limit to the daemon (spec 022).
    ///
    /// # Errors
    ///
    /// See [`bandwidth_state`](RcClient::bandwidth_state).
    fn set_bandwidth(
        &self,
        rate: &str,
    ) -> impl Future<Output = Result<BandwidthState, StatusError>> + Send {
        let _ = rate;
        async { Err(StatusError::Unavailable) }
    }

    /// Lists the RC methods the daemon serves (spec 019).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn rc_list_methods(&self) -> impl Future<Output = Result<Vec<String>, StatusError>> + Send {
        async { Err(StatusError::Unavailable) }
    }

    /// Reads the features and hashes of one fs (spec 019).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the endpoint is unavailable, credentials
    /// are rejected, the request times out or the response is invalid.
    fn fs_info(
        &self,
        fs: &str,
    ) -> impl Future<Output = Result<RemoteFeatures, StatusError>> + Send {
        let _ = fs;
        async { Err(StatusError::Unavailable) }
    }
}

/// Broker for user-initiated file-manager actions over mounted remotes
/// (spec 005); implemented by infrastructure adapters next to the RC client.
///
/// Implementations must keep credentials app-side, gate every verb by
/// backend capability, and never expose paths or secrets in errors. Menu
/// items are answered from cached capability state only: building a menu
/// must not perform network IO.
pub trait OverlayActionBroker: Send + Sync {
    /// Lists the actions available for a selection, each with its current
    /// enabled state derived from cached backend capabilities.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError`] when the selection is empty or any
    /// path escapes the configured mount roots.
    fn menu_items(
        &self,
        paths: &[ManagedPath],
    ) -> impl Future<Output = Result<Vec<MenuActionItem>, OverlayActionError>> + Send;

    /// Re-reads the listing of the directory containing `path` from the
    /// remote. Idempotent: repeating it is safe.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError`] when the path escapes the mount roots
    /// or the backend cannot refresh the listing.
    fn refresh(
        &self,
        path: &ManagedPath,
    ) -> impl Future<Output = Result<(), OverlayActionError>> + Send;

    /// Obtains a public link for `path` from its backend. The returned URL
    /// is public by design; expiry is never promised by this port.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::Unsupported`] when the backend has no
    /// public-link feature, and [`OverlayActionError`] otherwise when the
    /// path escapes the roots or the backend call fails.
    fn public_link(
        &self,
        path: &ManagedPath,
    ) -> impl Future<Output = Result<String, OverlayActionError>> + Send;

    /// Copies `path` to `destination`, a local path chosen inside the app
    /// (spec 006). The destination never originates from the shell plugin:
    /// broker requests carry only the source selection, and this method is
    /// the app-side execution primitive the picker confirmation calls.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayActionError::InvalidRequest`] when the source
    /// escapes the mount roots, names a mount root, or the destination is
    /// relative or lies under a mount root;
    /// [`OverlayActionError::OverwriteConfirmationRequired`] when the
    /// destination exists and `allow_overwrite` is false; and
    /// [`OverlayActionError::Unavailable`] when the backend copy fails.
    fn download_copy(
        &self,
        path: &ManagedPath,
        destination: &ManagedPath,
        allow_overwrite: bool,
    ) -> impl Future<Output = Result<CopyOutcome, OverlayActionError>> + Send;
}

/// Platform adapter that renders overlay badges and progress for managed paths.
pub trait OverlayAdapter: Send + Sync {
    /// Capabilities this adapter can render; unsupported ones are never requested.
    fn capabilities(&self) -> OverlayCapabilities;

    /// Applies one batch of decisions to the platform shell.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError`] when a capability is missing or the update
    /// fails. Detail strings must never carry credentials.
    fn apply(
        &self,
        decisions: &[OverlayDecision],
    ) -> impl Future<Output = Result<(), OverlayError>> + Send;
}

/// Persistent store for user preferences; implemented outside the domain.
pub trait StateStore: Send + Sync {
    /// Loads the persisted preference document.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the document cannot be read or parsed.
    fn load_preferences(&self) -> Result<Preference, StoreError>;

    /// Persists the preference document.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError`] when the document cannot be written safely.
    fn save_preferences(&self, preferences: &Preference) -> Result<(), StoreError>;
}

/// Resolver and verifier for credential material; implemented outside the domain.
pub trait AuthProvider: Send + Sync {
    /// Resolves the raw credential bytes referenced by `reference`.
    ///
    /// The returned bytes are secret: callers must not log, display or persist
    /// them, and adapters must enforce safe file permissions before reading.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] when the reference is invalid, the material is
    /// unavailable or its permissions are unsafe.
    fn resolve(&self, reference: &CredentialRef) -> Result<Vec<u8>, AuthError>;

    /// Verifies a candidate against the credential named by `session`.
    ///
    /// Comparison must be constant-time and must never expose the stored
    /// secret through the return value or an error.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] when the reference is invalid, the material is
    /// unavailable, its permissions are unsafe or verification fails.
    fn verify(&self, session: &AuthSession, candidate: &[u8]) -> Result<bool, AuthError>;

    /// Ends the given session and discards any transient authentication state.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError`] when the session's credential reference is
    /// invalid or its state cannot be released.
    fn end(&self, session: &AuthSession) -> Result<(), AuthError>;
}

/// Provisions the rclone binary for the desktop (spec 010); implemented
/// by infrastructure adapters. The domain only holds the port: download,
/// verification and extraction details never leak into this layer.
pub trait BinaryProvisioner: Send + Sync {
    /// The binary already usable by the desktop, if any: a previously
    /// provisioned per-user binary wins over the system PATH.
    fn installed_binary(&self) -> Option<PathBuf>;

    /// Ensures a usable binary exists, provisioning the pinned build
    /// when none does. An existing usable binary is returned as-is and
    /// never replaced.
    ///
    /// # Errors
    ///
    /// Returns [`ProvisionError`] when the pinned download, its
    /// verification, extraction, or per-user installation fails.
    fn ensure_binary(&self) -> impl Future<Output = Result<PathBuf, ProvisionError>> + Send;
}

/// Supervises the authenticated loopback RC daemon (spec 010);
/// implemented by infrastructure adapters. Ownership semantics (who
/// starts, stops and adopts the daemon) live in the adapter behind
/// this port; the domain only knows start/stop/running outcomes.
pub trait DaemonSupervisor: Send + Sync {
    /// Starts the supervised daemon if it is not already running.
    ///
    /// # Errors
    ///
    /// Returns [`DaemonError`] when the supervisor backend is
    /// unavailable, the credential precondition fails, or starting
    /// fails.
    fn start(&self) -> impl Future<Output = Result<(), DaemonError>> + Send;

    /// Stops the supervised daemon. Idempotent: stopping an already
    /// stopped daemon succeeds.
    ///
    /// # Errors
    ///
    /// Returns [`DaemonError`] when the supervisor backend is
    /// unavailable or stopping fails.
    fn stop(&self) -> impl Future<Output = Result<(), DaemonError>> + Send;

    /// Whether the supervised daemon currently reports running.
    fn is_running(&self) -> impl Future<Output = bool> + Send;
}

/// Drives the daemon-side OAuth configuration wizard (spec 010 tranche
/// 2); implemented by infrastructure adapters. One flow at a time per
/// client: the daemon itself keeps a singleton OAuth session.
pub trait OAuthWizard: Send + Sync {
    /// Starts a wizard flow for a new remote and returns the loopback
    /// authorization URL to open in the browser. Pre-OAuth questions
    /// (provider warnings, client credentials) are answered from
    /// `parameters`; the flow then waits in the background while the
    /// user authorizes in the browser.
    ///
    /// # Errors
    ///
    /// Returns [`OAuthError::AlreadyRunning`] when a flow is active,
    /// [`OAuthError::UnsupportedStep`] when the daemon asks a question
    /// this client cannot answer, and [`OAuthError::Transport`] or
    /// [`OAuthError::AuthUrlUnavailable`] when the daemon cannot be
    /// driven or exposes no usable authorization URL.
    fn wizard_start(
        &self,
        name: &str,
        remote_type: &str,
        parameters: &std::collections::BTreeMap<String, String>,
    ) -> impl Future<Output = Result<String, OAuthError>> + Send;

    /// Reports the active flow's observable state.
    ///
    /// # Errors
    ///
    /// Returns [`OAuthError::Transport`] when the daemon cannot be
    /// reached; the flow itself is kept in that case.
    fn wizard_status(&self) -> impl Future<Output = Result<WizardStatus, OAuthError>> + Send;

    /// Cancels the active flow, if any.
    ///
    /// # Errors
    ///
    /// Returns [`OAuthError::NotRunning`] when no flow is active.
    fn wizard_cancel(&self) -> impl Future<Output = Result<(), OAuthError>> + Send;
}
