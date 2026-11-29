//! Domain-level failures returned by [`crate::ports::StatusSource`].

use thiserror::Error;

/// Failures produced while querying a status source.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum StatusError {
    /// The status source rejected the credentials.
    #[error("status source authentication failed")]
    Unauthorized,
    /// The status source cannot be reached right now.
    #[error("status source is unavailable")]
    Unavailable,
    /// The status source did not answer within the deadline.
    #[error("status query timed out")]
    Timeout,
    /// The status source was configured with invalid settings.
    #[error("invalid status configuration: {detail}")]
    InvalidConfig {
        /// Human-readable reason; never contains a secret.
        detail: String,
    },
}

/// Failures produced while applying overlay decisions to a platform shell.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum OverlayError {
    /// The platform adapter does not implement the requested capability.
    #[error("overlay capability not supported: {capability}")]
    Unsupported {
        /// Name of the missing capability; never contains a path or a secret.
        capability: &'static str,
    },
    /// The platform adapter could not apply the requested decisions.
    #[error("overlay update failed: {detail}")]
    Failed {
        /// Human-readable reason; never contains a secret.
        detail: String,
    },
}
