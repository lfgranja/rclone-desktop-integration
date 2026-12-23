//! Secure, atomic file creation for local preference storage.
//!
//! Directories are created with mode `0o700`. Every write goes through a
//! temporary file in the destination directory (mode `0o600`), which is
//! written, synced and finally renamed over the destination.

#[cfg(unix)]
use std::fs;
#[cfg(unix)]
use std::fs::OpenOptions;
#[cfg(unix)]
use std::io;
#[cfg(unix)]
use std::io::Write;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::sync::atomic::AtomicU64;
#[cfg(unix)]
use std::sync::atomic::Ordering;

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

use crate::storage::StoreError;

#[cfg(unix)]
static TEMP_NONCE: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
const MAX_TEMP_ATTEMPTS: u8 = 8;

/// Creates directories and writes files with restrictive permissions.
#[derive(Debug, Clone, Copy, Default)]
pub struct SecureFileCreator;

impl SecureFileCreator {
    /// Creates `path` and any missing parents with mode `0o700`.
    ///
    /// Existing directories are left untouched.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::Permission`] when the directory cannot be
    /// created securely. Non-Unix platforms return an error because Unix
    /// mode bits are unavailable there.
    pub fn ensure_secure_dir(path: &Path) -> Result<(), StoreError> {
        #[cfg(unix)]
        {
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true).mode(0o700);
            builder.create(path).map_err(|err| {
                StoreError::Permission(format!(
                    "cannot create secure directory {}: {err}",
                    path.display()
                ))
            })
        }
        #[cfg(not(unix))]
        {
            let _ = path;
            Err(StoreError::Permission(
                "secure directories require Unix permissions (0o700)".to_owned(),
            ))
        }
    }

    /// Atomically replaces `path` with `bytes` using a `0o600` temporary
    /// file in the same directory.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::InvalidPath`] when `path` has no parent or no
    /// usable file name, [`StoreError::Permission`] when a secure temporary
    /// file or its final permissions cannot be set, and [`StoreError::Io`]
    /// when writing, syncing or renaming fails. Non-Unix platforms return
    /// [`StoreError::Permission`] because Unix modes are required.
    pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
        #[cfg(not(unix))]
        {
            let _ = (path, bytes);
            return Err(StoreError::Permission(
                "atomic secure writes require Unix file modes (0o600)".to_owned(),
            ));
        }

        #[cfg(unix)]
        {
            let parent = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
                .ok_or_else(|| {
                    StoreError::InvalidPath(format!(
                        "cannot write {} atomically: no parent directory",
                        path.display()
                    ))
                })?;
            let file_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| {
                    StoreError::InvalidPath(format!(
                        "cannot write {} atomically: invalid file name",
                        path.display()
                    ))
                })?;

            Self::ensure_secure_dir(parent)?;

            let mut last_collision = None;
            for _ in 0..MAX_TEMP_ATTEMPTS {
                let nonce = TEMP_NONCE.fetch_add(1, Ordering::Relaxed);
                let temp_path =
                    parent.join(format!(".{file_name}.{}-{nonce}.tmp", std::process::id()));

                let mut options = OpenOptions::new();
                options.write(true).create_new(true).mode(0o600);
                let mut file = match options.open(&temp_path) {
                    Ok(file) => file,
                    Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                        last_collision = Some(err);
                        continue;
                    }
                    Err(err) => {
                        return Err(StoreError::Permission(format!(
                            "cannot create secure temporary file {}: {err}",
                            temp_path.display()
                        )));
                    }
                };

                // Every early return from here removes the temporary file.
                let mut guard = TempFileGuard::new(temp_path);

                file.write_all(bytes).map_err(|err| {
                    StoreError::Io(format!(
                        "cannot write secure temporary file {}: {err}",
                        guard.path.display()
                    ))
                })?;
                file.sync_all().map_err(|err| {
                    StoreError::Io(format!(
                        "cannot sync secure temporary file {}: {err}",
                        guard.path.display()
                    ))
                })?;
                drop(file);

                fs::rename(&guard.path, path).map_err(|err| {
                    StoreError::Io(format!(
                        "cannot atomically replace {}: {err}",
                        path.display()
                    ))
                })?;
                guard.disarm();

                // Rename inherits a pre-existing destination's mode, which
                // may be too permissive; enforce the documented guarantee.
                fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|err| {
                    StoreError::Permission(format!(
                        "cannot secure permissions of {}: {err}",
                        path.display()
                    ))
                })?;

                return Ok(());
            }

            let detail = last_collision.map_or_else(
                || "no unique temporary name".to_owned(),
                |err| err.to_string(),
            );
            Err(StoreError::Permission(format!(
                "cannot create a unique secure temporary file in {}: {detail}",
                parent.display()
            )))
        }
    }
}

/// Removes the temporary file unless the write has been committed.
#[cfg(unix)]
struct TempFileGuard {
    path: PathBuf,
    armed: bool,
}

#[cfg(unix)]
impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

#[cfg(unix)]
impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    static TEST_NONCE: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .ok()
                .map_or(0, |duration| duration.as_nanos());
            let nonce = TEST_NONCE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "rclone-secure-file-{}-{nanos}-{nonce}",
                std::process::id()
            ));
            assert!(
                fs::create_dir_all(&path).is_ok(),
                "cannot create a unique test directory"
            );
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn mode(path: &Path) -> u32 {
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(err) => panic!("cannot stat {}: {err}", path.display()),
        };
        metadata.permissions().mode() & 0o7777
    }

    fn read(path: &Path) -> Vec<u8> {
        match fs::read(path) {
            Ok(bytes) => bytes,
            Err(err) => panic!("cannot read {}: {err}", path.display()),
        }
    }

    fn entries(dir: &Path) -> Vec<String> {
        let read_dir = match fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(err) => panic!("cannot list {}: {err}", dir.display()),
        };
        let mut names = Vec::new();
        for entry in read_dir {
            match entry {
                Ok(entry) => match entry.file_name().into_string() {
                    Ok(name) => names.push(name),
                    Err(name) => panic!("non-UTF-8 directory entry: {}", name.to_string_lossy()),
                },
                Err(err) => panic!("cannot read directory entry: {err}"),
            }
        }
        names.sort();
        names
    }

    #[test]
    fn writes_atomically_with_secure_modes_and_no_temp_file() {
        let temp = TempDir::new();
        let first_level = temp.path().join("layer1");
        let parent = first_level.join("layer2");
        let file = parent.join("prefs.json");

        match SecureFileCreator::write_atomic(&file, br#"{"theme":"dark"}"#) {
            Ok(()) => {}
            Err(error) => panic!("write_atomic must create missing parent directories: {error}"),
        }

        assert_eq!(read(&file), br#"{"theme":"dark"}"#.to_vec());
        assert_eq!(mode(&file), 0o600);
        assert_eq!(mode(&first_level), 0o700);
        assert_eq!(mode(&parent), 0o700);
        assert_eq!(entries(temp.path()), vec!["layer1".to_owned()]);
        assert_eq!(entries(&parent), vec!["prefs.json".to_owned()]);
    }

    #[test]
    fn replaces_existing_file_without_leftovers_and_tightens_mode() {
        let temp = TempDir::new();
        let file = temp.path().join("prefs.json");

        match SecureFileCreator::write_atomic(&file, b"a longer previous payload") {
            Ok(()) => {}
            Err(error) => panic!("initial write must succeed: {error}"),
        }
        match fs::set_permissions(&file, fs::Permissions::from_mode(0o644)) {
            Ok(()) => {}
            Err(err) => panic!("cannot widen test permissions: {err}"),
        }

        match SecureFileCreator::write_atomic(&file, b"new") {
            Ok(()) => {}
            Err(error) => panic!("replacement write must succeed: {error}"),
        }

        assert_eq!(read(&file), b"new".to_vec());
        assert_eq!(mode(&file), 0o600);
        assert_eq!(entries(temp.path()), vec!["prefs.json".to_owned()]);
    }

    #[test]
    fn failed_replace_preserves_previous_destination_and_removes_temp() {
        let temp = TempDir::new();
        let destination = temp.path().join("occupied");
        match fs::create_dir(&destination) {
            Ok(()) => {}
            Err(err) => panic!("cannot create destination directory: {err}"),
        }
        let kept = destination.join("keep.txt");
        match SecureFileCreator::write_atomic(&kept, b"unchanged") {
            Ok(()) => {}
            Err(error) => panic!("initial write must succeed: {error}"),
        }

        match SecureFileCreator::write_atomic(&destination, b"overwrite") {
            Ok(()) => panic!("renaming a file over a directory must fail"),
            Err(StoreError::Io(_)) => {}
            Err(error) => panic!("Io variant required after failed rename: {error}"),
        }

        assert!(destination.is_dir(), "destination directory must survive");
        assert_eq!(read(&kept), b"unchanged".to_vec());
        assert_eq!(entries(temp.path()), vec!["occupied".to_owned()]);
        assert_eq!(entries(&destination), vec!["keep.txt".to_owned()]);
    }

    #[test]
    fn rejects_paths_without_parent() {
        match SecureFileCreator::write_atomic(Path::new("bare-name"), b"x") {
            Ok(()) => panic!("a path without a parent must be rejected"),
            Err(StoreError::InvalidPath(_)) => {}
            Err(error) => panic!("InvalidPath variant required: {error}"),
        }
    }
}

#[cfg(all(test, not(unix)))]
mod tests {
    use super::*;

    #[test]
    fn unsupported_platform_reports_permission_error() {
        match SecureFileCreator::ensure_secure_dir(Path::new("dir")) {
            Ok(()) => panic!("non-Unix directory creation must be rejected"),
            Err(StoreError::Permission(_)) => {}
            Err(error) => panic!("Permission variant required: {error}"),
        }
        match SecureFileCreator::write_atomic(Path::new("dir/file"), b"x") {
            Ok(()) => panic!("non-Unix atomic writes must be rejected"),
            Err(StoreError::Permission(_)) => {}
            Err(error) => panic!("Permission variant required: {error}"),
        }
    }
}
