//! Deterministic in-memory [`RcClient`] used to pin the port contract without IO.
//!
//! The client retains its configuration and canned status answers; `query_status`
//! returns the configured answers whose paths are requested. No socket, rclone
//! process or network access occurs here. The initial RED (A49) was captured
//! against a deliberately stubbed `Unavailable` answer.

use std::future::Future;

use rclone_domain::{ManagedPath, PathStatus, RcClient, RcConfig, StatusError};

/// Deterministic RC client holding its configuration and answers in memory.
#[derive(Debug, Clone)]
pub struct InMemoryRcClient {
    config: RcConfig,
    statuses: Vec<PathStatus>,
}

impl InMemoryRcClient {
    /// Creates a client from an RC configuration and canned status answers.
    #[must_use]
    pub fn new(config: RcConfig, statuses: Vec<PathStatus>) -> Self {
        Self { config, statuses }
    }

    /// Replaces the canned answers for the eventual query implementation.
    pub fn set_statuses(&mut self, statuses: Vec<PathStatus>) {
        self.statuses = statuses;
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
}
