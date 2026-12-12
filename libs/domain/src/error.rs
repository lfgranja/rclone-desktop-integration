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

/// Failures produced while resolving or verifying credential material.
///
/// Variants carry no payload: error values never contain a path to, or bytes
/// of, a secret.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AuthError {
    /// The credential reference was malformed or escaped its root.
    #[error("credential reference is invalid")]
    InvalidReference,
    /// The credential material could not be read.
    #[error("credential material is unavailable")]
    Unavailable,
    /// The supplied bytes did not match the stored credential.
    #[error("credential verification failed")]
    Unauthorized,
    /// The credential file had permissions weaker than the required mode.
    #[error("unsafe credential permissions")]
    Permission,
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

/// Failures produced by user-initiated file-manager actions (spec 005).
///
/// Variants carry no payload: no path, credential or backend detail ever
/// reaches a shell plugin or a log line through these errors.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum OverlayActionError {
    /// The request is malformed or escapes the configured mount roots.
    #[error("overlay action request is invalid")]
    InvalidRequest,
    /// The backend does not support the requested action.
    #[error("overlay action is not supported by this backend")]
    Unsupported,
    /// The action could not be completed right now.
    #[error("overlay action is unavailable")]
    Unavailable,
    /// The copy destination already exists and overwrite was not
    /// explicitly allowed by the user (spec 006, FR-003).
    #[error("overlay action needs overwrite confirmation")]
    OverwriteConfirmationRequired,
}

/// Failures produced while validating or writing local state.
///
/// Detail strings are limited to paths and parser messages: no secret is ever
/// included in a variant payload.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StoreError {
    /// The path escaped its configured root or traversed an unsafe symlink.
    #[error("invalid state path: {0}")]
    InvalidPath(String),
    /// A filesystem operation failed.
    #[error("state filesystem error: {0}")]
    Io(String),
    /// A directory or file had permissions weaker than the required mode.
    #[error("unsafe state permissions: {0}")]
    Permission(String),
    /// The stored payload was not a valid preference document.
    #[error("invalid preference document: {0}")]
    Serialization(String),
}
