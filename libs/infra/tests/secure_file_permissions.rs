//! Permission and filesystem-boundary invariants for local preference storage.
//!
//! Only the public `rclone_infra` surface is exercised: `SecureFileCreator`
//! for atomic, restrictive writes and `PathValidator` for root containment.
//! Every temporary directory comes from `tempfile::tempdir()`, so cleanup is
//! automatic even when an assertion panics. Unix mode bits are asserted only
//! on Unix, where the production code provides the `0o600`/`0o700` guarantees.

#[cfg(any(unix, windows))]
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use rclone_infra::SecureFileCreator;
use rclone_infra::{PathValidator, StoreError};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Unwraps a setup result with a deterministic, informative panic.
fn must<T>(result: std::io::Result<T>) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("temporary filesystem setup failed: {error}"),
    }
}

fn validator(root: &Path) -> PathValidator {
    PathValidator::new(&[root.to_path_buf()])
}

/// Asserts a rejection carries no path or secret fragment from the caller.
fn assert_invalid_without_leak(result: &Result<PathBuf, StoreError>, forbidden: &[&str]) {
    match result {
        Err(StoreError::InvalidPath(message)) => {
            for fragment in forbidden {
                assert!(
                    !message.contains(*fragment),
                    "validation error leaked {fragment}: {message}"
                );
            }
        }
        _ => panic!("expected InvalidPath"),
    }
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    let metadata = must(fs::metadata(path));
    metadata.permissions().mode() & 0o7777
}

#[cfg(unix)]
fn read(path: &Path) -> Vec<u8> {
    must(fs::read(path))
}

#[cfg(unix)]
fn entries(dir: &Path) -> Vec<String> {
    let read_dir = must(fs::read_dir(dir));
    let mut names = Vec::new();
    for entry in read_dir {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => panic!("cannot read directory entry: {error}"),
        };
        match entry.file_name().into_string() {
            Ok(name) => names.push(name),
            Err(name) => panic!("non-UTF-8 directory entry: {}", name.to_string_lossy()),
        }
    }
    names.sort();
    names
}

#[cfg(unix)]
fn assert_no_temp_residue(dir: &Path) {
    for name in entries(dir) {
        assert!(
            !std::path::Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("tmp")),
            "residual temporary file: {name}"
        );
        assert!(
            !name.starts_with('.'),
            "residual hidden temporary file: {name}"
        );
    }
}

#[cfg(unix)]
#[test]
fn atomic_write_yields_0600_file_and_0700_parents_without_temp_residue() {
    let dir = must(tempfile::tempdir());
    let layer1 = dir.path().join("layer1");
    let parent = layer1.join("layer2");
    let file = parent.join("preferences.json");

    match SecureFileCreator::write_atomic(&file, br#"{"theme":"dark"}"#) {
        Ok(()) => {}
        Err(error) => panic!("write_atomic must create missing parents: {error}"),
    }

    assert_eq!(read(&file), br#"{"theme":"dark"}"#.to_vec());
    assert_eq!(mode(&file), 0o600);
    assert_eq!(mode(&layer1), 0o700);
    assert_eq!(mode(&parent), 0o700);
    assert_eq!(entries(&layer1), vec!["layer2".to_owned()]);
    assert_eq!(entries(&parent), vec!["preferences.json".to_owned()]);
    assert_no_temp_residue(&layer1);
    assert_no_temp_residue(&parent);
}

#[cfg(unix)]
#[test]
fn ensure_secure_dir_creates_nested_directories_with_0700() {
    let dir = must(tempfile::tempdir());
    let first = dir.path().join("a");
    let second = first.join("b");
    let nested = second.join("c");

    match SecureFileCreator::ensure_secure_dir(&nested) {
        Ok(()) => {}
        Err(error) => panic!("ensure_secure_dir must create missing parents: {error}"),
    }

    assert_eq!(mode(&first), 0o700);
    assert_eq!(mode(&second), 0o700);
    assert_eq!(mode(&nested), 0o700);
}

#[cfg(unix)]
#[test]
fn atomic_replace_tightens_0644_file_to_0600_without_temp_residue() {
    let dir = must(tempfile::tempdir());
    let file = dir.path().join("preferences.json");

    match SecureFileCreator::write_atomic(&file, b"previous payload") {
        Ok(()) => {}
        Err(error) => panic!("initial write must succeed: {error}"),
    }
    must(fs::set_permissions(
        &file,
        fs::Permissions::from_mode(0o644),
    ));
    assert_eq!(mode(&file), 0o644);

    match SecureFileCreator::write_atomic(&file, b"new") {
        Ok(()) => {}
        Err(error) => panic!("replacement write must succeed: {error}"),
    }

    assert_eq!(read(&file), b"new".to_vec());
    assert_eq!(mode(&file), 0o600);
    assert_eq!(entries(dir.path()), vec!["preferences.json".to_owned()]);
    assert_no_temp_residue(dir.path());
}

#[cfg(unix)]
#[test]
fn failed_replace_preserves_destination_and_removes_temp_file() {
    let dir = must(tempfile::tempdir());
    let destination = dir.path().join("occupied");
    must(fs::create_dir(&destination));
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
    assert_eq!(mode(&kept), 0o600);
    assert_eq!(entries(dir.path()), vec!["occupied".to_owned()]);
    assert_eq!(entries(&destination), vec!["keep.txt".to_owned()]);
    assert_no_temp_residue(dir.path());
    assert_no_temp_residue(&destination);
}

#[test]
fn traversal_escape_is_rejected_without_leaking_secret_path() {
    let dir = must(tempfile::tempdir());
    let root_label = dir.path().display().to_string();
    let attempted = dir
        .path()
        .join("nested")
        .join("..")
        .join("..")
        .join("top-secret-token");

    let result = validator(dir.path()).validate(&attempted);
    assert_invalid_without_leak(
        &result,
        &["top-secret-token", root_label.as_str(), "nested"],
    );
}

#[test]
fn absolute_path_outside_root_is_rejected_without_leaking_secret_path() {
    let dir = must(tempfile::tempdir());
    let outside = must(tempfile::tempdir());
    let outside_label = outside.path().display().to_string();
    let target = outside.path().join("outside-secret-token.json");

    let result = validator(dir.path()).validate(&target);
    assert_invalid_without_leak(&result, &["outside-secret-token", outside_label.as_str()]);
}

#[cfg(any(unix, windows))]
fn make_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)
    }
    #[cfg(windows)]
    {
        if target.is_dir() {
            std::os::windows::fs::symlink_dir(target, link)
        } else {
            std::os::windows::fs::symlink_file(target, link)
        }
    }
}

#[cfg(any(unix, windows))]
#[test]
fn relative_symlink_escape_is_rejected_without_leaking_secret_path() {
    let dir = must(tempfile::tempdir());
    let outside = must(tempfile::tempdir());
    let outside_label = outside.path().display().to_string();
    let target = outside.path().join("outside-secret.txt");
    must(fs::write(&target, b"public"));
    let link = dir.path().join("escape");
    must(make_symlink(&target, &link));

    let result = validator(dir.path()).validate(&link);
    assert_invalid_without_leak(&result, &["outside-secret", outside_label.as_str()]);
    let nested = validator(dir.path()).validate(&link.join("preferences.json"));
    assert_invalid_without_leak(&nested, &["outside-secret", outside_label.as_str()]);
}

#[cfg(any(unix, windows))]
#[test]
fn absolute_symlink_escape_is_rejected_without_leaking_secret_path() {
    let dir = must(tempfile::tempdir());
    let outside = must(tempfile::tempdir());
    let outside_label = outside.path().display().to_string();
    let link = dir.path().join("absolute-escape");
    must(make_symlink(outside.path(), &link));

    let result = validator(dir.path()).validate(&link.join("preferences.json"));
    assert_invalid_without_leak(&result, &[outside_label.as_str()]);
}
