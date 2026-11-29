//! Deterministic in-memory [`RcClient`] used to pin the port contract without IO.
//!
//! The client retains its configuration, canned status answers and remote names;
//! `query_status` returns the configured answers whose paths are requested and
//! the remote-management methods mutate only in-memory state. No socket, rclone
//! process or network access occurs here.

use std::collections::BTreeSet;
use std::future::Future;
use std::sync::RwLock;

use rclone_domain::{ManagedPath, PathStatus, RcClient, RcConfig, RemoteConfig, StatusError};

/// Deterministic RC client holding its configuration and answers in memory.
#[derive(Debug)]
pub struct InMemoryRcClient {
    config: RcConfig,
    statuses: Vec<PathStatus>,
    remotes: RwLock<BTreeSet<String>>,
}

impl InMemoryRcClient {
    /// Creates a client from an RC configuration and canned status answers.
    #[must_use]
    pub fn new(config: RcConfig, statuses: Vec<PathStatus>) -> Self {
        Self {
            config,
            statuses,
            remotes: RwLock::new(BTreeSet::new()),
        }
    }

    /// Replaces the canned answers for the eventual query implementation.
    pub fn set_statuses(&mut self, statuses: Vec<PathStatus>) {
        self.statuses = statuses;
    }

    fn insert_remote(&self, name: &str) -> Result<(), StatusError> {
        self.remotes
            .write()
            .map(|mut names| {
                names.insert(name.to_owned());
            })
            .map_err(|_| StatusError::Unavailable)
    }
}

impl Clone for InMemoryRcClient {
    fn clone(&self) -> Self {
        let remotes = match self.remotes.read() {
            Ok(names) => names.clone(),
            Err(poisoned) => poisoned.into_inner().iter().cloned().collect(),
        };
        Self {
            config: self.config.clone(),
            statuses: self.statuses.clone(),
            remotes: RwLock::new(remotes),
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
            .map(|names| names.iter().cloned().collect())
            .map_err(|_| StatusError::Unavailable);
        async move {
            std::future::ready(()).await;
            remotes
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
        let inserted = self.insert_remote(remote.name());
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
        let inserted = self.insert_remote(remote.name());
        async move {
            std::future::ready(()).await;
            inserted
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
}
