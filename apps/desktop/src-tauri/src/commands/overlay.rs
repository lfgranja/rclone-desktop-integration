use std::path::{Path, PathBuf};

use rclone_domain::{OverlayCapabilities, OverlaySupport};
use rclone_infra::{
    detect_overlay_capabilities, install_overlay_payload, install_python_overlay_bytes,
    install_python_overlay_payload, is_readable_file, payload_is_complete, probe_overlay_hosts,
    qt_plugin_dirs_from_env, uninstall_overlay, uninstall_python_overlay, HostProbe,
    OverlayInstallPaths, OverlayPayload, PythonOverlayBytes, PythonOverlayInstallPaths,
    PythonOverlayPayload, OVERLAY_ICON_FILES, PYTHON_OVERLAY_EXTENSION, PYTHON_PNG_SIZES,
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
#[allow(clippy::needless_pass_by_value)]
pub fn install_dolphin_overlay(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    use tauri::Manager as _;

    let env_override = std::env::var("RCLONE_OVERLAY_PAYLOAD_DIR").ok();
    let bundled_dir = app.path().resource_dir().ok();
    let data_dirs = payload_search_dirs(
        std::env::var("XDG_DATA_HOME").ok().as_deref(),
        std::env::var("XDG_DATA_DIRS").ok().as_deref(),
        std::env::var("HOME").ok().as_deref(),
    );
    let payload_dir =
        resolve_payload_dir(env_override.as_deref(), &data_dirs, bundled_dir.as_deref())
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
/// complete distribution one. As a last resort, the bundle's own resources
/// (`<resource dir>/resources/overlay-payload`, shipped inside the deb) are used when
/// complete; a missing payload keeps the fixed unavailable error.
#[must_use]
pub fn resolve_payload_dir(
    env_override: Option<&str>,
    data_dirs: &[PathBuf],
    bundled_resource_dir: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(dir) = env_override
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Some(PathBuf::from(dir));
    }
    if let Some(found) = data_dirs
        .iter()
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(OVERLAY_PAYLOAD_DIR))
        .find(|candidate| payload_is_complete(candidate))
    {
        return Some(found);
    }
    // The deb layout nests resources under `resources/`; accept the bare
    // layout too so dev bundles resolve the same way.
    bundled_resource_dir.and_then(|dir| {
        [
            dir.join("resources").join("overlay-payload"),
            dir.join("overlay-payload"),
        ]
        .into_iter()
        .find(|candidate| payload_is_complete(candidate))
    })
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
    let mut payload = OverlayPayload::new(
        payload_dir.join(rclone_infra::DOLPHIN_OVERLAY_PLUGIN),
        OVERLAY_ICON_FILES
            .iter()
            .map(|name| payload_dir.join(name))
            .collect(),
    );
    let action_plugin = payload_dir.join(rclone_infra::DOLPHIN_ACTION_PLUGIN);
    if action_plugin.is_file() {
        payload = payload.with_action_plugin(action_plugin);
    }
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

// The payload is compiled into the binary (assess overlay-python-delivery,
// Option A). Keeping the bytes here means no payload directory and no network
// are needed for the default install; the env override below stays for
// development and the path-based installer stays for Dolphin.
const EMBEDDED_PYTHON_EXTENSION: &[u8] =
    include_bytes!("../../../../../shell_integration/nautilus/rclone_overlay.py");
const EMBEDDED_PYTHON_ICONS: [(&str, &[u8]); 6] = [
    (
        "rclone-error.svg",
        include_bytes!("../../../../../shell_integration/nautilus/icons/rclone-error.svg"),
    ),
    (
        "rclone-ok.svg",
        include_bytes!("../../../../../shell_integration/nautilus/icons/rclone-ok.svg"),
    ),
    (
        "rclone-partial.svg",
        include_bytes!("../../../../../shell_integration/nautilus/icons/rclone-partial.svg"),
    ),
    (
        "rclone-remote.svg",
        include_bytes!("../../../../../shell_integration/nautilus/icons/rclone-remote.svg"),
    ),
    (
        "rclone-syncing.svg",
        include_bytes!("../../../../../shell_integration/nautilus/icons/rclone-syncing.svg"),
    ),
    (
        "rclone-unavailable.svg",
        include_bytes!("../../../../../shell_integration/nautilus/icons/rclone-unavailable.svg"),
    ),
];

const EMBEDDED_PYTHON_PNG_ICONS: [(&str, &[u8]); 24] = [
    (
        "16x16/rclone-error.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/16x16/rclone-error.png"),
    ),
    (
        "16x16/rclone-ok.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/16x16/rclone-ok.png"),
    ),
    (
        "16x16/rclone-partial.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/16x16/rclone-partial.png"),
    ),
    (
        "16x16/rclone-remote.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/16x16/rclone-remote.png"),
    ),
    (
        "16x16/rclone-syncing.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/16x16/rclone-syncing.png"),
    ),
    (
        "16x16/rclone-unavailable.png",
        include_bytes!(
            "../../../../../shell_integration/nautilus/png/16x16/rclone-unavailable.png"
        ),
    ),
    (
        "22x22/rclone-error.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/22x22/rclone-error.png"),
    ),
    (
        "22x22/rclone-ok.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/22x22/rclone-ok.png"),
    ),
    (
        "22x22/rclone-partial.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/22x22/rclone-partial.png"),
    ),
    (
        "22x22/rclone-remote.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/22x22/rclone-remote.png"),
    ),
    (
        "22x22/rclone-syncing.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/22x22/rclone-syncing.png"),
    ),
    (
        "22x22/rclone-unavailable.png",
        include_bytes!(
            "../../../../../shell_integration/nautilus/png/22x22/rclone-unavailable.png"
        ),
    ),
    (
        "32x32/rclone-error.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/32x32/rclone-error.png"),
    ),
    (
        "32x32/rclone-ok.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/32x32/rclone-ok.png"),
    ),
    (
        "32x32/rclone-partial.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/32x32/rclone-partial.png"),
    ),
    (
        "32x32/rclone-remote.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/32x32/rclone-remote.png"),
    ),
    (
        "32x32/rclone-syncing.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/32x32/rclone-syncing.png"),
    ),
    (
        "32x32/rclone-unavailable.png",
        include_bytes!(
            "../../../../../shell_integration/nautilus/png/32x32/rclone-unavailable.png"
        ),
    ),
    (
        "48x48/rclone-error.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/48x48/rclone-error.png"),
    ),
    (
        "48x48/rclone-ok.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/48x48/rclone-ok.png"),
    ),
    (
        "48x48/rclone-partial.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/48x48/rclone-partial.png"),
    ),
    (
        "48x48/rclone-remote.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/48x48/rclone-remote.png"),
    ),
    (
        "48x48/rclone-syncing.png",
        include_bytes!("../../../../../shell_integration/nautilus/png/48x48/rclone-syncing.png"),
    ),
    (
        "48x48/rclone-unavailable.png",
        include_bytes!(
            "../../../../../shell_integration/nautilus/png/48x48/rclone-unavailable.png"
        ),
    ),
];

/// Where a Python install takes its payload from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PythonPayloadSource {
    /// Explicit `RCLONE_OVERLAY_PAYLOAD_DIR`; must be complete and readable.
    Override(PathBuf),
    /// The payload compiled into this binary.
    Embedded,
}

/// Resolves the payload source: an explicit override wins, otherwise the
/// embedded payload is used. An override that is set but incomplete is an
/// error (no silent fallback, so a broken dev/distro directory is visible).
///
/// # Errors
///
/// Returns the fixed unavailable message when the override is incomplete.
pub fn resolve_python_payload_source(
    env_override: Option<&str>,
) -> Result<PythonPayloadSource, String> {
    match env_override
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(dir) => {
            let path = PathBuf::from(dir);
            if python_payload_is_complete(&path) {
                Ok(PythonPayloadSource::Override(path))
            } else {
                Err("overlay payload is not available".to_owned())
            }
        }
        None => Ok(PythonPayloadSource::Embedded),
    }
}

/// Installs the per-user Python overlay extension (Nautilus/Nemo/Caja).
///
/// Uses the payload compiled into this binary by default. The
/// `RCLONE_OVERLAY_PAYLOAD_DIR` override wins when it points at a complete,
/// readable payload; an incomplete override fails instead of falling back.
/// Installs the script into all three per-user extension dirs and the icons
/// (SVG scalable plus sized PNGs) into the hicolor theme.
///
/// # Errors
///
/// Returns a fixed message when the override/home is unavailable or the
/// install fails.
#[tauri::command]
pub fn install_python_overlay() -> Result<Vec<String>, String> {
    let env_override = std::env::var("RCLONE_OVERLAY_PAYLOAD_DIR").ok();
    // Resolve the payload before the home so an invalid override keeps its
    // dedicated error even when HOME is also missing.
    let source = resolve_python_payload_source(env_override.as_deref())?;
    let data_home = data_home_from_env()?;
    install_python_overlay_from_source(source, &data_home)
}

/// Installs an already resolved payload source.
///
/// # Errors
///
/// Returns a fixed message on failure.
pub fn install_python_overlay_from_source(
    source: PythonPayloadSource,
    data_home: &Path,
) -> Result<Vec<String>, String> {
    match source {
        PythonPayloadSource::Override(dir) => install_python_overlay_impl(&dir, data_home),
        PythonPayloadSource::Embedded => install_python_overlay_embedded_impl(data_home),
    }
}

/// Installs the payload compiled into this binary (default path).
///
/// # Errors
///
/// Returns a fixed message on failure.
pub fn install_python_overlay_embedded_impl(data_home: &Path) -> Result<Vec<String>, String> {
    let payload = PythonOverlayBytes::new(
        EMBEDDED_PYTHON_EXTENSION,
        EMBEDDED_PYTHON_ICONS.to_vec(),
        EMBEDDED_PYTHON_PNG_ICONS
            .iter()
            .map(|(key, bytes)| ((*key).to_owned(), *bytes))
            .collect(),
    );
    let paths = PythonOverlayInstallPaths::for_data_home(data_home);
    let installed = install_python_overlay_bytes(&payload, &paths)
        .map_err(|_| "unable to install python overlay integration".to_owned())?;
    Ok(installed
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}

/// True when the Python overlay payload is complete and readable.
#[must_use]
pub fn python_payload_is_complete(dir: &Path) -> bool {
    // Parity with the installers: an empty payload file is incomplete, not
    // merely unreadable (cycle 095).
    let nonempty = |path: &Path| {
        is_readable_file(path) && std::fs::metadata(path).is_ok_and(|meta| meta.len() > 0)
    };
    dir.is_dir()
        && nonempty(&dir.join(PYTHON_OVERLAY_FILE))
        && OVERLAY_ICON_FILES
            .iter()
            .all(|icon| nonempty(&dir.join(icon)))
        && PYTHON_PNG_SIZES.iter().all(|size| {
            OVERLAY_ICON_FILES.iter().all(|icon| {
                let stem = icon.strip_suffix(".svg").unwrap_or(icon);
                nonempty(&dir.join("png").join(size).join(format!("{stem}.png")))
            })
        })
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
    let mut png_icons = Vec::new();
    for size in PYTHON_PNG_SIZES {
        for icon in OVERLAY_ICON_FILES {
            let stem = icon.strip_suffix(".svg").unwrap_or(icon);
            png_icons.push(
                payload_dir
                    .join("png")
                    .join(size)
                    .join(format!("{stem}.png")),
            );
        }
    }
    let payload = PythonOverlayPayload::new(
        payload_dir.join(PYTHON_OVERLAY_FILE),
        OVERLAY_ICON_FILES
            .iter()
            .map(|name| payload_dir.join(name))
            .collect(),
        png_icons,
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
            resolve_payload_dir(Some("/opt/payload"), std::slice::from_ref(&data_home), None),
            Some(PathBuf::from("/opt/payload")),
            "the explicit override wins verbatim"
        );
        assert_eq!(
            resolve_payload_dir(Some("  "), std::slice::from_ref(&data_home), None),
            Some(payload.clone()),
            "a blank override is ignored"
        );
        assert_eq!(
            resolve_payload_dir(None, &[temp.clone(), data_home.clone()], None),
            Some(payload),
            "the first existing data dir wins"
        );
        assert_eq!(
            resolve_payload_dir(None, std::slice::from_ref(&temp), None),
            None,
            "a missing payload is not invented"
        );
        assert_eq!(resolve_payload_dir(None, &[], None), None);

        let bundled = temp.join("resources");
        complete_payload(&bundled.join("resources").join("overlay-payload"));
        assert_eq!(
            resolve_payload_dir(None, std::slice::from_ref(&temp), Some(&bundled)),
            Some(bundled.join("resources").join("overlay-payload")),
            "the bundled payload is the last resort"
        );
        assert_eq!(
            resolve_payload_dir(None, std::slice::from_ref(&data_home), Some(&bundled)),
            Some(data_home.join(OVERLAY_PAYLOAD_DIR)),
            "a complete XDG payload still beats the bundled one"
        );
        assert_eq!(
            resolve_payload_dir(
                Some("/opt/payload"),
                std::slice::from_ref(&data_home),
                Some(&bundled)
            ),
            Some(PathBuf::from("/opt/payload")),
            "the explicit override still beats the bundled payload"
        );
        let bare = temp.join("bare-resources");
        complete_payload(&bare.join("overlay-payload"));
        assert_eq!(
            resolve_payload_dir(None, &[], Some(&bare)),
            Some(bare.join("overlay-payload")),
            "the bare bundled layout is accepted"
        );
        let incomplete_bundled = temp.join("incomplete-resources");
        std::fs::create_dir_all(incomplete_bundled.join("resources").join("overlay-payload"))
            .expect("incomplete bundled dir");
        assert_eq!(
            resolve_payload_dir(None, &[], Some(&incomplete_bundled)),
            None,
            "an incomplete bundled payload is not invented"
        );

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
            resolve_payload_dir(None, &[partial_root.clone(), complete_root.clone()], None),
            Some(complete.clone()),
            "an incomplete user-local payload must not shadow a complete distro one"
        );
        assert_eq!(
            resolve_payload_dir(None, std::slice::from_ref(&partial_root), None),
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
            resolve_payload_dir(None, &[unreadable_root, readable_root.clone()], None),
            Some(readable.clone()),
            "an unreadable payload must not shadow a readable one"
        );
        assert_eq!(
            resolve_payload_dir(None, &[readable_root], None),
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
        write_python_png_fixture(&root);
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

    fn write_python_png_fixture(dir: &Path) {
        for size in PYTHON_PNG_SIZES {
            for icon in OVERLAY_ICON_FILES {
                let stem = icon.strip_suffix(".svg").unwrap_or(icon);
                let png = dir.join("png").join(size).join(format!("{stem}.png"));
                std::fs::create_dir_all(png.parent().expect("png parent")).unwrap();
                std::fs::write(&png, b"png").unwrap();
            }
        }
    }

    fn python_payload_dir(root: &Path, script: &[u8]) -> PathBuf {
        let dir = root.join("python-payload");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(PYTHON_OVERLAY_FILE), script).unwrap();
        for icon in OVERLAY_ICON_FILES {
            std::fs::write(dir.join(icon), icon.as_bytes()).unwrap();
        }
        write_python_png_fixture(&dir);
        dir
    }

    #[test]
    fn embedded_python_install_needs_no_payload_dir() {
        let root = std::env::temp_dir().join(format!(
            "rclone-embedded-install-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let data_home = root.join("data");
        let installed = install_python_overlay_embedded_impl(&data_home).expect("install");
        assert_eq!(installed.len(), 57);
        for dir in ["nautilus-python", "nemo-python", "caja-python"] {
            let file = data_home.join(dir).join("extensions/rclone_overlay.py");
            assert!(file.is_file(), "{}", file.display());
            assert!(std::fs::metadata(&file).unwrap().len() > 0);
        }
        let removed = remove_python_overlay_impl(&data_home).expect("remove");
        assert_eq!(removed, 57);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn default_source_wiring_installs_the_embedded_payload() {
        let root = std::env::temp_dir().join(format!(
            "rclone-default-source-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let data_home = root.join("data");
        let installed =
            install_python_overlay_from_source(PythonPayloadSource::Embedded, &data_home)
                .expect("install");
        assert_eq!(installed.len(), 57);
        assert!(data_home
            .join("nemo-python/extensions/rclone_overlay.py")
            .is_file());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn embedded_payload_assets_look_like_what_they_claim() {
        assert!(EMBEDDED_PYTHON_EXTENSION
            .windows(b"InfoProvider".len())
            .any(|w| w == b"InfoProvider"));
        for (name, bytes) in EMBEDDED_PYTHON_ICONS {
            assert!(
                bytes.starts_with(b"<svg") || bytes.starts_with(b"<?xml"),
                "{name} is not an SVG payload"
            );
        }
        for (key, bytes) in EMBEDDED_PYTHON_PNG_ICONS {
            assert!(bytes.starts_with(b"\x89PNG"), "{key} is not a PNG payload");
            assert!(key.contains('/'), "{key} must carry its size");
        }
    }

    #[test]
    fn explicit_override_wins_over_the_embedded_payload() {
        let root = std::env::temp_dir().join(format!(
            "rclone-override-install-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let payload = python_payload_dir(&root, b"# override");
        let data_home = root.join("data");
        let source =
            resolve_python_payload_source(Some(payload.to_str().unwrap())).expect("source");
        let installed = install_python_overlay_from_source(source, &data_home).expect("install");
        assert_eq!(installed.len(), 57);
        let file = data_home.join("nautilus-python/extensions/rclone_overlay.py");
        assert_eq!(std::fs::read(&file).unwrap(), b"# override");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn incomplete_override_fails_instead_of_falling_back() {
        let root = std::env::temp_dir().join(format!(
            "rclone-bad-override-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let empty = root.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        let data_home = root.join("data");
        let error = resolve_python_payload_source(Some(empty.to_str().unwrap()))
            .expect_err("an incomplete override must fail");
        assert_eq!(error, "overlay payload is not available");
        assert!(!data_home.exists(), "nothing is installed on rejection");
        assert_eq!(
            resolve_python_payload_source(None).expect("default"),
            PythonPayloadSource::Embedded
        );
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
        write_python_png_fixture(&payload);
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
        write_python_png_fixture(&payload);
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
        write_python_png_fixture(&payload);
        let data_home = root.join("custom-data");
        let installed = install_python_overlay_impl(&payload, &data_home).expect("install");
        assert_eq!(installed.len(), 57);
        assert!(data_home
            .join("nautilus-python/extensions/rclone_overlay.py")
            .is_file());
        let removed = remove_python_overlay_impl(&data_home).expect("remove");
        assert_eq!(removed, 57);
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
        assert!(
            !python_payload_is_complete(&root),
            "SVG-only payloads are incomplete without the PNG set"
        );
        write_python_png_fixture(&root);
        assert!(python_payload_is_complete(&root));
        // An empty PNG is incomplete again (parity with the installers).
        let png = root.join("png/48x48/rclone-ok.png");
        std::fs::write(&png, b"").unwrap();
        assert!(!python_payload_is_complete(&root));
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
        write_python_png_fixture(&payload);
        let home = root.join("home");
        let installed =
            install_python_overlay_impl(&payload, &home.join(".local/share")).expect("install");
        assert_eq!(installed.len(), 57);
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
        assert_eq!(removed, 57);
        assert_eq!(
            remove_python_overlay_impl(&home.join(".local/share")).expect("idempotent"),
            0
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
