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

/// Failures produced while provisioning the rclone binary (spec 010).
///
/// Variants carry no payload: download URLs, paths, checksums of user
/// content and secret bytes never appear in error values.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ProvisionError {
    /// The pinned download could not be fetched.
    #[error("rclone download failed")]
    DownloadFailed,
    /// The downloaded archive did not match the pinned checksum.
    #[error("rclone download checksum mismatch")]
    ChecksumMismatch,
    /// The downloaded archive could not be unpacked.
    #[error("rclone archive could not be unpacked")]
    ExtractFailed,
    /// No pinned build exists for this architecture.
    #[error("no pinned rclone build for this architecture")]
    UnsupportedArch,
    /// The per-user installation directory could not be written.
    #[error("rclone installation directory is unavailable")]
    IoFailed,
}

/// Failures produced while supervising the rclone daemon (spec 010).
///
/// Variants carry no payload: credential material, unit contents and
/// systemctl output never appear in error values.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DaemonError {
    /// The user systemd manager is not reachable on this host.
    #[error("user systemd manager is unavailable")]
    SystemdUnavailable,
    /// The unit or environment file could not be written.
    #[error("daemon unit could not be written")]
    UnitWriteFailed,
    /// The credential precondition failed before start.
    #[error("daemon credential is unavailable")]
    CredentialUnavailable,
    /// Starting the daemon unit failed.
    #[error("daemon start failed")]
    StartFailed,
    /// Stopping the daemon unit failed.
    #[error("daemon stop failed")]
    StopFailed,
}

/// Failures produced while driving the OAuth configuration wizard over
/// the RC API (spec 010 tranche 2).
///
/// Variants carry no payload: auth URLs (which embed a session state),
/// parameter values and daemon error text never appear in error values.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OAuthError {
    /// A wizard flow is already running on this client.
    #[error("oauth wizard already running")]
    AlreadyRunning,
    /// No wizard flow is running on this client.
    #[error("oauth wizard not running")]
    NotRunning,
    /// The daemon asked a wizard question this client cannot answer.
    #[error("oauth wizard unsupported step")]
    UnsupportedStep,
    /// The daemon reported the flow running but exposed no usable
    /// loopback authorization URL.
    #[error("oauth authorization url unavailable")]
    AuthUrlUnavailable,
    /// The daemon could not be reached or answered unusably.
    #[error("oauth wizard transport failed")]
    Transport,
    /// A remote with this name already exists; the wizard refuses to
    /// drive over it instead of rewriting its section.
    #[error("oauth wizard remote name already exists")]
    NameExists,
    /// The daemon's fixed OAuth callback port (53682) is taken by
    /// another process or blocked, so the browser flow can never
    /// complete. No alternative port exists.
    #[error("oauth callback port unavailable")]
    PortUnavailable,
}

/// Failures produced while validating mount options (spec 014).
#[derive(Debug, Error, PartialEq, Eq)]
pub enum MountOptionError {
    /// The option is not one the dialog may expose (passthrough, daemon
    /// internals or FUSE debugging).
    #[error("mount option is not available")]
    NotAllowed,
    /// The option carries secret material and is never shown.
    #[error("mount option is sensitive")]
    Sensitive,
    /// The option's type is not one this client can validate; it is omitted
    /// instead of becoming a free-text field.
    #[error("mount option type is unsupported")]
    UnsupportedType,
    /// The raw value does not parse as the option's type.
    #[error("mount option value is invalid")]
    InvalidValue,
    /// `allow-other` was requested while the system's fuse.conf does not
    /// enable `user_allow_other`.
    #[error("allow-other requires user_allow_other in fuse.conf")]
    AllowOtherNotPermitted,
}
