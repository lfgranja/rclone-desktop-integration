//! Read-only classification of the credential precondition for first run.
//!
//! The desktop used to exit before any window existed when the credential
//! env var or file was missing/invalid, leaving the user with no diagnosis.
//! This module classifies *why* the precondition fails without ever
//! exposing credential bytes: callers and DTOs only see the closed
//! [`CredentialCheck`] code. Classification reuses the shipped
//! [`FileAuthProvider`] resolution (containment via `PathValidator`,
//! group/world rejection before reading), so the pre-flight verdict can
//! never disagree with the ready-path contract.

use std::path::Path;

use rclone_domain::{AuthError, AuthProvider, CredentialRef};

use super::FileAuthProvider;

/// Closed classification of the credential precondition.
///
/// Variants carry no payload: no path and no secret byte can leak through
/// this type into a DTO, a log line, or the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialCheck {
    /// Env var present, file contained, `0600`, UTF-8 `usuario:senha`
    /// with both sides non-empty and no trailing newline.
    Ok,
    /// `RCLONE_CREDENTIAL_ROOT` was not provided at all.
    EnvMissing,
    /// The credential file (or its root) could not be found or read.
    FileMissing,
    /// The joined path escapes the configured root or traverses an
    /// unsafe symlink, per `PathValidator`.
    UnsafePath,
    /// The file grants group or world access.
    PermissionTooOpen,
    /// The material is not valid UTF-8.
    NotUtf8,
    /// No `:` separator, or an empty username/password side.
    BadFormat,
    /// Material ends with a newline (the shipped contract does not trim,
    /// so an editor-added newline would become part of the password).
    TrailingNewline,
}

impl CredentialCheck {
    /// Stable machine code for the IPC boundary. Adding a variant here is
    /// a wire-format change: the frontend validator must learn it first.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::EnvMissing => "env_missing",
            Self::FileMissing => "file_missing",
            Self::UnsafePath => "unsafe_path",
            Self::PermissionTooOpen => "permission_too_open",
            Self::NotUtf8 => "not_utf8",
            Self::BadFormat => "bad_format",
            Self::TrailingNewline => "trailing_newline",
        }
    }
}

/// Classifies the credential precondition under `root` without exposing
/// any credential byte.
///
/// `root` is the value of `RCLONE_CREDENTIAL_ROOT`; `None` means the env
/// var itself is absent. Resolution goes through [`FileAuthProvider`]
/// with the shipped `rclone-rc` reference, so containment and permission
/// rules are identical to the ready path. Format classification (UTF-8,
/// trailing newline, `usuario:senha` shape) happens on the resolved
/// bytes inside this function only.
#[must_use]
pub fn diagnose_credential(root: Option<&Path>) -> CredentialCheck {
    let Some(root) = root else {
        return CredentialCheck::EnvMissing;
    };
    let provider = FileAuthProvider::new(root.to_path_buf());
    let reference = CredentialRef::new("rclone-rc");
    let material = match provider.resolve(&reference) {
        Ok(bytes) => bytes,
        Err(AuthError::InvalidReference) => return CredentialCheck::UnsafePath,
        Err(AuthError::Permission) => return CredentialCheck::PermissionTooOpen,
        Err(AuthError::Unavailable | AuthError::Unauthorized) => {
            return CredentialCheck::FileMissing;
        }
    };
    classify_credential_bytes(&material)
}

/// Classifies already-resolved credential bytes by the shipped format
/// contract (UTF-8 `usuario:senha`, both sides non-empty, no trailing
/// newline). Exported so the startup gate can classify the exact bytes
/// it is about to use — one read, one verdict, no TOCTOU seam between
/// diagnosis and use (ACR PR #596 rounds 1-2).
#[must_use]
pub fn classify_credential_bytes(material: &[u8]) -> CredentialCheck {
    let Ok(text) = std::str::from_utf8(material) else {
        return CredentialCheck::NotUtf8;
    };
    if text.ends_with('\n') {
        return CredentialCheck::TrailingNewline;
    }
    match text.split_once(':') {
        Some((user, password)) if !user.is_empty() && !password.is_empty() => CredentialCheck::Ok,
        _ => CredentialCheck::BadFormat,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    struct TempRoot {
        path: PathBuf,
    }

    impl TempRoot {
        fn new() -> Self {
            let unique = format!(
                "rclone-preflight-test-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_nanos())
            );
            let path = std::env::temp_dir().join(unique);
            fs::create_dir_all(&path).expect("create temp root");
            Self { path }
        }

        fn write_credential(&self, bytes: &[u8], mode: u32) {
            use std::os::unix::fs::PermissionsExt;
            let file = self.path.join("rclone-rc");
            fs::write(&file, bytes).expect("write credential fixture");
            fs::set_permissions(&file, fs::Permissions::from_mode(mode)).expect("set fixture mode");
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn missing_env_is_env_missing() {
        assert_eq!(diagnose_credential(None), CredentialCheck::EnvMissing);
    }

    #[test]
    fn missing_file_is_file_missing() {
        let root = TempRoot::new();
        assert_eq!(
            diagnose_credential(Some(&root.path)),
            CredentialCheck::FileMissing
        );
    }

    #[test]
    fn valid_0600_material_is_ok() {
        let root = TempRoot::new();
        root.write_credential(b"alice:s3cret", 0o600);
        assert_eq!(diagnose_credential(Some(&root.path)), CredentialCheck::Ok);
    }

    #[test]
    fn group_readable_file_is_permission_too_open() {
        let root = TempRoot::new();
        root.write_credential(b"alice:s3cret", 0o644);
        assert_eq!(
            diagnose_credential(Some(&root.path)),
            CredentialCheck::PermissionTooOpen
        );
    }

    #[test]
    fn trailing_newline_is_its_own_code() {
        let root = TempRoot::new();
        root.write_credential(b"alice:s3cret\n", 0o600);
        assert_eq!(
            diagnose_credential(Some(&root.path)),
            CredentialCheck::TrailingNewline
        );
    }

    #[test]
    fn malformed_material_is_bad_format() {
        for bytes in [&b"noseparator"[..], b":s3cret", b"alice:"] {
            let root = TempRoot::new();
            root.write_credential(bytes, 0o600);
            assert_eq!(
                diagnose_credential(Some(&root.path)),
                CredentialCheck::BadFormat,
                "bytes: {bytes:?}"
            );
        }
    }

    #[test]
    fn non_utf8_material_is_not_utf8() {
        let root = TempRoot::new();
        root.write_credential(&[0xff, 0xfe, b':', b'x'], 0o600);
        assert_eq!(
            diagnose_credential(Some(&root.path)),
            CredentialCheck::NotUtf8
        );
    }

    #[test]
    fn codes_are_stable_and_closed() {
        let codes = [
            CredentialCheck::Ok.code(),
            CredentialCheck::EnvMissing.code(),
            CredentialCheck::FileMissing.code(),
            CredentialCheck::UnsafePath.code(),
            CredentialCheck::PermissionTooOpen.code(),
            CredentialCheck::NotUtf8.code(),
            CredentialCheck::BadFormat.code(),
            CredentialCheck::TrailingNewline.code(),
        ];
        assert_eq!(
            codes,
            [
                "ok",
                "env_missing",
                "file_missing",
                "unsafe_path",
                "permission_too_open",
                "not_utf8",
                "bad_format",
                "trailing_newline"
            ]
        );
    }
}
