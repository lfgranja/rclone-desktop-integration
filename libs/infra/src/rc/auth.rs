//! Filesystem-backed [`AuthProvider`] adapter.
//!
//! Credential references are resolved relative to a configured root and are
//! accepted only when [`PathValidator`] confirms they stay inside it. Before
//! reading any bytes, the adapter rejects files whose mode grants group or
//! world access. Errors never carry a path or the secret itself.

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use rclone_domain::{verify_credentials, AuthError, AuthProvider, AuthSession, CredentialRef};

use crate::storage::PathValidator;

/// Resolves credential references relative to a configured root directory.
pub struct FileAuthProvider {
    root: PathBuf,
}

impl FileAuthProvider {
    /// Creates a provider for credential files under `root`.
    ///
    /// No filesystem access happens during construction.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Resolves a credential reference to a path inside the configured root.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::InvalidReference`] when the joined path escapes
    /// the root, traverses an unsafe symlink or cannot be inspected.
    fn credential_path(&self, reference: &CredentialRef) -> Result<PathBuf, AuthError> {
        let path = self.root.join(reference.path());
        PathValidator::new(std::slice::from_ref(&self.root))
            .validate(&path)
            .map_err(|_| AuthError::InvalidReference)
    }
}

impl AuthProvider for FileAuthProvider {
    /// Reads the credential bytes referenced by a session.
    ///
    /// # Errors
    ///
    /// Returns [`AuthError::InvalidReference`] for an unsafe path,
    /// [`AuthError::Permission`] when group or world bits are set, and
    /// [`AuthError::Unavailable`] when the file cannot be inspected or read.
    fn resolve(&self, reference: &CredentialRef) -> Result<Vec<u8>, AuthError> {
        let path = self.credential_path(reference)?;
        #[cfg(not(unix))]
        {
            let _ = path;
            return Err(AuthError::Permission);
        }
        #[cfg(unix)]
        {
            let metadata = std::fs::metadata(&path).map_err(|_| AuthError::Unavailable)?;
            if metadata.permissions().mode() & 0o077 != 0 {
                return Err(AuthError::Permission);
            }
            std::fs::read(&path).map_err(|_| AuthError::Unavailable)
        }
    }

    /// Checks a candidate against the credential material of a session.
    ///
    /// # Errors
    ///
    /// Propagates resolution failures; a mismatched candidate yields `Ok(false)`.
    fn verify(&self, session: &AuthSession, candidate: &[u8]) -> Result<bool, AuthError> {
        let expected = self.resolve(session.credential_ref())?;
        Ok(verify_credentials(candidate, &expected))
    }

    /// Ends an authenticated session.
    ///
    /// No session resources are held by this adapter.
    fn end(&self, session: &AuthSession) -> Result<(), AuthError> {
        let _ = session;
        Ok(())
    }
}
