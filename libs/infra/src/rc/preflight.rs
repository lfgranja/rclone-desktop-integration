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

/// Failures produced while generating a credential file (spec 010).
///
/// Variants carry no payload: no path and no secret byte can leak into a
/// DTO, a log line, or the UI through these errors.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CredentialWriteError {
    /// A credential file already exists at the destination; generation
    /// never overwrites it.
    #[error("credential file already exists")]
    AlreadyExists,
    /// The credential could not be generated or written.
    #[error("credential could not be written")]
    IoFailed,
}

/// The credential root the startup gate and the diagnostics panel agree
/// on (spec 010): `RCLONE_CREDENTIAL_ROOT` when set and non-empty,
/// otherwise the per-user default under `$HOME`. `None` only when
/// neither resolves (no HOME in the environment).
#[must_use]
pub fn effective_credential_root() -> Option<std::path::PathBuf> {
    if let Ok(value) = std::env::var("RCLONE_CREDENTIAL_ROOT") {
        if !value.is_empty() {
            return Some(std::path::PathBuf::from(value));
        }
    }
    let home = std::env::var("HOME")
        .ok()
        .filter(|value| !value.is_empty())?;
    Some(
        std::path::PathBuf::from(home)
            .join(".config")
            .join("rclone-desktop-integration"),
    )
}

/// Generates a fresh RC credential under `root` without ever overwriting
/// an existing file (spec 010).
///
/// The secret is generated in-process from the OS random source and only
/// ever written to disk: a `0600` temp file in a `0700` directory (created
/// only when absent; pre-existing directories are left untouched) is
/// hard-linked to `rclone-rc`, which fails instead of replacing when the
/// destination already exists. The written bytes are re-classified with
/// [`diagnose_credential`] before returning as a self-check.
///
/// # Errors
///
/// Returns [`CredentialWriteError::AlreadyExists`] when a credential file
/// already exists at the destination, and
/// [`CredentialWriteError::IoFailed`] for any other failure. Error
/// values never carry the generated secret or its path.
pub fn write_credential_no_clobber(
    root: &std::path::Path,
) -> Result<CredentialCheck, CredentialWriteError> {
    use std::io::Write as _;

    let dest = root.join("rclone-rc");
    if dest.symlink_metadata().is_ok() {
        return Err(CredentialWriteError::AlreadyExists);
    }
    if !root.exists() {
        std::fs::create_dir_all(root).map_err(|_| CredentialWriteError::IoFailed)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700))
                .map_err(|_| CredentialWriteError::IoFailed)?;
        }
    }

    let material = generate_credential_material()?;
    let temp = root.join(format!(".rclone-rc.tmp.{}", std::process::id()));
    let write_result = (|| -> Result<(), CredentialWriteError> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options
            .open(&temp)
            .map_err(|_| CredentialWriteError::IoFailed)?;
        file.write_all(material.as_bytes())
            .map_err(|_| CredentialWriteError::IoFailed)?;
        file.sync_all()
            .map_err(|_| CredentialWriteError::IoFailed)?;
        Ok(())
    })();
    if let Err(error) = write_result {
        let _ = std::fs::remove_file(&temp);
        return Err(error);
    }
    match std::fs::hard_link(&temp, &dest) {
        Ok(()) => {
            let _ = std::fs::remove_file(&temp);
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let _ = std::fs::remove_file(&temp);
            return Err(CredentialWriteError::AlreadyExists);
        }
        Err(_) => {
            let _ = std::fs::remove_file(&temp);
            return Err(CredentialWriteError::IoFailed);
        }
    }
    let check = diagnose_credential(Some(root));
    if check != CredentialCheck::Ok {
        let _ = std::fs::remove_file(&dest);
        return Err(CredentialWriteError::IoFailed);
    }
    Ok(check)
}

fn generate_credential_material() -> Result<String, CredentialWriteError> {
    #[cfg(not(unix))]
    {
        // No /dev/urandom and no portable RNG dependency in this crate yet:
        // credential generation stays Unix-only until a platform RNG lands.
        return Err(CredentialWriteError::IoFailed);
    }
    #[cfg(unix)]
    {
        use std::fmt::Write as _;
        use std::io::Read as _;
        let mut bytes = [0u8; 32];
        let mut file =
            std::fs::File::open("/dev/urandom").map_err(|_| CredentialWriteError::IoFailed)?;
        file.read_exact(&mut bytes)
            .map_err(|_| CredentialWriteError::IoFailed)?;
        let mut hex = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            write!(hex, "{byte:02x}").map_err(|_| CredentialWriteError::IoFailed)?;
        }
        Ok(format!("rclone-ui:{hex}"))
    }
}

#[cfg(test)]
mod tests {
    // Mode-dependent tests are Unix-only: on non-Unix `FileAuthProvider`
    // answers Permission by design (there are no mode bits to inspect).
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
            let file = self.path.join("rclone-rc");
            fs::write(&file, bytes).expect("write credential fixture");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&file, fs::Permissions::from_mode(mode))
                    .expect("set fixture mode");
            }
            #[cfg(not(unix))]
            let _ = mode;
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

    #[cfg(unix)]
    #[test]
    fn missing_file_is_file_missing() {
        let root = TempRoot::new();
        assert_eq!(
            diagnose_credential(Some(&root.path)),
            CredentialCheck::FileMissing
        );
    }

    #[cfg(unix)]
    #[test]
    fn valid_0600_material_is_ok() {
        let root = TempRoot::new();
        root.write_credential(b"alice:s3cret", 0o600);
        assert_eq!(diagnose_credential(Some(&root.path)), CredentialCheck::Ok);
    }

    #[cfg(unix)]
    #[test]
    fn group_readable_file_is_permission_too_open() {
        let root = TempRoot::new();
        root.write_credential(b"alice:s3cret", 0o644);
        assert_eq!(
            diagnose_credential(Some(&root.path)),
            CredentialCheck::PermissionTooOpen
        );
    }

    #[cfg(unix)]
    #[test]
    fn trailing_newline_is_its_own_code() {
        let root = TempRoot::new();
        root.write_credential(b"alice:s3cret\n", 0o600);
        assert_eq!(
            diagnose_credential(Some(&root.path)),
            CredentialCheck::TrailingNewline
        );
    }

    #[cfg(unix)]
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

    #[cfg(unix)]
    #[test]
    fn non_utf8_material_is_not_utf8() {
        let root = TempRoot::new();
        root.write_credential(&[0xff, 0xfe, b':', b'x'], 0o600);
        assert_eq!(
            diagnose_credential(Some(&root.path)),
            CredentialCheck::NotUtf8
        );
    }

    #[cfg(unix)]
    #[test]
    fn generated_credential_classifies_ok_and_is_0600_without_newline() {
        let root = TempRoot::new();
        let check = write_credential_no_clobber(&root.path).expect("write credential");
        assert_eq!(check, CredentialCheck::Ok);
        let file = root.path.join("rclone-rc");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&file).expect("metadata").permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let bytes = fs::read(&file).expect("read generated");
        assert!(!bytes.ends_with(b"\n"));
        assert_eq!(classify_credential_bytes(&bytes), CredentialCheck::Ok);
    }

    #[test]
    fn generation_never_overwrites_an_existing_file() {
        let root = TempRoot::new();
        root.write_credential(b"alice:original", 0o600);
        let result = write_credential_no_clobber(&root.path);
        assert_eq!(result, Err(CredentialWriteError::AlreadyExists));
        let after = fs::read(root.path.join("rclone-rc")).expect("read untouched");
        assert_eq!(after, b"alice:original");
    }

    #[cfg(unix)]
    #[test]
    fn generation_creates_root_with_0700_when_absent() {
        let parent = TempRoot::new();
        let nested = parent.path.join("deep").join("cred-root");
        let check = write_credential_no_clobber(&nested).expect("write nested");
        assert_eq!(check, CredentialCheck::Ok);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&nested)
                .expect("metadata")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o700);
        }
    }

    #[cfg(not(unix))]
    #[test]
    fn generation_is_unavailable_without_a_platform_rng() {
        let root = TempRoot::new();
        assert_eq!(
            write_credential_no_clobber(&root.path),
            Err(CredentialWriteError::IoFailed)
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
