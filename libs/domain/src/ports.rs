//! Ports implemented by adapters outside the domain.

use crate::error::StatusError;
use crate::model::{ManagedPath, PathStatus};

/// Source of canonical per-path status; implemented by infrastructure adapters.
pub trait StatusSource: Send + Sync {
    /// Queries the given paths, returning one canonical [`PathStatus`] per path.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError`] when the source cannot answer the query.
    fn query(
        &self,
        paths: &[ManagedPath],
    ) -> impl std::future::Future<Output = Result<Vec<PathStatus>, StatusError>> + Send;
}
