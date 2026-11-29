//! Ports implemented by adapters outside the domain.

use std::future::Future;

use crate::error::{OverlayError, StatusError};
use crate::model::{ManagedPath, OverlayCapabilities, OverlayDecision, PathStatus};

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
