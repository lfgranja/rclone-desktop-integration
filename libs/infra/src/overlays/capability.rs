//! Runtime detection of the overlay mechanisms actually installed.
//!
//! Capability is a property of the installation, not of a path: the panel must
//! promise only what exists. Detection is deliberately conservative and
//! filesystem-only (no process spawn, no Qt introspection): a mechanism counts
//! only when its plugin file is present in a plugin directory.

use std::path::PathBuf;

use rclone_domain::OverlayCapabilities;

/// Plugin file installed by the Dolphin overlay integration.
pub const DOLPHIN_OVERLAY_PLUGIN: &str = "rcloneoverlay.so";

/// Detects overlay capabilities from Qt plugin directories.
///
/// The Dolphin/KF6 overlay plugin lives at `<plugin dir>/kf6/overlayicon/`.
/// `percentage` stays false: overlay icons carry no numeric progress.
#[must_use]
pub fn detect_overlay_capabilities(qt_plugin_dirs: &[PathBuf]) -> OverlayCapabilities {
    let badge = qt_plugin_dirs.iter().any(|dir| {
        dir.join("kf6")
            .join("overlayicon")
            .join(DOLPHIN_OVERLAY_PLUGIN)
            .is_file()
    });
    OverlayCapabilities {
        badge,
        percentage: false,
    }
}

/// Candidate Qt plugin directories for this session, in lookup order.
///
/// `QT_PLUGIN_PATH` entries come first (the per-user install path on distros
/// that do not scan user directories by default), then the conventional
/// per-user location, then the common system locations. Non-existent entries
/// are harmless: detection only checks the plugin file inside them.
#[must_use]
pub fn qt_plugin_dirs_from_env() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path) = std::env::var_os("QT_PLUGIN_PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/qt6/plugins"));
    }
    dirs.extend([
        PathBuf::from("/usr/lib64/qt6/plugins"),
        PathBuf::from("/usr/lib/x86_64-linux-gnu/qt6/plugins"),
        PathBuf::from("/usr/lib/qt6/plugins"),
    ]);
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn plugin_dir(root: &std::path::Path) -> PathBuf {
        let dir = root.join("plugins");
        fs::create_dir_all(dir.join("kf6/overlayicon")).expect("fixture dirs");
        dir
    }

    #[test]
    fn detects_the_dolphin_plugin_in_any_given_directory() {
        let temp = tempfile::tempdir().expect("tempdir");
        let dir = plugin_dir(temp.path());
        assert!(!detect_overlay_capabilities(std::slice::from_ref(&dir)).badge);
        fs::write(
            dir.join("kf6/overlayicon").join(DOLPHIN_OVERLAY_PLUGIN),
            b"x",
        )
        .expect("fixture plugin");
        let capabilities = detect_overlay_capabilities(&[dir]);
        assert!(capabilities.badge);
        assert!(!capabilities.percentage, "overlay icons carry no progress");
    }

    #[test]
    fn ignores_foreign_or_missing_plugins() {
        let temp = tempfile::tempdir().expect("tempdir");
        let dir = plugin_dir(temp.path());
        fs::write(dir.join("kf6/overlayicon/other.so"), b"x").expect("fixture plugin");
        fs::create_dir(dir.join("kf6/overlayicon").join(DOLPHIN_OVERLAY_PLUGIN))
            .expect("a directory is not an installed plugin");
        assert!(!detect_overlay_capabilities(&[dir]).badge);
        assert!(
            !detect_overlay_capabilities(&[temp.path().join("absent")]).badge,
            "missing directories must never report support"
        );
    }

    #[test]
    fn empty_directory_list_reports_no_overlay() {
        let capabilities = detect_overlay_capabilities(&[]);
        assert!(!capabilities.badge);
        assert!(!capabilities.percentage);
    }
}
