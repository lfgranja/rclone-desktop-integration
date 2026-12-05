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
    ManagedPath, MountEntry, PathStatus, RcClient, RcConfig, RemoteConfig, StatusError,
};

/// Deterministic RC client holding its configuration and answers in memory.
#[derive(Debug)]
pub struct InMemoryRcClient {
    config: RcConfig,
    statuses: Vec<PathStatus>,
    remotes: RwLock<BTreeMap<String, BTreeMap<String, String>>>,
    mounts: RwLock<Vec<MountEntry>>,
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
        Self {
            config: self.config.clone(),
            statuses: self.statuses.clone(),
            remotes: RwLock::new(remotes),
            mounts: RwLock::new(mounts),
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
}
