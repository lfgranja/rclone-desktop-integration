//! IO-free classification of paths against configured mount roots.
//!
//! Symlink resolution is *lexical*: an adapter supplies the textual target,
//! which is joined to the link's parent and normalised by comparing path
//! components. The filesystem is never consulted (constitution principle VI).

use std::path::{Component, Path, PathBuf};

use crate::model::{CanonicalState, PathCandidate, PathStatus};

/// A configured mount: a normalised root plus the identifier reported upstream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountScope {
    root: PathBuf,
    mount_id: String,
}

impl MountScope {
    /// Builds a scope, normalising the root without touching the filesystem.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>, mount_id: impl Into<String>) -> Self {
        Self {
            root: normalize(&root.into()),
            mount_id: mount_id.into(),
        }
    }

    /// The normalised root path.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The upstream mount identifier.
    #[must_use]
    pub fn mount_id(&self) -> &str {
        &self.mount_id
    }
}

/// Classifies paths as managed (inside a configured mount) or unmanaged.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathClassifier {
    mounts: Vec<MountScope>,
}

impl PathClassifier {
    /// Builds a classifier from `(root, mount_id)` pairs.
    ///
    /// Pairs whose root normalises to an empty path are ignored, so an empty
    /// root can never match every path.
    #[must_use]
    pub fn new(mounts: impl IntoIterator<Item = (PathBuf, String)>) -> Self {
        let mounts = mounts
            .into_iter()
            .map(|(root, mount_id)| MountScope::new(root, mount_id))
            .filter(|scope| !scope.root.as_os_str().is_empty())
            .collect();
        Self { mounts }
    }

    /// Lexically normalises a path, collapsing `.` and resolving `..` without IO.
    #[must_use]
    pub fn normalize(path: &Path) -> PathBuf {
        normalize(path)
    }

    /// Resolves a textual symlink target purely by path comparison.
    ///
    /// Absolute targets are normalised as-is; relative targets are joined to
    /// the link's parent first. No filesystem access occurs.
    #[must_use]
    pub fn resolve_target(link: &Path, target: &Path) -> PathBuf {
        if target.is_absolute() {
            normalize(target)
        } else {
            let base = match link.parent() {
                Some(parent) => parent,
                None => Path::new(""),
            };
            normalize(&base.join(target))
        }
    }

    /// Returns the mount scope containing `path`, if any.
    #[must_use]
    pub fn mount_scope_for(&self, path: &Path) -> Option<&MountScope> {
        let path = normalize(path);
        self.mounts
            .iter()
            .find(|scope| is_inside(&scope.root, &path))
    }

    /// Whether `path` lies inside at least one configured mount.
    #[must_use]
    pub fn is_managed(&self, path: &Path) -> bool {
        self.mount_scope_for(path).is_some()
    }

    /// Whether a candidate is managed: the link and its resolved target must
    /// both lie inside a configured mount. The target text is supplied by the
    /// adapter; resolution here is purely lexical and never touches the OS.
    #[must_use]
    pub fn manages_candidate(&self, candidate: &PathCandidate) -> bool {
        let link = candidate.path().as_path();
        if !self.is_managed(link) {
            return false;
        }
        match candidate.symlink_target() {
            Some(target) if !target.as_os_str().is_empty() => {
                self.is_managed(&Self::resolve_target(link, target))
            }
            Some(_) => false,
            None => true,
        }
    }

    /// The identifier of the mount containing `path`, when managed.
    #[must_use]
    pub fn mount_id(&self, path: &Path) -> Option<&str> {
        self.mount_scope_for(path).map(MountScope::mount_id)
    }

    /// The canonical state assigned to paths outside every mount.
    #[must_use]
    pub const fn unmanaged_state() -> CanonicalState {
        CanonicalState::Unmanaged
    }

    /// Rewrites an observation outside every mount to `Unmanaged`; managed
    /// observations are returned unchanged.
    #[must_use]
    pub fn classify(&self, status: PathStatus) -> PathStatus {
        if self.is_managed(status.path().as_path()) {
            status
        } else {
            PathStatus::with_observation(
                status.path().clone(),
                status.mount_id(),
                CanonicalState::Unmanaged,
                None,
                status.observed_at(),
                status.stale(),
                status.generation(),
            )
        }
    }
}

/// Pure lexical normalisation; `..` pops a component, `.` is skipped.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Component-wise containment check on already-normalised paths.
fn is_inside(root: &Path, path: &Path) -> bool {
    path == root || path.starts_with(root)
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::path::{Path, PathBuf};

    use crate::error::StatusError;
    use crate::model::{CanonicalState, ManagedPath, PathStatus};
    use crate::ports::StatusSource;
    use crate::service::batch_coalescer::BatchCoalescer;
    use crate::service::degradation::RetryPolicy;
    use crate::service::status_service::StatusService;

    use super::PathClassifier;

    fn classifier() -> PathClassifier {
        PathClassifier::new(vec![(PathBuf::from("/mnt/drive"), "drive".to_string())])
    }

    #[test]
    fn manages_only_paths_inside_a_configured_mount() {
        let c = classifier();
        assert!(c.is_managed(Path::new("/mnt/drive/a.txt")));
        assert!(c.is_managed(Path::new("/mnt/drive/nested/b.txt")));
        assert!(!c.is_managed(Path::new("/mnt/other/a.txt")));
        assert!(!c.is_managed(Path::new("/etc/passwd")));
        assert_eq!(c.mount_id(Path::new("/mnt/drive/a.txt")), Some("drive"));
        assert_eq!(c.mount_id(Path::new("/etc/passwd")), None);
    }

    #[test]
    fn resolves_symlink_targets_without_filesystem_access() {
        let c = classifier();
        let link = Path::new("/mnt/drive/shortcut");

        let relative = PathClassifier::resolve_target(link, Path::new("nested/real.txt"));
        assert_eq!(relative, PathBuf::from("/mnt/drive/nested/real.txt"));
        assert!(c.is_managed(&relative));

        let escaping = PathClassifier::resolve_target(link, Path::new("../../outside.txt"));
        assert_eq!(escaping, PathBuf::from("/outside.txt"));
        assert!(!c.is_managed(&escaping));

        let absolute = PathClassifier::resolve_target(link, Path::new("/mnt/drive/abs.txt"));
        assert_eq!(absolute, PathBuf::from("/mnt/drive/abs.txt"));
        assert!(c.is_managed(&absolute));
    }

    #[test]
    fn outside_path_is_classified_as_unmanaged() {
        let c = classifier();
        let status = PathStatus::new(
            ManagedPath::new("/etc/passwd"),
            CanonicalState::LocalAvailable,
            None,
            7,
        );
        let classified = c.classify(status);
        assert_eq!(classified.state(), CanonicalState::Unmanaged);
        assert_eq!(classified.generation(), 7);
        assert_eq!(classified.percentage(), None);
        assert_eq!(PathClassifier::unmanaged_state(), CanonicalState::Unmanaged);
    }

    /// Stub source: the plan for a rejected path must contain no batch, so
    /// `query` is never called and no external call can occur.
    struct NeverQueried;

    impl StatusSource for NeverQueried {
        fn query(
            &self,
            _paths: &[ManagedPath],
        ) -> impl Future<Output = Result<Vec<PathStatus>, StatusError>> + Send {
            std::future::ready(Ok(Vec::new()))
        }
    }

    #[test]
    fn symlink_escaping_mount_is_classified_unmanaged() {
        let c = classifier();
        let link = Path::new("/mnt/drive/shortcut");

        // Resolve the textual target first, then classify the resolved path:
        // this is the chain used before any state source is consulted.
        let resolved = PathClassifier::resolve_target(link, Path::new("../../etc/passwd"));
        assert_eq!(resolved, PathBuf::from("/etc/passwd"));

        let classified = c.classify(PathStatus::new(
            ManagedPath::new(resolved.clone()),
            CanonicalState::Uploading,
            Some(42),
            11,
        ));
        assert_eq!(classified.path().as_path(), resolved.as_path());
        assert_eq!(classified.state(), CanonicalState::Unmanaged);
        assert_eq!(classified.percentage(), None);
        assert_eq!(classified.generation(), 11);

        // No mount scope means StatusService::plan emits no batch, so no
        // StatusSource::query is scheduled; classify itself is pure (no IO).
        assert!(c.mount_scope_for(&resolved).is_none());
        let service = StatusService::new(
            &NeverQueried,
            &c,
            BatchCoalescer::default(),
            RetryPolicy::default(),
        );
        assert_eq!(
            service
                .plan(&[ManagedPath::new(resolved)])
                .into_batches()
                .first(),
            None
        );
    }

    #[test]
    fn absolute_symlink_target_outside_mount_is_classified_unmanaged() {
        let c = classifier();
        let resolved = PathClassifier::resolve_target(
            Path::new("/mnt/drive/shortcut"),
            Path::new("/etc/shadow"),
        );
        assert_eq!(resolved, PathBuf::from("/etc/shadow"));

        let classified = c.classify(PathStatus::new(
            ManagedPath::new(resolved.clone()),
            CanonicalState::LocalAvailable,
            None,
            3,
        ));
        assert_eq!(classified.state(), CanonicalState::Unmanaged);
        assert!(c.mount_scope_for(&resolved).is_none());
    }
}
