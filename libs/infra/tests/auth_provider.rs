#![cfg(unix)]
//! Contract tests for the filesystem-backed [`AuthProvider`] adapter.
//!
//! These are the GREEN assertions after the provider implementation: the
//! credential, permission and path-containment logic described below is live.

use std::error::Error;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rclone_domain::{AuthError, AuthProvider, AuthSession, BindMode, CredentialRef};
use rclone_infra::FileAuthProvider;

/// Unique temporary directory removed on every exit path.
struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new() -> Result<Self, Box<dyn Error>> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        for attempt in 0..64_u32 {
            let path = std::env::temp_dir().join(format!(
                "rclone-auth-provider-{}-{nanos}-{attempt}",
                std::process::id()
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(err) => return Err(Box::new(err)),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "no unused temporary directory name available",
        )
        .into())
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _cleanup = std::fs::remove_dir_all(&self.path);
    }
}

/// Writes the same credential bytes with the mode the test requires.
fn write_secret(path: &Path, mode: u32) -> Result<(), Box<dyn Error>> {
    std::fs::write(path, b"secret")?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
    Ok(())
}

/// Creates the credential root inside the temporary directory.
fn provider_root(dir: &TestDir) -> Result<PathBuf, Box<dyn Error>> {
    let root = dir.path.join("root");
    std::fs::create_dir(&root)?;
    Ok(root)
}

fn session(reference: &CredentialRef) -> AuthSession {
    AuthSession::new(
        "localhost:5572",
        "u",
        reference.clone(),
        0,
        None,
        BindMode::AuthenticatedLoopback,
    )
}

#[test]
fn auth_provider_verify_accepts_correct_bytes() -> Result<(), Box<dyn Error>> {
    let dir = TestDir::new()?;
    let root = provider_root(&dir)?;
    write_secret(&root.join("secret.txt"), 0o600)?;
    let reference = CredentialRef::new("secret.txt");
    let session = session(&reference);
    let provider = FileAuthProvider::new(root);

    // UFCS forces trait dispatch rather than any inherent method.
    assert_eq!(
        AuthProvider::verify(&provider, &session, b"secret"),
        Ok(true)
    );
    Ok(())
}

#[test]
fn auth_provider_verify_rejects_wrong_bytes() -> Result<(), Box<dyn Error>> {
    let dir = TestDir::new()?;
    let root = provider_root(&dir)?;
    write_secret(&root.join("secret.txt"), 0o600)?;
    let reference = CredentialRef::new("secret.txt");
    let session = session(&reference);
    let provider = FileAuthProvider::new(root);

    assert_eq!(
        AuthProvider::verify(&provider, &session, b"wrong"),
        Ok(false)
    );
    Ok(())
}

#[test]
fn auth_provider_resolve_returns_secret_bytes() -> Result<(), Box<dyn Error>> {
    let dir = TestDir::new()?;
    let root = provider_root(&dir)?;
    write_secret(&root.join("secret.txt"), 0o600)?;
    let reference = CredentialRef::new("secret.txt");
    let provider = FileAuthProvider::new(root);

    assert_eq!(
        AuthProvider::resolve(&provider, &reference),
        Ok(b"secret".to_vec())
    );
    Ok(())
}

#[test]
fn auth_provider_rejects_world_readable_credential_file() -> Result<(), Box<dyn Error>> {
    let dir = TestDir::new()?;
    let root = provider_root(&dir)?;
    write_secret(&root.join("secret.txt"), 0o644)?;
    let reference = CredentialRef::new("secret.txt");
    let provider = FileAuthProvider::new(root);

    assert_eq!(
        AuthProvider::resolve(&provider, &reference),
        Err(AuthError::Permission)
    );
    Ok(())
}

#[test]
fn auth_provider_rejects_parent_directory_traversal() -> Result<(), Box<dyn Error>> {
    let dir = TestDir::new()?;
    let root = provider_root(&dir)?;
    write_secret(&dir.path.join("outside.txt"), 0o600)?;
    let reference = CredentialRef::new("../outside.txt");
    let provider = FileAuthProvider::new(root);

    assert_eq!(
        AuthProvider::resolve(&provider, &reference),
        Err(AuthError::InvalidReference)
    );
    Ok(())
}
