//! Canonical, IO-free state model shared by adapters and presentation.

use std::path::{Path, PathBuf};

/// A path managed by the application; wrapping it never touches the filesystem.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ManagedPath(PathBuf);

impl ManagedPath {
    /// Wraps a path without inspecting the filesystem.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    /// Borrows the wrapped path.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }

    /// Gives back the owned `PathBuf`.
    #[must_use]
    pub fn into_path_buf(self) -> PathBuf {
        self.0
    }
}

impl From<PathBuf> for ManagedPath {
    fn from(path: PathBuf) -> Self {
        Self(path)
    }
}

impl From<&Path> for ManagedPath {
    fn from(path: &Path) -> Self {
        Self(path.to_path_buf())
    }
}

/// Status of one managed path, normalized across every upstream contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanonicalState {
    /// The file is present locally and fully available.
    LocalAvailable,
    /// The file only exists in the remote.
    RemoteOnly,
    /// The file is queued for upload.
    PendingUpload,
    /// The file is currently being uploaded.
    Uploading,
    /// The status source could not be queried.
    Unavailable,
    /// The remote connection is down.
    Disconnected,
    /// The VFS cache restarted; state is being rebuilt.
    CacheRestarting,
    /// The path is outside the managed set.
    Unmanaged,
}

impl CanonicalState {
    /// Every canonical state, in stable declaration order.
    pub const ALL: [Self; 8] = [
        Self::LocalAvailable,
        Self::RemoteOnly,
        Self::PendingUpload,
        Self::Uploading,
        Self::Unavailable,
        Self::Disconnected,
        Self::CacheRestarting,
        Self::Unmanaged,
    ];

    /// Whether this state carries upload progress.
    #[must_use]
    pub const fn is_upload(self) -> bool {
        matches!(self, Self::PendingUpload | Self::Uploading)
    }
}

/// Canonical observation for a single managed path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathStatus {
    path: ManagedPath,
    state: CanonicalState,
    percentage: Option<u8>,
    generation: u64,
}

impl PathStatus {
    /// Builds a status, keeping progress only for upload states and within `0..=100`.
    #[must_use]
    pub fn new(
        path: ManagedPath,
        state: CanonicalState,
        percentage: Option<u8>,
        generation: u64,
    ) -> Self {
        let percentage = if state.is_upload() {
            percentage.filter(|value| *value <= 100)
        } else {
            None
        };
        Self {
            path,
            state,
            percentage,
            generation,
        }
    }

    /// Borrows the managed path.
    #[must_use]
    pub fn path(&self) -> &ManagedPath {
        &self.path
    }

    /// Returns the canonical state.
    #[must_use]
    pub const fn state(&self) -> CanonicalState {
        self.state
    }

    /// Returns progress, if any; always within `0..=100`.
    #[must_use]
    pub const fn percentage(&self) -> Option<u8> {
        self.percentage
    }

    /// Returns the generation that produced this observation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Invariant: a present percentage is always within `0..=100`.
    #[must_use]
    pub const fn has_valid_percentage(&self) -> bool {
        match self.percentage {
            Some(value) => value <= 100,
            None => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_path() -> ManagedPath {
        ManagedPath::new("/mnt/rclone/sample.txt")
    }

    #[test]
    fn managed_path_is_a_pure_newtype() {
        let path = ManagedPath::from(Path::new("/mnt/rclone/sample.txt"));
        assert_eq!(path.as_path(), Path::new("/mnt/rclone/sample.txt"));
        assert_eq!(path, sample_path());
        assert_eq!(
            path.into_path_buf(),
            PathBuf::from("/mnt/rclone/sample.txt")
        );
    }

    #[test]
    fn out_of_range_progress_is_dropped() {
        let status = PathStatus::new(sample_path(), CanonicalState::Uploading, Some(101), 3);
        assert_eq!(status.percentage(), None);
        assert!(status.has_valid_percentage());
    }

    #[test]
    fn progress_is_only_meaningful_for_upload_states() {
        let status = PathStatus::new(sample_path(), CanonicalState::LocalAvailable, Some(50), 3);
        assert_eq!(status.percentage(), None);
        assert_eq!(status.state(), CanonicalState::LocalAvailable);
        assert_eq!(status.generation(), 3);
    }

    /// Proptest-style invariant sweep using `std` only: every byte x every state.
    #[test]
    fn percentage_invariant_holds_for_every_state_and_byte() {
        for state in CanonicalState::ALL {
            for raw in 0u8..=u8::MAX {
                let status = PathStatus::new(sample_path(), state, Some(raw), 7);
                let expected = if state.is_upload() && raw <= 100 {
                    Some(raw)
                } else {
                    None
                };
                assert_eq!(status.percentage(), expected, "state={state:?} raw={raw}");
                assert!(status.has_valid_percentage());
            }
            let absent = PathStatus::new(sample_path(), state, None, 0);
            assert_eq!(absent.percentage(), None);
            assert_eq!(absent.state(), state);
        }
    }
}
