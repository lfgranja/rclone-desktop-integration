//! Local persistence for GUI preferences only.
//!
//! Remotes, VFS cache and uploads remain exclusively in rclone (ADR 0002).
//! This module writes a single preferences file through [`SecureFileCreator`]
//! after [`PathValidator`] has approved the target path. There is no direct
//! unbuffered file write and no credential text in this module.

pub mod file_state_store;
pub mod path_validator;
pub mod secure_file;

pub use file_state_store::FileStateStore;
pub use path_validator::PathValidator;
pub use secure_file::SecureFileCreator;

/// Failures produced while validating or writing local state.
///
/// Details are limited to paths and parser messages: no secret is ever
/// included in a variant payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// The path escaped its configured root or traversed an unsafe symlink.
    InvalidPath(String),
    /// A filesystem operation failed.
    Io(String),
    /// A directory or file had permissions weaker than the required mode.
    Permission(String),
    /// The stored payload was not a valid preference document.
    Serialization(String),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidPath(detail) => write!(formatter, "invalid state path: {detail}"),
            Self::Io(detail) => write!(formatter, "state filesystem error: {detail}"),
            Self::Permission(detail) => write!(formatter, "unsafe state permissions: {detail}"),
            Self::Serialization(detail) => {
                write!(formatter, "invalid preference document: {detail}")
            }
        }
    }
}

impl std::error::Error for StoreError {}
