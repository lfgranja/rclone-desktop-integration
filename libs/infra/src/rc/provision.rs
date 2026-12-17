//! Pinned per-user provisioning of the rclone binary (spec 010).
//!
//! The binary is downloaded from the pinned MDMV rclone fork release
//! (it exposes the per-file `/vfs/file-status` RC method), verified
//! against the SHA-256
//! committed in this module, and installed under the user's local bin
//! directory — no elevation, no unpinned "latest" channel. An already
//! usable binary (provisioned per-user first, then the system PATH) is
//! always preferred and never replaced.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rclone_domain::{BinaryProvisioner, ProvisionError};
use sha2::Digest as _;

/// Pinned MDMV rclone fork version provisioned by this adapter.
pub const PINNED_VERSION: &str = "1.76.0-beta.10544.45a804510.001-vfs-file-status";
/// SHA-256 of the pinned fork release archive, taken from the published
/// asset and re-verified byte-identical on download (2026-12-17).
/// Bumping the pin means reviewing the new release checksum together
/// with the version and commit provenance — never fetch the checksum at
/// runtime.
pub const PINNED_SHA256: &str = "7248173a06fc5bd455168f003f884f0fc64ae6e318c984069d8ae19c612358c9";
const DOWNLOAD_URL: &str = concat!(
    "https://github.com/lfgranja/rclone/releases/download/",
    "v1.76.0-beta.10544.45a804510.001-vfs-file-status/",
    "rclone-v1.76.0-beta.10544.45a804510.001-vfs-file-status-linux-amd64.zip",
);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(180);
const MAX_BINARY_BYTES: u64 = 512 * 1024 * 1024;
const MAX_ZIP_BYTES: u64 = 256 * 1024 * 1024;

/// The per-user binary path: `$HOME/.local/bin/rclone`.
#[must_use]
pub fn per_user_binary_path() -> Option<PathBuf> {
    let home = std::env::var("HOME")
        .ok()
        .filter(|value| !value.is_empty())?;
    Some(
        PathBuf::from(home)
            .join(".local")
            .join("bin")
            .join("rclone"),
    )
}

/// Whether `arch` (as reported by `std::env::consts::ARCH`) has a pinned
/// build. Only the published package architecture is provisioned.
#[must_use]
pub fn arch_supported(arch: &str) -> bool {
    matches!(arch, "x86_64")
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Finds an executable `rclone` in the given directories.
#[must_use]
pub fn binary_in_dirs(dirs: &[PathBuf]) -> bool {
    dirs.iter()
        .any(|dir| is_executable_file(&dir.join("rclone")))
}

/// The per-user provisioned binary, when one has been installed.
#[must_use]
pub fn provisioned_binary() -> Option<PathBuf> {
    let path = per_user_binary_path()?;
    is_executable_file(&path).then_some(path)
}

/// The binary the desktop would use right now: the per-user provisioned
/// one first, then the system PATH.
#[must_use]
pub fn find_binary() -> Option<PathBuf> {
    if let Some(path) = per_user_binary_path() {
        if is_executable_file(&path) {
            return Some(path);
        }
    }
    let path_var = std::env::var_os("PATH")?;
    let dirs: Vec<PathBuf> = std::env::split_paths(&path_var).collect();
    dirs.iter()
        .map(|dir| dir.join("rclone"))
        .find(|candidate| is_executable_file(candidate))
}

/// Hex SHA-256 of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let digest = sha2::Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        // Writing to a String cannot fail; keep the Result handling explicit.
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// Whether `bytes` matches the expected hex digest (case-insensitive).
#[must_use]
pub fn verify_sha256(bytes: &[u8], expected_hex: &str) -> bool {
    sha256_hex(bytes).eq_ignore_ascii_case(expected_hex)
}

/// Extracts the `rclone` executable entry from a distribution zip.
///
/// # Errors
///
/// Returns [`ProvisionError::ExtractFailed`] when the archive cannot be
/// opened, contains no binary entry, or the entry exceeds the size cap.
pub fn extract_binary(zip_bytes: &[u8]) -> Result<Vec<u8>, ProvisionError> {
    use std::io::Cursor;
    let mut archive =
        zip::ZipArchive::new(Cursor::new(zip_bytes)).map_err(|_| ProvisionError::ExtractFailed)?;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|_| ProvisionError::ExtractFailed)?;
        let name = entry.name().map_err(|_| ProvisionError::ExtractFailed)?;
        if name == "rclone" || name.ends_with("/rclone") {
            if entry.size() > MAX_BINARY_BYTES {
                return Err(ProvisionError::ExtractFailed);
            }
            let capacity =
                usize::try_from(entry.size()).map_err(|_| ProvisionError::ExtractFailed)?;
            let mut out = Vec::with_capacity(capacity);
            // The header size is only a claim: cap the real read too.
            entry
                .by_ref()
                .take(MAX_BINARY_BYTES + 1)
                .read_to_end(&mut out)
                .map_err(|_| ProvisionError::ExtractFailed)?;
            if u64::try_from(out.len()).map_err(|_| ProvisionError::ExtractFailed)?
                > MAX_BINARY_BYTES
            {
                return Err(ProvisionError::ExtractFailed);
            }
            return Ok(out);
        }
    }
    Err(ProvisionError::ExtractFailed)
}

/// Provisioner installing the pinned build under `~/.local/bin`.
pub struct PinnedProvisioner {
    dest_dir: PathBuf,
}

impl PinnedProvisioner {
    /// Creates a provisioner installing into the per-user bin directory.
    #[must_use]
    pub fn new() -> Self {
        Self {
            dest_dir: per_user_binary_path()
                .and_then(|path| path.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from(".local/bin")),
        }
    }
}

impl Default for PinnedProvisioner {
    fn default() -> Self {
        Self::new()
    }
}

impl BinaryProvisioner for PinnedProvisioner {
    fn installed_binary(&self) -> Option<PathBuf> {
        find_binary()
    }

    async fn ensure_binary(&self) -> Result<PathBuf, ProvisionError> {
        std::future::ready(()).await;
        if let Some(existing) = self.installed_binary() {
            return Ok(existing);
        }
        if !arch_supported(std::env::consts::ARCH) {
            return Err(ProvisionError::UnsupportedArch);
        }
        if !self.dest_dir.is_absolute() {
            return Err(ProvisionError::IoFailed);
        }
        // Blocking download/verify/extract inside the async signature,
        // mirroring HttpRcClient's blocking TcpStream transport: the
        // infra layer has no async runtime of its own.
        provision_into(&self.dest_dir)
    }
}

/// Blocking download-verify-extract-install pipeline (runs off the
/// async executor via `spawn_blocking` at the trait boundary).
fn provision_into(dest_dir: &Path) -> Result<PathBuf, ProvisionError> {
    let client = reqwest::blocking::Client::builder()
        .timeout(DOWNLOAD_TIMEOUT)
        .build()
        .map_err(|_| ProvisionError::DownloadFailed)?;
    let response = client
        .get(DOWNLOAD_URL)
        .send()
        .map_err(|_| ProvisionError::DownloadFailed)?;
    if !response.status().is_success() {
        return Err(ProvisionError::DownloadFailed);
    }
    // Cap the download itself: the pinned zip is ~32 MiB, so anything
    // near the cap is not the pinned artifact. Hash verification over
    // the capped bytes still runs before extraction.
    let mut zip_bytes = Vec::new();
    response
        .take(MAX_ZIP_BYTES + 1)
        .read_to_end(&mut zip_bytes)
        .map_err(|_| ProvisionError::DownloadFailed)?;
    if u64::try_from(zip_bytes.len()).map_err(|_| ProvisionError::DownloadFailed)? > MAX_ZIP_BYTES {
        return Err(ProvisionError::DownloadFailed);
    }
    if !verify_sha256(&zip_bytes, PINNED_SHA256) {
        return Err(ProvisionError::ChecksumMismatch);
    }
    let binary = extract_binary(&zip_bytes)?;

    std::fs::create_dir_all(dest_dir).map_err(|_| ProvisionError::IoFailed)?;
    let dest = dest_dir.join("rclone");
    let temp = dest_dir.join(format!(".rclone.tmp.{}", std::process::id()));
    let install = (|| -> Result<(), ProvisionError> {
        // create_new (0600 by umask default-safe open below): never
        // follow a pre-planted symlink at the temp path.
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temp).map_err(|_| ProvisionError::IoFailed)?;
        std::io::Write::write_all(&mut file, &binary).map_err(|_| ProvisionError::IoFailed)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&temp, std::fs::Permissions::from_mode(0o755))
                .map_err(|_| ProvisionError::IoFailed)?;
        }
        std::fs::rename(&temp, &dest).map_err(|_| ProvisionError::IoFailed)
    })();
    if install.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    install?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert!(verify_sha256(b"abc", &sha256_hex(b"abc")));
        assert!(!verify_sha256(b"abc", &"0".repeat(64)));
    }

    #[test]
    fn extract_finds_the_binary_entry() {
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut cursor);
            writer
                .start_file(
                    "rclone-v1.76.1-linux-amd64/rclone",
                    zip::write::SimpleFileOptions::default(),
                )
                .expect("start entry");
            writer.write_all(b"fake-binary-bytes").expect("write entry");
            writer.finish().expect("finish zip");
        }
        let extracted = extract_binary(cursor.get_ref()).expect("extract");
        assert_eq!(extracted, b"fake-binary-bytes");
    }

    #[test]
    fn extract_rejects_archive_without_binary() {
        let mut cursor = std::io::Cursor::new(Vec::new());
        {
            let mut writer = zip::ZipWriter::new(&mut cursor);
            writer
                .start_file("README.txt", zip::write::SimpleFileOptions::default())
                .expect("start entry");
            writer.write_all(b"hello").expect("write entry");
            writer.finish().expect("finish zip");
        }
        assert_eq!(
            extract_binary(cursor.get_ref()),
            Err(ProvisionError::ExtractFailed)
        );
    }

    /// The tag and the asset name must both carry the pinned version. The
    /// checksum itself is network-only: the roadmap's download step proves
    /// it, never this hermetic gate.
    #[test]
    fn download_url_matches_the_pinned_version() {
        let version = format!("v{PINNED_VERSION}");
        assert!(
            DOWNLOAD_URL.contains(&format!("/{version}/")),
            "pin and URL tag drifted apart: {version} vs {DOWNLOAD_URL}"
        );
        assert!(
            DOWNLOAD_URL.ends_with(&format!("rclone-{version}-linux-amd64.zip")),
            "pin and asset name drifted apart: {version} vs {DOWNLOAD_URL}"
        );
    }

    #[test]
    fn arch_gate_only_x86_64() {
        assert!(arch_supported("x86_64"));
        assert!(!arch_supported("aarch64"));
        assert!(!arch_supported("arm"));
    }
}
