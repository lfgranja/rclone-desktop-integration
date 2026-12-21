//! Deterministic in-memory [`RcClient`] used to pin the port contract without IO.
//!
//! The client retains its configuration, canned status answers and remote names;
//! `query_status` returns the configured answers whose paths are requested and
//! the remote-management methods mutate only in-memory state. No socket, rclone
//! process or network access occurs here.

use std::collections::BTreeMap;
use std::future::Future;
use std::sync::RwLock;

use rclone_domain::{
    CopyOutcome, DiskUsage, ManagedPath, MountEntry, MountOptionsDraft, MountOptionsSchema,
    PathStatus, RcClient, RcConfig, RemoteConfig, RemoteQuota, StatusError, TransferSnapshot,
    VfsCacheStats,
};

/// Deterministic RC client holding its configuration and answers in memory.
#[derive(Debug)]
pub struct InMemoryRcClient {
    config: RcConfig,
    statuses: Vec<PathStatus>,
    remotes: RwLock<BTreeMap<String, BTreeMap<String, String>>>,
    mounts: RwLock<Vec<MountEntry>>,
    copies: RwLock<Vec<(String, String, String, String)>>,
    stopped_jobs: RwLock<Vec<String>>,
    snapshot: RwLock<TransferSnapshot>,
    quotas: RwLock<BTreeMap<String, RemoteQuota>>,
}

impl InMemoryRcClient {
    /// Creates a client from an RC configuration and canned status answers.
    #[must_use]
    pub fn new(config: RcConfig, statuses: Vec<PathStatus>) -> Self {
        Self {
            config,
            statuses,
            remotes: RwLock::new(BTreeMap::new()),
            mounts: RwLock::new(Vec::new()),
            copies: RwLock::new(Vec::new()),
            stopped_jobs: RwLock::new(Vec::new()),
            snapshot: RwLock::new(TransferSnapshot::default()),
            quotas: RwLock::new(BTreeMap::new()),
        }
    }

    /// Replaces the canned answers for the eventual query implementation.
    pub fn set_statuses(&mut self, statuses: Vec<PathStatus>) {
        self.statuses = statuses;
    }

    /// Replaces the mounts returned by [`RcClient::list_mounts`].
    pub fn set_mounts(&mut self, mounts: Vec<MountEntry>) {
        self.mounts = RwLock::new(mounts);
    }

    /// Replaces the snapshot returned by [`RcClient::transfer_snapshot`].
    pub fn set_transfer_snapshot(&mut self, snapshot: TransferSnapshot) {
        self.snapshot = RwLock::new(snapshot);
    }

    /// Records the quota returned by [`RcClient::remote_quota`] for `fs`.
    pub fn set_quota(&mut self, fs: &str, quota: RemoteQuota) {
        match self.quotas.get_mut() {
            Ok(quotas) => {
                quotas.insert(fs.to_owned(), quota);
            }
            Err(poisoned) => {
                poisoned.into_inner().insert(fs.to_owned(), quota);
            }
        }
    }

    /// Returns every copy recorded by [`RcClient::copy_file`], in order.
    #[must_use]
    pub fn copy_requests(&self) -> Vec<(String, String, String, String)> {
        match self.copies.read() {
            Ok(copies) => copies.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    /// Returns every job identifier stopped via [`RcClient::stop_job`].
    #[must_use]
    pub fn stopped_jobs(&self) -> Vec<String> {
        match self.stopped_jobs.read() {
            Ok(stopped) => stopped.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn insert_remote(&self, remote: &RemoteConfig) -> Result<(), StatusError> {
        self.remotes
            .write()
            .map(|mut remotes| {
                remotes.insert(remote.name().to_owned(), remote.parameters().clone());
            })
            .map_err(|_| StatusError::Unavailable)
    }

    fn add_remote_entry(&self, remote: &RemoteConfig) -> Result<(), StatusError> {
        self.remotes
            .write()
            .map(|mut remotes| {
                remotes
                    .entry(remote.name().to_owned())
                    .or_insert_with(|| remote.parameters().clone());
            })
            .map_err(|_| StatusError::Unavailable)
    }
}

impl Clone for InMemoryRcClient {
    fn clone(&self) -> Self {
        let remotes = match self.remotes.read() {
            Ok(names) => names.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let mounts = match self.mounts.read() {
            Ok(mounts) => mounts.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let copies = match self.copies.read() {
            Ok(copies) => copies.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let stopped_jobs = match self.stopped_jobs.read() {
            Ok(stopped) => stopped.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let snapshot = match self.snapshot.read() {
            Ok(snapshot) => snapshot.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        let quotas = match self.quotas.read() {
            Ok(quotas) => quotas.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        Self {
            config: self.config.clone(),
            statuses: self.statuses.clone(),
            remotes: RwLock::new(remotes),
            mounts: RwLock::new(mounts),
            copies: RwLock::new(copies),
            stopped_jobs: RwLock::new(stopped_jobs),
            snapshot: RwLock::new(snapshot),
            quotas: RwLock::new(quotas),
        }
    }
}

impl RcClient for InMemoryRcClient {
    fn config(&self) -> &RcConfig {
        &self.config
    }

    fn query_status(
        &self,
        paths: &[ManagedPath],
    ) -> impl Future<Output = Result<Vec<PathStatus>, StatusError>> + Send {
        let selected: Vec<PathStatus> = self
            .statuses
            .iter()
            .filter(|status| paths.contains(status.path()))
            .cloned()
            .collect();
        async move { Ok(selected) }
    }

    /// Lists the in-memory remote names in sorted order.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn list_remotes(&self) -> impl Future<Output = Result<Vec<String>, StatusError>> + Send {
        let remotes: Result<Vec<String>, StatusError> = self
            .remotes
            .read()
            .map(|names| names.keys().cloned().collect())
            .map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            remotes
        }
    }

    /// Returns a clone of the in-memory mounts in insertion order.
    fn list_mounts(&self) -> impl Future<Output = Result<Vec<MountEntry>, StatusError>> + Send {
        let mounts = self
            .mounts
            .read()
            .map(|mounts| mounts.clone())
            .map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            mounts
        }
    }

    /// Inserts the named remote; adding an existing name is a no-op.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn add_remote(
        &self,
        remote: &RemoteConfig,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let inserted = self.add_remote_entry(remote);
        async move {
            std::future::ready(()).await;
            inserted
        }
    }

    /// Ensures the named remote is present, replacing any prior entry.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn update_remote(
        &self,
        remote: &RemoteConfig,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let inserted = self.insert_remote(remote);
        async move {
            std::future::ready(()).await;
            inserted
        }
    }

    /// Merges the supplied parameters into the named remote.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] when the remote is absent or the
    /// in-memory state lock is poisoned.
    fn update_remote_parameters(
        &self,
        name: &str,
        parameters: &BTreeMap<String, String>,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let updated = self
            .remotes
            .write()
            .map_err(|_| StatusError::Unavailable)
            .and_then(|mut remotes| {
                remotes
                    .get_mut(name)
                    .ok_or(StatusError::Unavailable)
                    .map(|stored| stored.extend(parameters.clone()))
            });
        async move {
            std::future::ready(()).await;
            updated
        }
    }

    /// Removes the named remote; removing an absent name is a no-op.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn remove_remote(&self, name: &str) -> impl Future<Output = Result<(), StatusError>> + Send {
        let removed = self
            .remotes
            .write()
            .map(|mut names| {
                names.remove(name);
            })
            .map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            removed
        }
    }

    /// Records a mount for the named remote; the mount point grows as `name:`.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn mount_remote(
        &self,
        name: &str,
        mount_point: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let mounted = self.mounts.write().map(|mut mounts| {
            let fs = format!("{name}:");
            mounts.retain(|mount| mount.mount_point() != mount_point);
            mounts.push(MountEntry::new(fs, mount_point));
        });
        let mounted = mounted.map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            mounted
        }
    }

    /// Removes the mount at the supplied point; an absent point is a no-op.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn unmount_remote(
        &self,
        mount_point: &str,
    ) -> impl Future<Output = Result<(), StatusError>> + Send {
        let unmounted = self.mounts.write().map(|mut mounts| {
            mounts.retain(|mount| mount.mount_point() != mount_point);
        });
        let unmounted = unmounted.map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            unmounted
        }
    }

    /// Records the copy and assigns sequential job identifiers from 1.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn copy_file(
        &self,
        src_fs: &str,
        src_remote: &str,
        dst_fs: &str,
        dst_remote: &str,
    ) -> impl Future<Output = Result<CopyOutcome, StatusError>> + Send {
        let recorded = self.copies.write().map(|mut copies| {
            copies.push((
                src_fs.to_owned(),
                src_remote.to_owned(),
                dst_fs.to_owned(),
                dst_remote.to_owned(),
            ));
            copies.len().to_string()
        });
        let recorded = recorded.map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            recorded.map(|job_id| CopyOutcome::new(Some(job_id)))
        }
    }

    /// Returns the configured snapshot.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn transfer_snapshot(
        &self,
    ) -> impl Future<Output = Result<TransferSnapshot, StatusError>> + Send {
        let snapshot = self
            .snapshot
            .read()
            .map(|snapshot| snapshot.clone())
            .map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            snapshot
        }
    }

    /// Records the stopped job identifier when it is known: a running job
    /// from the configured snapshot or a copy job this fake issued.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] for an unknown job identifier
    /// or if the in-memory state lock is poisoned.
    fn stop_job(&self, job_id: &str) -> impl Future<Output = Result<(), StatusError>> + Send {
        let known_from_snapshot = self
            .snapshot
            .read()
            .is_ok_and(|snapshot| snapshot.running_jobs().iter().any(|id| id == job_id));
        let known_from_copies = self
            .copies
            .read()
            .is_ok_and(|copies| (1..=copies.len()).any(|index| index.to_string() == job_id));
        let stopped = if known_from_snapshot || known_from_copies {
            self.stopped_jobs
                .write()
                .map(|mut stopped| stopped.push(job_id.to_owned()))
                .map_err(|_| StatusError::Unavailable)
        } else {
            Err(StatusError::Unavailable)
        };
        async move {
            std::future::ready(()).await;
            stopped
        }
    }

    /// Returns the quota recorded for `fs`, or `None` when none was set.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn remote_quota(
        &self,
        fs: &str,
    ) -> impl Future<Output = Result<Option<RemoteQuota>, StatusError>> + Send {
        let quota = self
            .quotas
            .read()
            .map(|quotas| quotas.get(fs).cloned())
            .map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            quota
        }
    }

    /// Mirrors the in-memory mounts as VFS entries (no separate VFS state).
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::Unavailable`] if the in-memory state lock is poisoned.
    fn vfs_list(&self) -> impl Future<Output = Result<Vec<MountEntry>, StatusError>> + Send {
        let mounts = self
            .mounts
            .read()
            .map(|mounts| mounts.clone())
            .map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            mounts
        }
    }

    /// The in-memory client holds no VFS counters: the state is unavailable.
    async fn vfs_stats(&self, _fs: &str) -> Result<VfsCacheStats, StatusError> {
        std::future::ready(()).await;
        Err(StatusError::Unavailable)
    }

    /// The in-memory client holds no disk measurements: the state is unavailable.
    async fn disk_usage(&self, _path: &str) -> Result<DiskUsage, StatusError> {
        std::future::ready(()).await;
        Err(StatusError::Unavailable)
    }

    /// The in-memory client announces no mount options.
    async fn mount_options_schema(&self) -> Result<MountOptionsSchema, StatusError> {
        std::future::ready(()).await;
        Ok(MountOptionsSchema::default())
    }

    /// Records the mount exactly like `mount_remote`: options do not change
    /// the in-memory bookkeeping.
    async fn mount_remote_with_options(
        &self,
        name: &str,
        mount_point: &str,
        _options: &MountOptionsDraft,
    ) -> Result<(), StatusError> {
        std::future::ready(()).await;
        self.mounts
            .write()
            .map(|mut mounts| {
                mounts.retain(|mount| mount.mount_point() != mount_point);
                mounts.push(MountEntry::new(format!("{name}:"), mount_point));
            })
            .map_err(|_| StatusError::Unavailable)
    }
}
