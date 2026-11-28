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
