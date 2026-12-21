//! Local persistence for GUI preferences only.
//!
//! Remotes, VFS cache and uploads remain exclusively in rclone (ADR 0002).
//! This module writes a single preferences file through [`SecureFileCreator`]
//! after [`PathValidator`] has approved the target path. There is no direct
//! unbuffered file write and no credential text in this module.

pub mod file_state_store;
pub mod mount_profile;
pub mod path_validator;
pub mod secure_file;

pub use file_state_store::FileStateStore;
pub use mount_profile::MountProfileStore;
pub use path_validator::PathValidator;
pub use secure_file::SecureFileCreator;

pub use rclone_domain::StoreError;
