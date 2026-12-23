#![allow(clippy::module_name_repetitions)]
//! Filesystem boundary checks for paths handled by the local storage adapter.
//!
//! The domain's [`PathClassifier`] owns the lexical containment and symlink
//! target resolution rules. This module only performs the filesystem reads
//! needed to supply the textual symlink targets; it never writes.

use std::collections::VecDeque;
use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use rclone_domain::PathClassifier;

use super::StoreError;

/// Guards against symlink cycles before a path can be classified.
const MAX_SYMLINK_HOPS: usize = 40;

/// Validates that a path resolves inside one of the configured roots.
#[derive(Debug, Clone)]
pub struct PathValidator {
    classifier: PathClassifier,
}

impl PathValidator {
    /// Builds a validator for the given roots.
    ///
    /// Roots are normalised without trusting relative paths: a relative root
    /// is anchored to the current directory. The deepest existing prefix is
    /// canonicalised so a symlinked root prefix does not look like an escape.
    #[must_use]
    pub fn new(roots: &[PathBuf]) -> Self {
        let cwd = std::env::current_dir().ok();
        let roots: Vec<(PathBuf, String)> = roots
            .iter()
            .map(|root| {
                let anchored = if root.is_absolute() {
                    root.clone()
                } else {
                    cwd.as_ref()
                        .map_or_else(|| root.clone(), |dir| dir.join(root))
                };
                let normalised = anchored_root(&anchored);
                (normalised, String::new())
            })
            .filter(|(root, _)| !root.as_os_str().is_empty())
            .collect();

        Self {
            classifier: PathClassifier::new(roots),
        }
    }

    /// Resolves `path` and returns it only when it stays inside a configured
    /// root. Every rejection is an [`StoreError::InvalidPath`] with a fixed,
    /// secret-free message.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::InvalidPath`] when the path or any symlink it
    /// traverses resolves outside the roots, or when metadata cannot be read.
    pub fn validate(&self, path: &Path) -> Result<PathBuf, StoreError> {
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            let cwd =
                std::env::current_dir().map_err(|_| invalid("path could not be made absolute"))?;
            cwd.join(path)
        };

        let mut pending: VecDeque<OsString> = absolute
            .components()
            .filter_map(|component| match component {
                Component::CurDir => None,
                other => Some(other.as_os_str().to_os_string()),
            })
            .collect();
        let mut resolved = PathBuf::new();
        let mut hops = 0usize;

        while let Some(component) = pending.pop_front() {
            if component.as_os_str() == OsStr::new("..") {
                resolved.pop();
                if !self.classifier.is_managed(&resolved) {
                    return Err(invalid("path escapes a configured root"));
                }
                continue;
            }

            let candidate = resolved.join(&component);
            match std::fs::symlink_metadata(&candidate) {
                Ok(metadata) => {
                    if metadata.file_type().is_symlink() {
                        hops += 1;
                        if hops > MAX_SYMLINK_HOPS {
                            return Err(invalid("symlink chain is too deep"));
                        }
                        let target = std::fs::read_link(&candidate)
                            .map_err(|_| invalid("symlink target could not be read"))?;
                        let target_path = PathClassifier::resolve_target(&candidate, &target);
                        if self.classifier.is_managed(&candidate)
                            && !self.classifier.is_managed(&target_path)
                        {
                            return Err(invalid("symlink target escapes a configured root"));
                        }
                        resolved = if target.is_absolute() {
                            PathBuf::new()
                        } else {
                            candidate.parent().unwrap_or(Path::new("")).to_path_buf()
                        };
                        let tail: Vec<OsString> = target
                            .components()
                            .filter_map(|part| match part {
                                Component::CurDir => None,
                                other => Some(other.as_os_str().to_os_string()),
                            })
                            .collect();
                        for part in tail.into_iter().rev() {
                            pending.push_front(part);
                        }
                    } else {
                        resolved = candidate;
                    }
                }
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    // A file that does not exist yet may still be created.
                    resolved = candidate;
                }
                Err(_) => return Err(invalid("path could not be inspected")),
            }
        }

        if self.classifier.is_managed(&resolved) {
            Ok(resolved)
        } else {
            Err(invalid("path is outside configured roots"))
        }
    }
}

fn invalid(detail: &'static str) -> StoreError {
    StoreError::InvalidPath(detail.to_owned())
}

/// Canonicalises the deepest existing prefix of a root and re-appends the
/// missing components, so a root under a symlinked prefix works even before
/// the root itself exists.
fn anchored_root(path: &Path) -> PathBuf {
    let mut existing = path.to_path_buf();
    let mut missing = VecDeque::new();
    loop {
        match std::fs::canonicalize(&existing) {
            Ok(mut canonical) => {
                for part in missing {
                    canonical.push(part);
                }
                return PathClassifier::normalize(&canonical);
            }
            Err(_) => match existing.parent() {
                Some(parent) if parent != existing => {
                    if let Some(name) = existing.file_name() {
                        missing.push_front(name.to_os_string());
                    }
                    existing = parent.to_path_buf();
                }
                _ => return PathClassifier::normalize(path),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    /// A unique temporary directory removed even when a test panics.
    struct TempRoot {
        path: PathBuf,
    }

    impl TempRoot {
        fn new() -> std::io::Result<Self> {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let base = std::env::temp_dir();
            for attempt in 0..64u64 {
                let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
                let path = base.join(format!(
                    "path-validator-{}-{stamp}-{id}-{attempt}",
                    std::process::id()
                ));
                match std::fs::create_dir(&path) {
                    Ok(()) => return Ok(Self { path }),
                    Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
            }
            Err(std::io::Error::new(
                ErrorKind::AlreadyExists,
                "no unique temporary directory",
            ))
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    fn must<T>(result: std::io::Result<T>) -> T {
        match result {
            Ok(value) => value,
            Err(error) => panic!("temporary filesystem setup failed: {error}"),
        }
    }

    fn validator(root: &Path) -> PathValidator {
        PathValidator::new(&[root.to_path_buf()])
    }

    fn assert_invalid(result: &Result<PathBuf, StoreError>) {
        match result {
            Err(StoreError::InvalidPath(_)) => {}
            _ => panic!("expected InvalidPath"),
        }
    }

    #[cfg(unix)]
    fn make_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
        std::os::unix::fs::symlink(target, link)
    }

    #[cfg(windows)]
    fn make_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
        if target.is_dir() {
            std::os::windows::fs::symlink_dir(target, link)
        } else {
            std::os::windows::fs::symlink_file(target, link)
        }
    }

    #[test]
    fn rejects_traversal_escape_without_leaking_the_path() {
        let root = must(TempRoot::new());
        let validator = validator(&root.path);
        let attempted = root
            .path
            .join("nested")
            .join("..")
            .join("..")
            .join("top-secret-token");

        match validator.validate(&attempted) {
            Err(StoreError::InvalidPath(message)) => {
                assert!(!message.contains("top-secret-token"));
                assert!(!message.contains("nested"));
            }
            _ => panic!("expected InvalidPath"),
        }
    }

    #[test]
    fn rejects_absolute_path_outside_root() {
        let root = must(TempRoot::new());
        let sibling = must(TempRoot::new());
        let validator = validator(&root.path);
        let outside = sibling.path.join("sibling-outside-root");

        assert_invalid(&validator.validate(&outside));
    }

    #[test]
    fn rejects_symlink_that_escapes_root_relatively() {
        let root = must(TempRoot::new());
        let outside = must(TempRoot::new());
        let target = outside.path.join("outside.txt");
        must(std::fs::write(&target, b"public"));
        let link = root.path.join("escape");
        must(make_symlink(&target, &link));
        let validator = validator(&root.path);

        assert_invalid(&validator.validate(&link));
        assert_invalid(&validator.validate(&link.join("preferences.json")));
    }

    #[test]
    fn rejects_symlink_that_escapes_root_absolutely() {
        let root = must(TempRoot::new());
        let outside = must(TempRoot::new());
        let link = root.path.join("absolute-escape");
        must(make_symlink(&outside.path, &link));
        let validator = validator(&root.path);

        assert_invalid(&validator.validate(&link.join("preferences.json")));
    }

    // [NV] Windows: canonicalized verbatim prefixes are not covered by the
    // probe yet; the containment rule is only proven on Unix.
    #[cfg_attr(windows, ignore = "Windows path containment is [NV]")]
    #[test]
    fn accepts_path_inside_root() {
        let root = must(TempRoot::new());
        let nested = root.path.join("nested");
        must(std::fs::create_dir(&nested));
        let file = nested.join("preferences.json");
        must(std::fs::write(&file, b"{}"));
        let validator = validator(&root.path);

        match validator.validate(&file) {
            Ok(resolved) => {
                assert!(validator.classifier.is_managed(&resolved));
                assert!(resolved.ends_with("preferences.json"));
            }
            Err(error) => panic!("expected an inside-root path to be accepted: {error}"),
        }
    }
}
