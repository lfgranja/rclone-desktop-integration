use std::path::{Path, PathBuf};

use rclone_domain::{OverlayCapabilities, OverlaySupport};
use rclone_infra::{
    detect_overlay_capabilities, install_overlay_payload, install_python_overlay_payload,
    is_readable_file, payload_is_complete, probe_overlay_hosts, qt_plugin_dirs_from_env,
    uninstall_overlay, uninstall_python_overlay, HostProbe, OverlayInstallPaths, OverlayPayload,
    PythonOverlayInstallPaths, PythonOverlayPayload, OVERLAY_ICON_FILES, PYTHON_OVERLAY_EXTENSION,
};

use crate::dto::{OverlayHostAvailabilityDto, OverlaySupportDto};

/// Overlay adapters compiled into this binary.
///
/// None is compiled yet; detected shell integrations are added at runtime by
/// [`detected_overlay_adapters`], and when neither exists the panel honestly
/// reports the FR-007 limitation instead of inventing support.
pub const COMPILED_OVERLAY_ADAPTERS: &[OverlayCapabilities] = &[];

/// Overlay mechanisms detected among the given Qt plugin directories.
///
/// Detection is filesystem-only (see `rclone_infra::detect_overlay_capabilities`):
/// it reports a mechanism when its shell plugin is installed, not proof that
/// the shell loads it (e.g. Fedora requires `QT_PLUGIN_PATH` for per-user dirs).
#[must_use]
pub fn detected_overlay_adapters(qt_plugin_dirs: &[PathBuf]) -> Vec<OverlayCapabilities> {
    vec![detect_overlay_capabilities(qt_plugin_dirs)]
}

/// Aggregates the given adapters into the payload crossing the IPC boundary.
#[must_use]
pub fn overlay_support_impl(adapters: &[OverlayCapabilities]) -> OverlaySupportDto {
    OverlaySupportDto::from(OverlaySupport::from_capabilities(adapters))
}

/// Read-only IPC command reporting which overlay signals the panel may promise.
#[tauri::command]
#[must_use]
pub fn overlay_support() -> OverlaySupportDto {
    let mut adapters = COMPILED_OVERLAY_ADAPTERS.to_vec();
    adapters.extend(detected_overlay_adapters(&qt_plugin_dirs_from_env()));
    overlay_support_impl(&adapters)
}

/// Per-manager overlay availability with actionable reasons (read-only).
///
/// Detection is best-effort and filesystem-only: a missing entry means "not
/// found", never "absent".
#[tauri::command]
#[must_use]
pub fn overlay_availability() -> Vec<OverlayHostAvailabilityDto> {
    probe_overlay_hosts(&HostProbe::from_env())
        .into_iter()
        .map(OverlayHostAvailabilityDto::from)
        .collect()
}

/// Installs the per-user Dolphin overlay integration.
///
/// Reads the bundled payload from `RCLONE_OVERLAY_PAYLOAD_DIR` and the user
/// home from `HOME`, then copies only our files into the user's data dirs.
/// Returns the installed file paths (plain local paths, never secrets).
///
/// # Errors
///
/// Returns a fixed message when the payload or home is unavailable or the
/// copy fails.
#[tauri::command]
pub fn install_dolphin_overlay() -> Result<Vec<String>, String> {
    let env_override = std::env::var("RCLONE_OVERLAY_PAYLOAD_DIR").ok();
    let data_dirs = payload_search_dirs(
        std::env::var("XDG_DATA_HOME").ok().as_deref(),
        std::env::var("XDG_DATA_DIRS").ok().as_deref(),
        std::env::var("HOME").ok().as_deref(),
    );
    let payload_dir = resolve_payload_dir(env_override.as_deref(), &data_dirs)
        .ok_or_else(|| "overlay payload is not available".to_owned())?;
    // Qt scans `$HOME/.local/share/qt6/plugins` (and QT_PLUGIN_PATH); it does
    // not honour XDG_DATA_HOME, so this family keeps the home-based target
    // that capability detection also probes.
    let home = home_from_env()?;
    install_dolphin_overlay_impl(&payload_dir, &home)
}

/// Payload location a distribution subpackage (or a dev build) can populate.
pub const OVERLAY_PAYLOAD_DIR: &str = "rclone-desktop-integration/overlay-payload";

/// Builds the payload search order: `XDG_DATA_HOME` (or `~/.local/share`),
/// then `XDG_DATA_DIRS` (or the spec defaults). This is what lets both a
/// user-local install and a distribution subpackage under `/usr/share`
/// deliver the payload.
///
/// The XDG base-directory spec says relative and empty entries must be
/// ignored: an invalid `XDG_DATA_HOME` falls back to `~/.local/share`, and
/// when no valid `XDG_DATA_DIRS` entry remains the spec defaults apply.
#[must_use]
pub fn payload_search_dirs(
    xdg_data_home: Option<&str>,
    xdg_data_dirs: Option<&str>,
    home: Option<&str>,
) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let data_home = xdg_data_home
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    match data_home {
        Some(value) => dirs.push(value),
        None => {
            if let Some(home) = home.map(str::trim).filter(|value| !value.is_empty()) {
                dirs.push(PathBuf::from(home).join(".local/share"));
            }
        }
    }
    let mut data_dirs: Vec<PathBuf> = xdg_data_dirs
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map_or_else(Vec::new, |value| {
            std::env::split_paths(value)
                .filter(|path| !path.as_os_str().is_empty() && path.is_absolute())
                .collect()
        });
    if data_dirs.is_empty() {
        data_dirs.push(PathBuf::from("/usr/local/share"));
        data_dirs.push(PathBuf::from("/usr/share"));
    }
    dirs.extend(data_dirs);
    dirs
}

/// Resolves the per-user XDG data home used for installation targets.
///
/// `XDG_DATA_HOME` wins only when non-empty and absolute (the spec says
/// relative values must be ignored); otherwise `$HOME/.local/share` is used.
/// The shell integrations resolve their extension dirs through the same XDG
/// rules, so install targets must follow them.
#[must_use]
pub fn resolve_data_home(xdg_data_home: Option<&str>, home: &Path) -> PathBuf {
    xdg_data_home
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".local/share"))
}

/// Resolves the user home from the process environment.
///
/// # Errors
///
/// Returns a fixed message when `HOME` is unavailable.
fn home_from_env() -> Result<PathBuf, String> {
    std::env::var("HOME")
        .ok()
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| "home directory is not available".to_owned())
}

/// Resolves the XDG data home for the GTK/Python family.
///
/// An absolute `XDG_DATA_HOME` is sufficient on its own; `HOME` is only
/// consulted for the `$HOME/.local/share` fallback.
///
/// # Errors
///
/// Returns a fixed message when neither source is available.
fn data_home_from_env() -> Result<PathBuf, String> {
    let xdg = std::env::var("XDG_DATA_HOME").ok();
    match std::env::var("HOME")
        .ok()
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
    {
        Some(home) => Ok(resolve_data_home(xdg.as_deref(), &home)),
        None => xdg
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .ok_or_else(|| "home directory is not available".to_owned()),
    }
}

/// Resolves the overlay payload directory.
///
/// `RCLONE_OVERLAY_PAYLOAD_DIR` wins when non-empty and trimmed (an explicit
/// override is used verbatim; the installer validates the expected file names
/// and completeness, and trusts the plugin binary as user-owned code).
/// Otherwise the first absolute
/// `<data dir>/rclone-desktop-integration/overlay-payload` containing the
/// complete payload is used, so a partial user-local payload never shadows a
/// complete distribution one, and a missing payload keeps the fixed
/// unavailable error.
#[must_use]
pub fn resolve_payload_dir(env_override: Option<&str>, data_dirs: &[PathBuf]) -> Option<PathBuf> {
    if let Some(dir) = env_override
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Some(PathBuf::from(dir));
    }
    data_dirs
        .iter()
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(OVERLAY_PAYLOAD_DIR))
        .find(|candidate| payload_is_complete(candidate))
}

/// Testable command body for [`install_dolphin_overlay`].
///
/// # Errors
///
/// See [`install_dolphin_overlay`]. Failures carry only fixed strings.
pub fn install_dolphin_overlay_impl(
    payload_dir: &Path,
    home: &Path,
) -> Result<Vec<String>, String> {
    let payload = OverlayPayload::new(
        payload_dir.join(rclone_infra::DOLPHIN_OVERLAY_PLUGIN),
        OVERLAY_ICON_FILES
            .iter()
            .map(|name| payload_dir.join(name))
            .collect(),
    );
    let paths = OverlayInstallPaths::for_home(home);
    let installed = install_overlay_payload(&payload, &paths)
        .map_err(|_| "unable to install overlay integration".to_owned())?;
    Ok(installed
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}

/// Removes the per-user Dolphin overlay integration (only our files).
///
/// Returns how many files were removed. Foreign files in the same
/// directories are never touched.
///
/// # Errors
///
/// Returns a fixed message when the home is unavailable or a file cannot be
/// removed.
#[tauri::command]
pub fn remove_dolphin_overlay() -> Result<usize, String> {
    let home = home_from_env()?;
    remove_dolphin_overlay_impl(&home)
}

/// Testable command body for [`remove_dolphin_overlay`].
///
/// # Errors
///
/// See [`remove_dolphin_overlay`]. Failures carry only fixed strings.
pub fn remove_dolphin_overlay_impl(home: &Path) -> Result<usize, String> {
    let paths = OverlayInstallPaths::for_home(home);
    uninstall_overlay(&paths)
        .map(|removed| removed.len())
        .map_err(|_| "unable to remove overlay integration".to_owned())
}

/// Python overlay extension file name shipped with the app payload.
pub const PYTHON_OVERLAY_FILE: &str = PYTHON_OVERLAY_EXTENSION;

/// Installs the per-user Python overlay extension (Nautilus/Nemo/Caja).
///
/// Reads payload from the same overlay payload dir as Dolphin; installs the
/// extension script into all three per-user extension dirs and icons into the
/// hicolor theme. Caja runtime support is not claimed by this command.
///
/// # Errors
///
/// Returns a fixed message when payload/home is unavailable or copy fails.
#[tauri::command]
pub fn install_python_overlay() -> Result<Vec<String>, String> {
    let env_override = std::env::var("RCLONE_OVERLAY_PAYLOAD_DIR").ok();
    let data_dirs = payload_search_dirs(
        std::env::var("XDG_DATA_HOME").ok().as_deref(),
        std::env::var("XDG_DATA_DIRS").ok().as_deref(),
        std::env::var("HOME").ok().as_deref(),
    );
    let payload_dir = resolve_payload_dir_for_python(env_override.as_deref(), &data_dirs)
        .ok_or_else(|| "overlay payload is not available".to_owned())?;
    let data_home = data_home_from_env()?;
    install_python_overlay_impl(&payload_dir, &data_home)
}

/// Resolves a payload dir that contains the Python extension (and icons).
#[must_use]
pub fn resolve_payload_dir_for_python(
    env_override: Option<&str>,
    data_dirs: &[PathBuf],
) -> Option<PathBuf> {
    if let Some(dir) = env_override
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Some(PathBuf::from(dir));
    }
    data_dirs
        .iter()
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(OVERLAY_PAYLOAD_DIR))
        .find(|candidate| python_payload_is_complete(candidate))
}

/// True when the Python overlay payload is complete and readable.
#[must_use]
pub fn python_payload_is_complete(dir: &Path) -> bool {
    dir.is_dir()
        && is_readable_file(&dir.join(PYTHON_OVERLAY_FILE))
        && OVERLAY_ICON_FILES
            .iter()
            .all(|icon| is_readable_file(&dir.join(icon)))
}

/// Testable command body for [`install_python_overlay`].
///
/// # Errors
///
/// Returns a fixed message on failure.
pub fn install_python_overlay_impl(
    payload_dir: &Path,
    data_home: &Path,
) -> Result<Vec<String>, String> {
    let payload = PythonOverlayPayload::new(
        payload_dir.join(PYTHON_OVERLAY_FILE),
        OVERLAY_ICON_FILES
            .iter()
            .map(|name| payload_dir.join(name))
            .collect(),
    );
    let paths = PythonOverlayInstallPaths::for_data_home(data_home);
    let installed = install_python_overlay_payload(&payload, &paths)
        .map_err(|_| "unable to install python overlay integration".to_owned())?;
    Ok(installed
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}

/// Removes the per-user Python overlay extension and icons (only our files).
///
/// # Errors
///
/// Returns a fixed message when home is unavailable or removal fails.
#[tauri::command]
pub fn remove_python_overlay() -> Result<usize, String> {
    let data_home = data_home_from_env()?;
    remove_python_overlay_impl(&data_home)
}

/// Testable command body for [`remove_python_overlay`].
///
/// # Errors
///
/// Returns a fixed message on failure.
pub fn remove_python_overlay_impl(data_home: &Path) -> Result<usize, String> {
    let paths = PythonOverlayInstallPaths::for_data_home(data_home);
    uninstall_python_overlay(&paths)
        .map(|removed| removed.len())
        .map_err(|_| "unable to remove python overlay integration".to_owned())
}

/// True when the three per-user Python extension files are installed.
///
/// The six hicolor icons are deliberately excluded: they live in the same
/// directory as the Dolphin icons and are shared by both families, so a
/// Dolphin-only install would otherwise report the Python extension as
/// installed. The extension files are the only Python-specific artifacts.
#[must_use]
pub fn python_overlay_installed_impl(data_home: &Path) -> bool {
    let paths = PythonOverlayInstallPaths::for_data_home(data_home);
    paths
        .extension_dirs
        .iter()
        .all(|dir| dir.join(PYTHON_OVERLAY_FILE).is_file())
}

/// Read-only IPC command reporting whether the Python overlay is installed.
///
/// # Errors
///
/// Returns a fixed message when `HOME`/`XDG_DATA_HOME` cannot be resolved.
#[tauri::command]
pub fn python_overlay_installed() -> Result<bool, String> {
    let data_home = data_home_from_env()?;
    Ok(python_overlay_installed_impl(&data_home))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rclone_infra::DOLPHIN_OVERLAY_PLUGIN;

    fn complete_payload(dir: &Path) {
        std::fs::create_dir_all(dir).expect("payload dir");
        std::fs::write(dir.join(DOLPHIN_OVERLAY_PLUGIN), b"plugin").expect("plugin");
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(dir.join(icon), b"icon").expect("icon");
        }
    }

    #[test]
    fn no_adapter_means_unavailable() {
        let support = overlay_support_impl(&[]);
        assert!(!support.available);
        assert!(!support.badge);
        assert!(!support.percentage);
    }

    #[test]
    fn a_detected_badge_adapter_is_reported() {
        let support = overlay_support_impl(&[OverlayCapabilities {
            badge: true,
            percentage: false,
        }]);
        assert!(support.available);
        assert!(support.badge);
        assert!(!support.percentage);
    }

    #[test]
    fn payload_resolution_prefers_the_env_override_then_the_data_home() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let temp =
            std::env::temp_dir().join(format!("rclone-payload-{}-{nanos}", std::process::id()));
        let data_home = temp.join("data");
        let payload = data_home.join(OVERLAY_PAYLOAD_DIR);
        complete_payload(&payload);

        assert_eq!(
            resolve_payload_dir(Some("/opt/payload"), std::slice::from_ref(&data_home)),
            Some(PathBuf::from("/opt/payload")),
            "the explicit override wins verbatim"
        );
        assert_eq!(
            resolve_payload_dir(Some("  "), std::slice::from_ref(&data_home)),
            Some(payload.clone()),
            "a blank override is ignored"
        );
        assert_eq!(
            resolve_payload_dir(None, &[temp.clone(), data_home.clone()]),
            Some(payload),
            "the first existing data dir wins"
        );
        assert_eq!(
            resolve_payload_dir(None, std::slice::from_ref(&temp)),
            None,
            "a missing payload is not invented"
        );
        assert_eq!(resolve_payload_dir(None, &[]), None);

        assert_eq!(
            payload_search_dirs(Some("/custom"), Some("/a:/b"), Some("/home/u")),
            vec![
                PathBuf::from("/custom"),
                PathBuf::from("/a"),
                PathBuf::from("/b")
            ]
        );
        assert_eq!(
            payload_search_dirs(None, None, Some("/home/u")),
            vec![
                PathBuf::from("/home/u/.local/share"),
                PathBuf::from("/usr/local/share"),
                PathBuf::from("/usr/share")
            ],
            "distro installs land in XDG_DATA_DIRS"
        );
        assert_eq!(
            payload_search_dirs(Some("relative"), Some("/a::relative:/b"), Some("/home/u")),
            vec![
                PathBuf::from("/home/u/.local/share"),
                PathBuf::from("/a"),
                PathBuf::from("/b")
            ],
            "relative and empty XDG entries are ignored per spec"
        );
        assert_eq!(
            payload_search_dirs(None, Some("relative:"), None),
            vec![
                PathBuf::from("/usr/local/share"),
                PathBuf::from("/usr/share")
            ],
            "invalid XDG_DATA_DIRS falls back to the spec defaults"
        );
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn payload_resolution_skips_incomplete_candidates() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let temp =
            std::env::temp_dir().join(format!("rclone-payload-gap-{}-{nanos}", std::process::id()));
        let partial_root = temp.join("partial");
        let partial = partial_root.join(OVERLAY_PAYLOAD_DIR);
        std::fs::create_dir_all(&partial).expect("partial dir");
        std::fs::write(partial.join(DOLPHIN_OVERLAY_PLUGIN), b"plugin").expect("plugin only");

        let complete_root = temp.join("complete");
        let complete = complete_root.join(OVERLAY_PAYLOAD_DIR);
        complete_payload(&complete);

        assert_eq!(
            resolve_payload_dir(None, &[partial_root.clone(), complete_root.clone()]),
            Some(complete.clone()),
            "an incomplete user-local payload must not shadow a complete distro one"
        );
        assert_eq!(
            resolve_payload_dir(None, std::slice::from_ref(&partial_root)),
            None,
            "an incomplete payload alone is not accepted"
        );
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[cfg(unix)]
    #[test]
    fn payload_resolution_skips_unreadable_candidates() {
        use std::os::unix::fs::PermissionsExt;

        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let temp = std::env::temp_dir().join(format!(
            "rclone-payload-mode-{}-{nanos}",
            std::process::id()
        ));
        let unreadable_root = temp.join("unreadable");
        let unreadable = unreadable_root.join(OVERLAY_PAYLOAD_DIR);
        complete_payload(&unreadable);
        let plugin = unreadable.join(DOLPHIN_OVERLAY_PLUGIN);
        std::fs::set_permissions(&plugin, std::fs::Permissions::from_mode(0o000))
            .expect("remove read permission");
        if std::fs::File::open(&plugin).is_ok() {
            // Running as root (or with an ACL): unreadability cannot be
            // simulated here, and the project's trust model is the invoking
            // user, so skip instead of asserting a false negative.
            eprintln!("skipping unreadable-payload test: files stay readable as root/ACL");
            let _ = std::fs::remove_dir_all(&temp);
            return;
        }
        let readable_root = temp.join("readable");
        let readable = readable_root.join(OVERLAY_PAYLOAD_DIR);
        complete_payload(&readable);

        assert_eq!(
            resolve_payload_dir(None, &[unreadable_root, readable_root.clone()]),
            Some(readable.clone()),
            "an unreadable payload must not shadow a readable one"
        );
        assert_eq!(
            resolve_payload_dir(None, &[readable_root]),
            Some(readable),
            "the readable payload is still accepted"
        );
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn availability_reports_every_host_once() {
        let hosts = overlay_availability();
        assert_eq!(hosts.len(), 6);
        assert_eq!(hosts[0].host, "dolphin");
    }

    #[test]
    fn data_home_follows_the_xdg_rules() {
        let home = Path::new("/home/alice");
        assert_eq!(
            resolve_data_home(Some("/custom/data"), home),
            PathBuf::from("/custom/data")
        );
        // Relative and empty values are ignored per the XDG spec.
        assert_eq!(
            resolve_data_home(Some("relative/data"), home),
            home.join(".local/share")
        );
        assert_eq!(
            resolve_data_home(Some("  "), home),
            home.join(".local/share")
        );
        assert_eq!(resolve_data_home(None, home), home.join(".local/share"));
    }

    #[test]
    fn python_payload_rejects_an_unreadable_extension() {
        let root = std::env::temp_dir().join(format!(
            "rclone-python-readability-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(PYTHON_OVERLAY_FILE), b"# ext").unwrap();
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(root.join(icon), b"svg").unwrap();
        }
        assert!(python_payload_is_complete(&root));

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let ext = root.join(PYTHON_OVERLAY_FILE);
            std::fs::set_permissions(&ext, std::fs::Permissions::from_mode(0o000)).unwrap();
            // Root can still read; only assert the unreadable case as a user.
            let unreadable = std::fs::File::open(&ext).is_err();
            if unreadable {
                assert!(!python_payload_is_complete(&root));
            }
            std::fs::set_permissions(&ext, std::fs::Permissions::from_mode(0o644)).unwrap();
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn python_installed_reports_the_three_extension_files() {
        let root = std::env::temp_dir().join(format!(
            "rclone-python-installed-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let payload = root.join("payload");
        std::fs::create_dir_all(&payload).unwrap();
        std::fs::write(payload.join(PYTHON_OVERLAY_FILE), b"# ext").unwrap();
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(payload.join(icon), icon.as_bytes()).unwrap();
        }
        let data_home = root.join("custom-data");
        assert!(!python_overlay_installed_impl(&data_home));
        install_python_overlay_impl(&payload, &data_home).expect("install");
        assert!(python_overlay_installed_impl(&data_home));
        // A partial install is not advertised as installed.
        let nautilus = data_home.join("nautilus-python/extensions/rclone_overlay.py");
        std::fs::remove_file(&nautilus).unwrap();
        assert!(!python_overlay_installed_impl(&data_home));
        remove_python_overlay_impl(&data_home).expect("remove");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn python_installed_ignores_the_shared_icons() {
        let root = std::env::temp_dir().join(format!(
            "rclone-python-icons-only-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let data_home = root.join("data");
        let icon_dir = data_home.join("icons/hicolor/scalable/apps");
        std::fs::create_dir_all(&icon_dir).unwrap();
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(icon_dir.join(icon), b"svg").unwrap();
        }
        // Icons alone (Dolphin-only) are not a Python install.
        assert!(!python_overlay_installed_impl(&data_home));

        // After a real install, deleting the shared icons keeps the state.
        let payload = root.join("payload");
        std::fs::create_dir_all(&payload).unwrap();
        std::fs::write(payload.join(PYTHON_OVERLAY_FILE), b"# ext").unwrap();
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(payload.join(icon), icon.as_bytes()).unwrap();
        }
        install_python_overlay_impl(&payload, &data_home).expect("install");
        for icon in OVERLAY_ICON_FILES {
            std::fs::remove_file(icon_dir.join(icon)).unwrap();
        }
        assert!(python_overlay_installed_impl(&data_home));
        remove_python_overlay_impl(&data_home).expect("remove");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn python_install_lands_in_the_resolved_data_home() {
        let root = std::env::temp_dir().join(format!(
            "rclone-python-xdg-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let payload = root.join("payload");
        std::fs::create_dir_all(&payload).unwrap();
        std::fs::write(payload.join(PYTHON_OVERLAY_FILE), b"# ext").unwrap();
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(payload.join(icon), icon.as_bytes()).unwrap();
        }
        let data_home = root.join("custom-data");
        let installed = install_python_overlay_impl(&payload, &data_home).expect("install");
        assert_eq!(installed.len(), 9);
        assert!(data_home
            .join("nautilus-python/extensions/rclone_overlay.py")
            .is_file());
        let removed = remove_python_overlay_impl(&data_home).expect("remove");
        assert_eq!(removed, 9);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn detection_always_yields_exactly_one_honest_adapter() {
        // Even with nothing installed, the detection result is one adapter
        // with badge=false, never an empty or invented list.
        let adapters = detected_overlay_adapters(&[]);
        assert_eq!(adapters.len(), 1);
        assert!(!adapters[0].badge);
    }

    #[test]
    fn python_payload_requires_extension_and_icons() {
        let root = std::env::temp_dir().join(format!(
            "rclone-python-payload-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&root).unwrap();
        assert!(!python_payload_is_complete(&root));
        std::fs::write(root.join(PYTHON_OVERLAY_FILE), b"# ext").unwrap();
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(root.join(icon), b"svg").unwrap();
        }
        assert!(python_payload_is_complete(&root));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn install_python_overlay_copies_to_three_manager_dirs() {
        let root = std::env::temp_dir().join(format!(
            "rclone-python-install-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let payload = root.join("payload");
        std::fs::create_dir_all(&payload).unwrap();
        std::fs::write(payload.join(PYTHON_OVERLAY_FILE), b"# ext").unwrap();
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(payload.join(icon), icon.as_bytes()).unwrap();
        }
        let home = root.join("home");
        let installed =
            install_python_overlay_impl(&payload, &home.join(".local/share")).expect("install");
        assert_eq!(installed.len(), 9);
        assert!(home
            .join(".local/share/nautilus-python/extensions/rclone_overlay.py")
            .is_file());
        assert!(home
            .join(".local/share/nemo-python/extensions/rclone_overlay.py")
            .is_file());
        assert!(home
            .join(".local/share/caja-python/extensions/rclone_overlay.py")
            .is_file());
        let removed = remove_python_overlay_impl(&home.join(".local/share")).expect("remove");
        assert_eq!(removed, 9);
        assert_eq!(
            remove_python_overlay_impl(&home.join(".local/share")).expect("idempotent"),
            0
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
