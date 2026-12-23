//! Per-user installation of shell overlay integrations (assess
//! `overlay-setup-ux`).
//!
//! Installs only our own files into the user's data directories: never the
//! system tree, never with privilege escalation, and removing exactly what we
//! installed. Payload files are copied atomically (temporary file plus rename
//! in the destination directory) with explicit modes: the shell plugin is a
//! shared object (`0o755`) and icons are data (`0o644`).
//!
//! Trust boundary: everything here runs as the invoking user inside that
//! user's own home. A compromised `$HOME` or a hostile same-UID process is out
//! of scope (it already has the user's privileges); the goal is to never
//! write outside the two documented directories and to never remove foreign
//! files. The Dolphin/KF6 integration is Linux-only; on non-Unix targets the
//! mode bits are not applied. Uninstall removes files but leaves the
//! (possibly created) directories in place.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use rclone_domain::OverlayError;

use super::capability::{DOLPHIN_ACTION_PLUGIN, DOLPHIN_OVERLAY_PLUGIN};

/// Icon files shipped alongside the Dolphin overlay plugin.
pub const OVERLAY_ICON_FILES: [&str; 6] = [
    "rclone-ok.svg",
    "rclone-remote.svg",
    "rclone-partial.svg",
    "rclone-syncing.svg",
    "rclone-error.svg",
    "rclone-unavailable.svg",
];

/// Sized PNG icon sizes installed for the Python family (both contexts).
///
/// Cycle 093 proved experimentally that per-user sized PNGs under
/// `hicolor/<size>/{emblems,apps}` are what makes Nautilus draw the badges:
/// SVG-only scalable installs resolve by name but not by display size in the
/// shell's icon-theme lookup.
pub const PYTHON_PNG_SIZES: [&str; 4] = ["16x16", "22x22", "32x32", "48x48"];

/// Contexts under each sized icon directory.
pub const PYTHON_PNG_CONTEXTS: [&str; 2] = ["emblems", "apps"];

/// Expected PNG payload keys (`<size>/<stem>.png`), sorted.
fn expected_png_keys() -> Vec<String> {
    let mut keys: Vec<String> = PYTHON_PNG_SIZES
        .iter()
        .flat_map(|size| {
            OVERLAY_ICON_FILES.iter().map(move |name| {
                let stem = name.strip_suffix(".svg").unwrap_or(name);
                format!("{size}/{stem}.png")
            })
        })
        .collect();
    keys.sort_unstable();
    keys
}

/// Python extension filename installed for Nautilus/Nemo/Caja (ADR 0005 consumer).
pub const PYTHON_OVERLAY_EXTENSION: &str = "rclone_overlay.py";

static TEMP_NONCE: AtomicU64 = AtomicU64::new(0);

/// Per-user destinations of the overlay integration files.
///
/// `python_extension_dirs` carries the sibling Python integration's dirs only
/// so uninstall can keep the shared icons while that family still needs them;
/// the Dolphin install/uninstall code never writes into them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayInstallPaths {
    /// Qt plugin directory that Dolphin scans for `kf6/overlayicon`.
    pub plugin_dir: PathBuf,
    /// Qt plugin directory that Dolphin scans for `kf6/kfileitemaction`
    /// (the spec-005 lite actions plugin, installed only when the payload
    /// carries it).
    pub action_plugin_dir: PathBuf,
    /// Icon theme directory (hicolor, scalable apps), shared with the Python
    /// extension.
    pub icon_dir: PathBuf,
    /// Python extension dirs of the sibling integration (sharing `icon_dir`).
    pub python_extension_dirs: Vec<PathBuf>,
}

impl OverlayInstallPaths {
    /// Conventional per-user locations for the Dolphin/KF6 overlay.
    ///
    /// `data_home` is the resolved XDG data home (`XDG_DATA_HOME` when
    /// absolute, else `$HOME/.local/share`); hardcoding `$HOME/.local/share`
    /// would install where the shell never looks for custom data homes.
    #[must_use]
    pub fn for_data_home(data_home: &Path) -> Self {
        Self {
            plugin_dir: data_home.join("qt6/plugins/kf6/overlayicon"),
            action_plugin_dir: data_home.join("qt6/plugins/kf6/kfileitemaction"),
            icon_dir: data_home.join("icons/hicolor/scalable/apps"),
            python_extension_dirs: python_extension_dirs(data_home),
        }
    }

    /// Convenience wrapper for the default data home under `home`.
    #[must_use]
    pub fn for_home(home: &Path) -> Self {
        Self::for_data_home(&home.join(".local/share"))
    }
}

/// Per-user extension dirs shared by the Python managers (Nautilus/Nemo/Caja).
fn python_extension_dirs(data_home: &Path) -> Vec<PathBuf> {
    vec![
        data_home.join("nautilus-python/extensions"),
        data_home.join("nemo-python/extensions"),
        data_home.join("caja-python/extensions"),
    ]
}

/// Source files of the integration payload bundled with the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayPayload {
    plugin: PathBuf,
    icons: Vec<PathBuf>,
    action_plugin: Option<PathBuf>,
}

impl OverlayPayload {
    /// Builds a payload from the plugin file and its icon files.
    #[must_use]
    pub fn new(plugin: impl Into<PathBuf>, icons: Vec<PathBuf>) -> Self {
        Self {
            plugin: plugin.into(),
            icons,
            action_plugin: None,
        }
    }

    /// Attaches the optional spec-005 action plugin shipped in the payload.
    /// Payloads built before it simply omit the context-menu actions.
    #[must_use]
    pub fn with_action_plugin(mut self, action_plugin: impl Into<PathBuf>) -> Self {
        self.action_plugin = Some(action_plugin.into());
        self
    }
}

/// Per-user destinations for the Python (Nautilus/Nemo/Caja) overlay extension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonOverlayInstallPaths {
    /// Icon theme directory (hicolor, scalable apps) shared with Dolphin.
    pub icon_dir: PathBuf,
    /// hicolor root; sized PNG dirs live at `<root>/<size>/<context>`.
    pub icon_theme_root: PathBuf,
    /// Per-user extension dirs for Nautilus, Nemo and Caja (in that order).
    pub extension_dirs: Vec<PathBuf>,
    /// Dolphin plugin dir of the sibling integration (sharing `icon_dir`).
    pub plugin_dir: PathBuf,
}

impl PythonOverlayInstallPaths {
    /// Per-user locations for the Python overlay extension under `data_home`.
    ///
    /// `data_home` is the resolved XDG data home: nautilus-python and
    /// nemo-python resolve extensions through `g_get_user_data_dir()`, so a
    /// hardcoded `$HOME/.local/share` would install into a directory the
    /// managers never scan when `XDG_DATA_HOME` is customized.
    #[must_use]
    pub fn for_data_home(data_home: &Path) -> Self {
        Self {
            icon_dir: data_home.join("icons/hicolor/scalable/apps"),
            icon_theme_root: data_home.join("icons/hicolor"),
            extension_dirs: python_extension_dirs(data_home),
            plugin_dir: data_home.join("qt6/plugins/kf6/overlayicon"),
        }
    }

    /// Convenience wrapper for the default data home under `home`.
    #[must_use]
    pub fn for_home(home: &Path) -> Self {
        Self::for_data_home(&home.join(".local/share"))
    }
}

/// Source files of the Python overlay payload bundled with the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonOverlayPayload {
    extension: PathBuf,
    icons: Vec<PathBuf>,
    png_icons: Vec<PathBuf>,
}

impl PythonOverlayPayload {
    /// Builds a payload from the extension file, its SVG icons and its sized
    /// PNG icons (`png/<size>/<stem>.png` layout under the payload root).
    #[must_use]
    pub fn new(
        extension: impl Into<PathBuf>,
        icons: Vec<PathBuf>,
        png_icons: Vec<PathBuf>,
    ) -> Self {
        Self {
            extension: extension.into(),
            icons,
            png_icons,
        }
    }
}

/// Derives the payload key (`<size>/<stem>.png`) of a PNG payload path from
/// its parent directory name and file name.
fn png_key_of_path(path: &Path) -> String {
    let size = path
        .parent()
        .and_then(|dir| dir.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("");
    let file = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    format!("{size}/{file}")
}

/// Validates the path-based payload's PNG set: known keys only, every file
/// present and non-empty, and the complete 24-key set.
fn validate_png_paths(png_icons: &[PathBuf]) -> Result<(), OverlayError> {
    let expected_png_keys = expected_png_keys();
    let mut png_keys: Vec<String> = Vec::with_capacity(png_icons.len());
    for icon in png_icons {
        let key = png_key_of_path(icon);
        if !expected_png_keys.contains(&key) {
            return Err(failed("overlay payload contains an unknown icon"));
        }
        png_keys.push(key);
        require_nonempty_file(
            icon,
            "overlay icon payload is missing",
            "overlay icon payload is empty",
        )?;
    }
    png_keys.sort_unstable();
    if png_keys != expected_png_keys {
        return Err(failed("overlay payload is incomplete"));
    }
    Ok(())
}

/// Installs the Python overlay extension and icons into per-user locations.
///
/// The same `rclone_overlay.py` is installed into Nautilus, Nemo and Caja
/// extension dirs so one artifact serves all three (ADR 0005 consumer). Icons
/// are installed into the hicolor theme. Unknown icon names are rejected.
///
/// # Errors
///
/// Returns [`OverlayError::Failed`] when the payload is incomplete, invalid,
/// or cannot be written. On failure, files written by this call are removed.
pub fn install_python_overlay_payload(
    payload: &PythonOverlayPayload,
    paths: &PythonOverlayInstallPaths,
) -> Result<Vec<PathBuf>, OverlayError> {
    require_nonempty_file(
        &payload.extension,
        "python overlay extension payload is missing",
        "python overlay extension payload is empty",
    )?;
    let mut names: Vec<&str> = Vec::with_capacity(payload.icons.len());
    for icon in &payload.icons {
        let name = icon
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if !OVERLAY_ICON_FILES.contains(&name) {
            return Err(failed("overlay payload contains an unknown icon"));
        }
        names.push(name);
        require_nonempty_file(
            icon,
            "overlay icon payload is missing",
            "overlay icon payload is empty",
        )?;
    }
    names.sort_unstable();
    let mut expected = OVERLAY_ICON_FILES.to_vec();
    expected.sort_unstable();
    if names != expected {
        return Err(failed("overlay payload is incomplete"));
    }
    validate_png_paths(&payload.png_icons)?;

    let mut installed = Vec::with_capacity(
        paths.extension_dirs.len()
            + payload.icons.len()
            + payload.png_icons.len() * PYTHON_PNG_CONTEXTS.len(),
    );
    let mut created = Vec::with_capacity(installed.capacity());
    let outcome = (|| -> Result<(), OverlayError> {
        for dir in &paths.extension_dirs {
            let target = dir.join(PYTHON_OVERLAY_EXTENSION);
            let existed = target.exists();
            copy_atomic(&payload.extension, &target, 0o644)?;
            installed.push(target.clone());
            if !existed {
                created.push(target);
            }
        }
        for icon in &payload.icons {
            let file_name = icon
                .file_name()
                .ok_or_else(|| failed("overlay icon payload has no file name"))?;
            let target = paths.icon_dir.join(file_name);
            let existed = target.exists();
            copy_atomic(icon, &target, 0o644)?;
            installed.push(target.clone());
            if !existed {
                created.push(target);
            }
        }
        for icon in &payload.png_icons {
            let key = png_key_of_path(icon);
            let (size, file_name) = key
                .split_once('/')
                .ok_or_else(|| failed("overlay icon payload has no file name"))?;
            for context in PYTHON_PNG_CONTEXTS {
                let target = paths
                    .icon_theme_root
                    .join(size)
                    .join(context)
                    .join(file_name);
                let existed = target.exists();
                copy_atomic(icon, &target, 0o644)?;
                installed.push(target.clone());
                if !existed {
                    created.push(target);
                }
            }
        }
        Ok(())
    })();
    if let Err(error) = outcome {
        // Only files this call created are removed: deleting a file that
        // already existed would dismantle a working previous installation.
        for path in &created {
            let _ = fs::remove_file(path);
        }
        return Err(error);
    }
    Ok(installed)
}

/// Embedded form of the Python payload: the extension bytes and the six
/// named icons. Kept separate from [`PythonOverlayPayload`] so the path-based
/// installer (Dolphin, dev override) is unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonOverlayBytes<'a> {
    extension: &'a [u8],
    icons: Vec<(&'a str, &'a [u8])>,
    png_icons: Vec<(String, &'a [u8])>,
}

impl<'a> PythonOverlayBytes<'a> {
    /// Builds an embedded payload; unknown or missing icon names are rejected
    /// by [`install_python_overlay_bytes`]. PNG keys are `<size>/<stem>.png`.
    #[must_use]
    pub fn new(
        extension: &'a [u8],
        icons: Vec<(&'a str, &'a [u8])>,
        png_icons: Vec<(String, &'a [u8])>,
    ) -> Self {
        Self {
            extension,
            icons,
            png_icons,
        }
    }
}

/// Installs the embedded Python payload from memory into the per-user dirs.
///
/// Validation, atomicity, rollback (only files this call created) and the
/// shared-icon retention rule mirror the path-based installer.
///
/// # Errors
///
/// Returns [`OverlayError::Failed`] when the payload is empty, has an unknown
/// or incomplete icon set, or cannot be written.
pub fn install_python_overlay_bytes(
    payload: &PythonOverlayBytes<'_>,
    paths: &PythonOverlayInstallPaths,
) -> Result<Vec<PathBuf>, OverlayError> {
    if payload.extension.is_empty() {
        return Err(failed("python overlay extension payload is empty"));
    }
    let mut names: Vec<&str> = Vec::with_capacity(payload.icons.len());
    for (name, bytes) in &payload.icons {
        if !OVERLAY_ICON_FILES.contains(name) {
            return Err(failed("overlay payload contains an unknown icon"));
        }
        if bytes.is_empty() {
            return Err(failed("overlay icon payload is empty"));
        }
        names.push(name);
    }
    names.sort_unstable();
    let mut expected = OVERLAY_ICON_FILES.to_vec();
    expected.sort_unstable();
    if names != expected {
        return Err(failed("overlay payload is incomplete"));
    }
    let expected_png_keys = expected_png_keys();
    let mut png_keys: Vec<&str> = Vec::with_capacity(payload.png_icons.len());
    for (key, bytes) in &payload.png_icons {
        if !expected_png_keys.iter().any(|expected| expected == key) {
            return Err(failed("overlay payload contains an unknown icon"));
        }
        if bytes.is_empty() {
            return Err(failed("overlay icon payload is empty"));
        }
        png_keys.push(key);
    }
    png_keys.sort_unstable();
    let expected_refs: Vec<&str> = expected_png_keys.iter().map(String::as_str).collect();
    if png_keys != expected_refs {
        return Err(failed("overlay payload is incomplete"));
    }

    let mut installed = Vec::with_capacity(
        paths.extension_dirs.len()
            + payload.icons.len()
            + payload.png_icons.len() * PYTHON_PNG_CONTEXTS.len(),
    );
    let mut created = Vec::with_capacity(installed.capacity());
    let outcome = (|| -> Result<(), OverlayError> {
        for dir in &paths.extension_dirs {
            let target = dir.join(PYTHON_OVERLAY_EXTENSION);
            let existed = target.exists();
            write_atomic(&target, payload.extension, 0o644)?;
            installed.push(target.clone());
            if !existed {
                created.push(target);
            }
        }
        for (name, bytes) in &payload.icons {
            let target = paths.icon_dir.join(name);
            let existed = target.exists();
            write_atomic(&target, bytes, 0o644)?;
            installed.push(target.clone());
            if !existed {
                created.push(target);
            }
        }
        for (key, bytes) in &payload.png_icons {
            let (size, file_name) = key
                .split_once('/')
                .ok_or_else(|| failed("overlay icon payload is malformed"))?;
            for context in PYTHON_PNG_CONTEXTS {
                let target = paths
                    .icon_theme_root
                    .join(size)
                    .join(context)
                    .join(file_name);
                let existed = target.exists();
                write_atomic(&target, bytes, 0o644)?;
                installed.push(target.clone());
                if !existed {
                    created.push(target);
                }
            }
        }
        Ok(())
    })();
    if let Err(error) = outcome {
        for path in &created {
            let _ = fs::remove_file(path);
        }
        return Err(error);
    }
    Ok(installed)
}

/// Removes the Python overlay extension (and the shared icons when no other
/// family still needs them).
///
/// Missing files are not an error. Returns removed file paths.
///
/// # Errors
///
/// Returns [`OverlayError::Failed`] when an existing file cannot be removed.
pub fn uninstall_python_overlay(
    paths: &PythonOverlayInstallPaths,
) -> Result<Vec<PathBuf>, OverlayError> {
    let mut removed = Vec::new();
    for dir in &paths.extension_dirs {
        let candidate = dir.join(PYTHON_OVERLAY_EXTENSION);
        match fs::remove_file(&candidate) {
            Ok(()) => removed.push(candidate),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(failed(format!("overlay file cannot be removed: {err}"))),
        }
    }
    // The sized PNGs are Python-family-only (Dolphin consumes the shared
    // SVGs), so they always go with this family; the sized dirs are removed
    // only when left empty (foreign files keep them in place).
    for size in PYTHON_PNG_SIZES {
        for context in PYTHON_PNG_CONTEXTS {
            let dir = paths.icon_theme_root.join(size).join(context);
            for name in OVERLAY_ICON_FILES {
                let stem = name.strip_suffix(".svg").unwrap_or(name);
                remove_owned_file(&dir.join(format!("{stem}.png")), &mut removed)?;
            }
            let _ = fs::remove_dir(&dir);
        }
        let _ = fs::remove_dir(paths.icon_theme_root.join(size));
    }
    // The hicolor icons are shared with the Dolphin plugin: removing them
    // while that family is still installed would silently break its badges.
    if !family_assets_present(&paths.plugin_dir, &paths.extension_dirs) {
        removed.extend(remove_shared_icons(&paths.icon_dir)?);
    }
    Ok(removed)
}

/// Removes one owned file; a missing file is not an error.
fn remove_owned_file(candidate: &Path, removed: &mut Vec<PathBuf>) -> Result<(), OverlayError> {
    match fs::remove_file(candidate) {
        Ok(()) => {
            removed.push(candidate.to_path_buf());
            Ok(())
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(failed(format!("overlay file cannot be removed: {err}"))),
    }
}

/// True when either family still owns files that reference the shared icons.
fn family_assets_present(plugin_dir: &Path, extension_dirs: &[PathBuf]) -> bool {
    plugin_dir.join(DOLPHIN_OVERLAY_PLUGIN).is_file()
        || extension_dirs
            .iter()
            .any(|dir| dir.join(PYTHON_OVERLAY_EXTENSION).is_file())
}

/// Removes the six shared hicolor icons, keeping foreign files untouched.
fn remove_shared_icons(icon_dir: &Path) -> Result<Vec<PathBuf>, OverlayError> {
    let mut removed = Vec::new();
    for name in OVERLAY_ICON_FILES {
        let candidate = icon_dir.join(name);
        match fs::remove_file(&candidate) {
            Ok(()) => removed.push(candidate),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(failed(format!("overlay file cannot be removed: {err}"))),
        }
    }
    Ok(removed)
}

/// True when `path` is a regular file this process can open for reading.
///
/// `is_file` rules out FIFOs and devices (opening those could block), and the
/// open catches unreadable modes before a payload is selected.
#[must_use]
pub fn is_readable_file(path: &Path) -> bool {
    path.is_file() && fs::File::open(path).is_ok()
}

/// True when `dir` contains the readable Dolphin plugin and every expected icon.
///
/// This is the cheap pre-check a resolver uses before choosing a payload
/// directory; [`install_overlay_payload`] still validates names and copies.
/// Keeping both on the same constants is what prevents a directory accepted
/// here from being rejected there, and the readability check stops an
/// unreadable user-local payload from shadowing a healthy distribution one.
#[must_use]
pub fn payload_is_complete(dir: &Path) -> bool {
    // Parity with the installers: an empty payload file is incomplete, not
    // merely unreadable (cycle 098; mirrors the Python route from cycle 095).
    let nonempty =
        |path: &Path| is_readable_file(path) && fs::metadata(path).is_ok_and(|meta| meta.len() > 0);
    dir.is_dir()
        && nonempty(&dir.join(DOLPHIN_OVERLAY_PLUGIN))
        && OVERLAY_ICON_FILES
            .iter()
            .all(|icon| nonempty(&dir.join(icon)))
}

/// Copies the payload into the per-user destinations.
///
/// Only the plugin and icons whose file name is one of [`OVERLAY_ICON_FILES`]
/// are installed; anything else is rejected instead of being copied into the
/// user's directories. Returns the installed file paths in install order.
///
/// # Errors
///
/// Returns [`OverlayError::Failed`] when the payload is incomplete, has an
/// unknown icon, or cannot be written; the detail never contains file content.
pub fn install_overlay_payload(
    payload: &OverlayPayload,
    paths: &OverlayInstallPaths,
) -> Result<Vec<PathBuf>, OverlayError> {
    require_nonempty_file(
        &payload.plugin,
        "overlay plugin payload is missing",
        "overlay plugin payload is empty",
    )?;
    let mut names: Vec<&str> = Vec::with_capacity(payload.icons.len());
    for icon in &payload.icons {
        let name = icon
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if !OVERLAY_ICON_FILES.contains(&name) {
            return Err(failed("overlay payload contains an unknown icon"));
        }
        names.push(name);
        require_nonempty_file(
            icon,
            "overlay icon payload is missing",
            "overlay icon payload is empty",
        )?;
    }
    // A partial icon set would leave a painted plugin without its glyphs.
    names.sort_unstable();
    let mut expected = OVERLAY_ICON_FILES.to_vec();
    expected.sort_unstable();
    if names != expected {
        return Err(failed("overlay payload is incomplete"));
    }

    if let Some(action_plugin) = &payload.action_plugin {
        require_nonempty_file(
            action_plugin,
            "overlay action plugin payload is missing",
            "overlay action plugin payload is empty",
        )?;
    }
    let mut installed = Vec::with_capacity(2 + payload.icons.len());
    let mut created = Vec::with_capacity(installed.capacity());
    let outcome = (|| -> Result<(), OverlayError> {
        let plugin_target = paths.plugin_dir.join(DOLPHIN_OVERLAY_PLUGIN);
        let plugin_existed = plugin_target.exists();
        copy_atomic(&payload.plugin, &plugin_target, 0o755)?;
        installed.push(plugin_target.clone());
        if !plugin_existed {
            created.push(plugin_target);
        }
        if let Some(action_plugin) = &payload.action_plugin {
            let action_target = paths.action_plugin_dir.join(DOLPHIN_ACTION_PLUGIN);
            let action_existed = action_target.exists();
            copy_atomic(action_plugin, &action_target, 0o755)?;
            installed.push(action_target.clone());
            if !action_existed {
                created.push(action_target);
            }
        }
        for icon in &payload.icons {
            let file_name = icon
                .file_name()
                .ok_or_else(|| failed("overlay icon payload has no file name"))?;
            let target = paths.icon_dir.join(file_name);
            let existed = target.exists();
            copy_atomic(icon, &target, 0o644)?;
            installed.push(target.clone());
            if !existed {
                created.push(target);
            }
        }
        Ok(())
    })();
    if let Err(error) = outcome {
        // Never leave a half-installed integration behind, but keep files an
        // earlier working install already had.
        for path in &created {
            let _ = fs::remove_file(path);
        }
        return Err(error);
    }
    Ok(installed)
}

/// Removes exactly the files this integration owns, leaving foreign files in
/// the same directories untouched. Missing files are not an error.
///
/// Returns the removed file paths.
///
/// # Errors
///
/// Returns [`OverlayError::Failed`] when a file exists but cannot be removed.
pub fn uninstall_overlay(paths: &OverlayInstallPaths) -> Result<Vec<PathBuf>, OverlayError> {
    let plugin = paths.plugin_dir.join(DOLPHIN_OVERLAY_PLUGIN);
    let mut removed = Vec::new();
    match fs::remove_file(&plugin) {
        Ok(()) => removed.push(plugin),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(failed(format!("overlay file cannot be removed: {err}"))),
    }
    let action_plugin = paths.action_plugin_dir.join(DOLPHIN_ACTION_PLUGIN);
    match fs::remove_file(&action_plugin) {
        Ok(()) => removed.push(action_plugin),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(failed(format!("overlay file cannot be removed: {err}"))),
    }
    // Shared with the Python extension: keep the icons while that family is
    // still installed, so uninstalling Dolphin cannot break its badges.
    if !family_assets_present(&paths.plugin_dir, &paths.python_extension_dirs) {
        removed.extend(remove_shared_icons(&paths.icon_dir)?);
    }
    Ok(removed)
}

fn require_file(path: &Path, message: &'static str) -> Result<(), OverlayError> {
    if path.is_file() {
        Ok(())
    } else {
        Err(failed(message))
    }
}

/// Like [`require_file`], but an empty file is also rejected with its own
/// fixed message. Mirrors the bytes installer, which rejects empty payload
/// files outright (cycle 095 parity between the two install routes).
fn require_nonempty_file(
    path: &Path,
    missing_message: &'static str,
    empty_message: &'static str,
) -> Result<(), OverlayError> {
    require_file(path, missing_message)?;
    if fs::metadata(path).map_or(0, |meta| meta.len()) == 0 {
        return Err(failed(empty_message));
    }
    Ok(())
}

fn copy_atomic(source: &Path, destination: &Path, mode: u32) -> Result<(), OverlayError> {
    let bytes =
        fs::read(source).map_err(|err| failed(format!("overlay payload read failed: {err}")))?;
    write_atomic(destination, &bytes, mode)
}

/// Writes `bytes` to `destination` atomically (temporary file plus rename in
/// the destination directory) with explicit mode.
fn write_atomic(destination: &Path, bytes: &[u8], mode: u32) -> Result<(), OverlayError> {
    let parent = destination
        .parent()
        .ok_or_else(|| failed("overlay destination has no parent directory"))?;
    fs::create_dir_all(parent)
        .map_err(|err| failed(format!("overlay directory creation failed: {err}")))?;
    let file_name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| failed("overlay destination has no file name"))?;
    let nonce = TEMP_NONCE.fetch_add(1, Ordering::Relaxed);
    let temp = parent.join(format!(".{file_name}.{}-{nonce}.tmp", std::process::id()));

    let written = (|| -> std::io::Result<()> {
        fs::write(&temp, bytes)?;
        #[cfg(unix)]
        fs::set_permissions(&temp, fs::Permissions::from_mode(mode))?;
        #[cfg(not(unix))]
        let _ = mode;
        fs::rename(&temp, destination)
    })();
    if let Err(err) = written {
        let _ = fs::remove_file(&temp);
        return Err(failed(format!("overlay file write failed: {err}")));
    }
    Ok(())
}

fn failed(detail: impl Into<String>) -> OverlayError {
    OverlayError::Failed {
        detail: detail.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn payload(root: &Path) -> OverlayPayload {
        let plugin = root.join("payload").join(DOLPHIN_OVERLAY_PLUGIN);
        fs::create_dir_all(plugin.parent().expect("payload parent")).expect("payload dir");
        fs::write(&plugin, b"plugin").expect("plugin");
        let icons = OVERLAY_ICON_FILES
            .iter()
            .map(|name| {
                let icon = root.join("payload").join(name);
                fs::write(&icon, name.as_bytes()).expect("icon");
                icon
            })
            .collect();
        OverlayPayload::new(plugin, icons)
    }

    fn test_png_bytes() -> Vec<(String, &'static [u8])> {
        expected_png_keys()
            .into_iter()
            .map(|key| (key, b"png" as &[u8]))
            .collect()
    }

    fn test_png_paths(payload_dir: &Path) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for size in PYTHON_PNG_SIZES {
            for name in OVERLAY_ICON_FILES {
                let stem = name.strip_suffix(".svg").unwrap_or(name);
                let icon = payload_dir
                    .join("png")
                    .join(size)
                    .join(format!("{stem}.png"));
                fs::create_dir_all(icon.parent().expect("png parent")).expect("png dir");
                fs::write(&icon, b"png").expect("png icon");
                paths.push(icon);
            }
        }
        paths
    }

    #[cfg(unix)]
    fn mode(path: &Path) -> u32 {
        fs::metadata(path).expect("metadata").permissions().mode() & 0o777
    }

    #[test]
    fn installs_plugin_and_icons_with_expected_modes() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let payload = payload(temp.path());
        let paths = OverlayInstallPaths::for_home(&home);

        let installed = install_overlay_payload(&payload, &paths).expect("install");

        assert_eq!(installed.len(), 7);
        let plugin = paths.plugin_dir.join(DOLPHIN_OVERLAY_PLUGIN);
        assert!(plugin.is_file());
        assert_eq!(fs::read(&plugin).expect("plugin bytes"), b"plugin");
        #[cfg(unix)]
        {
            assert_eq!(mode(&plugin), 0o755);
            let icon = paths.icon_dir.join("rclone-ok.svg");
            assert_eq!(mode(&icon), 0o644);
            assert_eq!(fs::read(&icon).expect("icon bytes"), b"rclone-ok.svg");
        }
        // Idempotent: a second install replaces the same files.
        assert_eq!(
            install_overlay_payload(&payload, &paths)
                .expect("reinstall")
                .len(),
            7
        );
    }

    #[test]
    fn action_plugin_installs_when_present_and_uninstall_removes_it() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let paths = OverlayInstallPaths::for_home(&home);
        let action = temp.path().join("payload").join(DOLPHIN_ACTION_PLUGIN);
        fs::create_dir_all(action.parent().expect("payload parent")).expect("payload dir");
        fs::write(&action, b"action-plugin").expect("action plugin payload");
        let payload = payload(temp.path()).with_action_plugin(action);

        let installed = install_overlay_payload(&payload, &paths).expect("install");
        let target = paths.action_plugin_dir.join(DOLPHIN_ACTION_PLUGIN);
        assert!(target.is_file(), "action plugin installed: {installed:?}");
        assert!(installed.contains(&target));

        uninstall_overlay(&paths).expect("uninstall");
        assert!(!target.exists(), "action plugin removed on uninstall");
    }

    #[test]
    fn uninstall_removes_only_our_files_and_is_idempotent() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let payload = payload(temp.path());
        let paths = OverlayInstallPaths::for_home(&home);
        install_overlay_payload(&payload, &paths).expect("install");
        // Same prefix as our icons: a prefix-based removal would delete it.
        let foreign = paths.icon_dir.join("rclone-ok.svg.bak");
        fs::write(&foreign, b"foreign").expect("foreign file");

        let removed = uninstall_overlay(&paths).expect("uninstall");

        assert_eq!(removed.len(), 7);
        assert!(foreign.is_file(), "foreign files must survive");
        assert!(!paths.plugin_dir.join(DOLPHIN_OVERLAY_PLUGIN).exists());
        assert_eq!(
            uninstall_overlay(&paths).expect("second uninstall").len(),
            0
        );
    }

    #[test]
    fn installs_and_removes_the_embedded_python_payload() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let paths = PythonOverlayInstallPaths::for_home(&home);
        let icons: Vec<(&str, &[u8])> = OVERLAY_ICON_FILES
            .iter()
            .map(|name| (*name, name.as_bytes()))
            .collect();
        let payload = PythonOverlayBytes::new(b"# embedded", icons, test_png_bytes());

        let installed = install_python_overlay_bytes(&payload, &paths).expect("install");
        assert_eq!(installed.len(), 57);
        for dir in &paths.extension_dirs {
            let file = dir.join(PYTHON_OVERLAY_EXTENSION);
            assert_eq!(fs::read(&file).expect("bytes"), b"# embedded");
        }
        let png = paths.icon_theme_root.join("48x48/emblems/rclone-ok.png");
        assert_eq!(fs::read(&png).expect("png bytes"), b"png");
        let foreign = paths.icon_theme_root.join("48x48/emblems/foreign.txt");
        fs::write(&foreign, b"foreign").expect("foreign");
        let removed = uninstall_python_overlay(&paths).expect("remove");
        assert_eq!(removed.len(), 57);
        assert!(!png.exists(), "png files must be removed");
        assert!(foreign.is_file(), "foreign files must survive");
        assert!(
            !paths.icon_theme_root.join("16x16/emblems").exists(),
            "empty sized dirs are removed"
        );
        assert!(
            paths.icon_theme_root.join("48x48/emblems").exists(),
            "a dir with a foreign file stays"
        );
    }

    #[test]
    fn failed_embedded_install_rolls_back_only_created_files() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let paths = PythonOverlayInstallPaths::for_home(&home);
        let icons: Vec<(&str, &[u8])> = OVERLAY_ICON_FILES
            .iter()
            .map(|name| (*name, name.as_bytes()))
            .collect();
        let payload = PythonOverlayBytes::new(b"# embedded", icons, test_png_bytes());
        #[cfg(not(unix))]
        let _ = (&paths, &payload);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // Make the icon directory read-only so the icon writes fail after
            // the extension files were created.
            fs::create_dir_all(&paths.icon_dir).expect("icon dir");
            let _ = fs::set_permissions(&paths.icon_dir, fs::Permissions::from_mode(0o555));
            let read_only = fs::write(paths.icon_dir.join(".probe"), b"x").is_err();
            if read_only {
                let result = install_python_overlay_bytes(&payload, &paths);
                assert!(result.is_err(), "read-only icon dir must fail");
                for dir in &paths.extension_dirs {
                    assert!(
                        !dir.join(PYTHON_OVERLAY_EXTENSION).exists(),
                        "created extension files must be rolled back"
                    );
                }
            }
            let _ = fs::remove_file(paths.icon_dir.join(".probe"));
            let _ = fs::set_permissions(&paths.icon_dir, fs::Permissions::from_mode(0o755));
        }
    }

    #[test]
    fn embedded_python_payload_rejects_empty_and_incomplete_sets() {
        let temp = tempfile::tempdir().expect("tempdir");
        let paths = PythonOverlayInstallPaths::for_home(&temp.path().join("home"));
        let empty = PythonOverlayBytes::new(b"", Vec::new(), Vec::new());
        assert!(install_python_overlay_bytes(&empty, &paths).is_err());

        let svg: &[u8] = b"svg";
        let one: Vec<(&str, &[u8])> = vec![(OVERLAY_ICON_FILES[0], svg)];
        let incomplete = PythonOverlayBytes::new(b"# ext", one, Vec::new());
        assert!(install_python_overlay_bytes(&incomplete, &paths).is_err());

        let unknown: Vec<(&str, &[u8])> = OVERLAY_ICON_FILES
            .iter()
            .map(|name| (*name, svg))
            .chain(std::iter::once(("foreign.svg", svg)))
            .collect();
        let extra = PythonOverlayBytes::new(b"# ext", unknown, Vec::new());
        assert!(install_python_overlay_bytes(&extra, &paths).is_err());

        let full_icons: Vec<(&str, &[u8])> =
            OVERLAY_ICON_FILES.iter().map(|name| (*name, svg)).collect();
        let no_png = PythonOverlayBytes::new(b"# ext", full_icons.clone(), Vec::new());
        assert!(
            install_python_overlay_bytes(&no_png, &paths).is_err(),
            "a missing PNG set must fail"
        );
        let mut foreign_png = test_png_bytes();
        foreign_png.push(("48x48/evil.png".to_owned(), b"png" as &[u8]));
        let unknown_png = PythonOverlayBytes::new(b"# ext", full_icons.clone(), foreign_png);
        assert!(install_python_overlay_bytes(&unknown_png, &paths).is_err());
        let mut empty_png = test_png_bytes();
        if let Some(first) = empty_png.first_mut() {
            first.1 = b"";
        }
        let empty_png_payload = PythonOverlayBytes::new(b"# ext", full_icons, empty_png);
        assert!(install_python_overlay_bytes(&empty_png_payload, &paths).is_err());
    }

    #[test]
    fn path_python_payload_rejects_empty_files() {
        let temp = tempfile::tempdir().expect("tempdir");
        let paths = PythonOverlayInstallPaths::for_home(&temp.path().join("home"));
        let make_payload = |empty_kind: &str| {
            let dir = temp.path().join(format!("payload-{empty_kind}"));
            fs::create_dir_all(&dir).expect("payload dir");
            let ext = dir.join(PYTHON_OVERLAY_EXTENSION);
            fs::write(
                &ext,
                if empty_kind == "ext" {
                    &b""[..]
                } else {
                    &b"# ext"[..]
                },
            )
            .expect("ext");
            let icons = OVERLAY_ICON_FILES
                .iter()
                .map(|name| {
                    let icon = dir.join(name);
                    fs::write(
                        &icon,
                        if empty_kind == "svg" {
                            b""
                        } else {
                            name.as_bytes()
                        },
                    )
                    .expect("icon");
                    icon
                })
                .collect();
            let pngs = test_png_paths(&dir);
            if empty_kind == "png" {
                fs::write(&pngs[0], b"").expect("empty png");
            }
            PythonOverlayPayload::new(ext, icons, pngs)
        };
        for kind in ["ext", "svg", "png"] {
            let payload = make_payload(kind);
            assert!(
                install_python_overlay_payload(&payload, &paths).is_err(),
                "empty {kind} must be rejected on the path route too"
            );
        }
        assert!(
            !paths.extension_dirs[0]
                .join(PYTHON_OVERLAY_EXTENSION)
                .exists(),
            "rejection must not write anything"
        );
    }

    #[test]
    fn failed_png_write_rolls_back_created_files() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let paths = PythonOverlayInstallPaths::for_home(&home);
        let icons: Vec<(&str, &[u8])> = OVERLAY_ICON_FILES
            .iter()
            .map(|name| (*name, name.as_bytes()))
            .collect();
        let payload = PythonOverlayBytes::new(b"# embedded", icons, test_png_bytes());
        #[cfg(not(unix))]
        let _ = (&paths, &payload);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // Pre-existing files must survive the failed call (created-only
            // rollback deletes; overwriting them is the pre-existing design).
            let nemo_ext = paths.extension_dirs[1].join(PYTHON_OVERLAY_EXTENSION);
            fs::create_dir_all(nemo_ext.parent().expect("ext parent")).expect("ext dir");
            fs::write(&nemo_ext, b"old").expect("old ext");
            let old_svg = paths.icon_dir.join("rclone-ok.svg");
            fs::create_dir_all(&paths.icon_dir).expect("icon dir");
            fs::write(&old_svg, b"old-svg").expect("old svg");
            // Every sized dir read-only: the PNG loop must fail after the
            // extension and SVG writes.
            let mut sized_dirs = Vec::new();
            for size in PYTHON_PNG_SIZES {
                for context in PYTHON_PNG_CONTEXTS {
                    let dir = paths.icon_theme_root.join(size).join(context);
                    fs::create_dir_all(&dir).expect("sized dir");
                    let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o555));
                    sized_dirs.push(dir);
                }
            }
            let read_only = fs::write(sized_dirs[0].join(".probe"), b"x").is_err();
            if read_only {
                let result = install_python_overlay_bytes(&payload, &paths);
                assert!(result.is_err(), "read-only sized dir must fail");
                assert!(
                    nemo_ext.is_file(),
                    "pre-existing extension file must survive"
                );
                assert!(
                    !paths.extension_dirs[0]
                        .join(PYTHON_OVERLAY_EXTENSION)
                        .exists(),
                    "created extension files must be rolled back"
                );
                assert!(
                    old_svg.is_file(),
                    "pre-existing SVG must survive the rollback"
                );
                assert!(
                    !paths.icon_dir.join("rclone-remote.svg").exists(),
                    "created SVGs must be rolled back"
                );
            }
            for dir in &sized_dirs {
                let _ = fs::remove_file(dir.join(".probe"));
                let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o755));
            }
        }
    }

    #[test]
    fn uninstall_keeps_shared_icons_while_the_other_family_is_installed() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let dolphin = OverlayInstallPaths::for_home(&home);
        let python = PythonOverlayInstallPaths::for_home(&home);
        let dolphin_payload = payload(temp.path());
        let payload_dir = temp.path().join("python-payload");
        fs::create_dir_all(&payload_dir).expect("payload dir");
        let ext = payload_dir.join(PYTHON_OVERLAY_EXTENSION);
        fs::write(&ext, b"# ext").expect("ext");
        let icons = OVERLAY_ICON_FILES
            .iter()
            .map(|name| {
                let icon = payload_dir.join(name);
                fs::write(&icon, name.as_bytes()).expect("icon");
                icon
            })
            .collect();
        let png_icons = test_png_paths(&payload_dir);
        let python_payload = PythonOverlayPayload::new(ext, icons, png_icons);

        install_overlay_payload(&dolphin_payload, &dolphin).expect("dolphin install");
        install_python_overlay_payload(&python_payload, &python).expect("python install");

        // Removing the Python family must not strip the Dolphin assets.
        let removed = uninstall_python_overlay(&python).expect("python uninstall");
        assert_eq!(
            removed.len(),
            51,
            "extension files and PNGs go; shared SVGs stay"
        );
        assert!(dolphin.plugin_dir.join(DOLPHIN_OVERLAY_PLUGIN).is_file());
        assert!(dolphin.icon_dir.join("rclone-ok.svg").is_file());

        // Removing Dolphin now removes the plugin and the now-unused icons.
        let removed = uninstall_overlay(&dolphin).expect("dolphin uninstall");
        assert_eq!(removed.len(), 7);
        assert!(!dolphin.icon_dir.join("rclone-ok.svg").exists());
        assert_eq!(uninstall_overlay(&dolphin).expect("idempotent").len(), 0);
    }

    #[test]
    fn uninstall_dolphin_first_keeps_icons_for_the_python_family() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let dolphin = OverlayInstallPaths::for_home(&home);
        let python = PythonOverlayInstallPaths::for_home(&home);
        let dolphin_payload = payload(temp.path());
        let payload_dir = temp.path().join("python-payload");
        fs::create_dir_all(&payload_dir).expect("payload dir");
        let ext = payload_dir.join(PYTHON_OVERLAY_EXTENSION);
        fs::write(&ext, b"# ext").expect("ext");
        let icons = OVERLAY_ICON_FILES
            .iter()
            .map(|name| {
                let icon = payload_dir.join(name);
                fs::write(&icon, name.as_bytes()).expect("icon");
                icon
            })
            .collect();
        let png_icons = test_png_paths(&payload_dir);
        let python_payload = PythonOverlayPayload::new(ext, icons, png_icons);
        install_overlay_payload(&dolphin_payload, &dolphin).expect("dolphin install");
        install_python_overlay_payload(&python_payload, &python).expect("python install");

        // Removing Dolphin first must keep the icons the Python family uses.
        let removed = uninstall_overlay(&dolphin).expect("dolphin uninstall");
        assert_eq!(removed.len(), 1, "only the plugin goes first");
        assert!(dolphin.icon_dir.join("rclone-ok.svg").is_file());

        // The last family out removes the shared icons.
        let removed = uninstall_python_overlay(&python).expect("python uninstall");
        assert_eq!(removed.len(), 57);
        assert!(!dolphin.icon_dir.join("rclone-ok.svg").exists());
    }

    #[test]
    fn failed_upgrade_keeps_the_previous_python_install() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let paths = PythonOverlayInstallPaths::for_home(&home);
        let payload_dir = temp.path().join("payload");
        fs::create_dir_all(&payload_dir).expect("payload dir");
        let ext = payload_dir.join(PYTHON_OVERLAY_EXTENSION);
        fs::write(&ext, b"# ext").expect("ext");
        let icons: Vec<_> = OVERLAY_ICON_FILES
            .iter()
            .map(|name| {
                let icon = payload_dir.join(name);
                fs::write(&icon, name.as_bytes()).expect("icon");
                icon
            })
            .collect();
        let png_icons = test_png_paths(&payload_dir);
        let payload = PythonOverlayPayload::new(ext, icons, png_icons);
        install_python_overlay_payload(&payload, &paths).expect("install");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&paths.icon_dir, fs::Permissions::from_mode(0o555));
            // Root ignores directory modes; probe before asserting the failure.
            let read_only = fs::write(paths.icon_dir.join(".probe"), b"x").is_err();
            if read_only {
                let second = install_python_overlay_payload(&payload, &paths);
                assert!(second.is_err(), "read-only icon dir must fail");
            }
            let _ = fs::remove_file(paths.icon_dir.join(".probe"));
            let _ = fs::set_permissions(&paths.icon_dir, fs::Permissions::from_mode(0o755));
            // The previous extension files were not created by the failed call,
            // so they survive instead of being dismantled.
            for dir in &paths.extension_dirs {
                assert!(dir.join(PYTHON_OVERLAY_EXTENSION).is_file());
            }
        }
        uninstall_python_overlay(&paths).expect("cleanup");
    }

    #[test]
    fn installs_and_removes_python_extension_in_all_manager_dirs() {
        let temp = tempfile::tempdir().expect("tempdir");
        let home = temp.path().join("home");
        let paths = PythonOverlayInstallPaths::for_home(&home);
        let payload_dir = temp.path().join("payload");
        fs::create_dir_all(&payload_dir).expect("payload dir");
        let ext = payload_dir.join(PYTHON_OVERLAY_EXTENSION);
        fs::write(&ext, b"# ext").expect("ext");
        let icons = OVERLAY_ICON_FILES
            .iter()
            .map(|name| {
                let icon = payload_dir.join(name);
                fs::write(&icon, name.as_bytes()).expect("icon");
                icon
            })
            .collect();
        let png_icons = test_png_paths(&payload_dir);
        let payload = PythonOverlayPayload::new(ext, icons, png_icons);

        let installed = install_python_overlay_payload(&payload, &paths).expect("install");
        assert_eq!(installed.len(), 57); // 3 extension dirs + 6 icons + 24 PNGs
        for dir in &paths.extension_dirs {
            let p = dir.join(PYTHON_OVERLAY_EXTENSION);
            assert!(p.is_file());
            assert_eq!(fs::read(&p).expect("bytes"), b"# ext");
        }
        let icon = paths.icon_dir.join("rclone-ok.svg");
        assert!(icon.is_file());
        let removed = uninstall_python_overlay(&paths).expect("remove");
        assert_eq!(removed.len(), 57);
        assert_eq!(uninstall_python_overlay(&paths).expect("remove2").len(), 0);
    }

    #[test]
    fn rejects_incomplete_payload_and_unknown_icons() {
        let temp = tempfile::tempdir().expect("tempdir");
        let paths = OverlayInstallPaths::for_home(&temp.path().join("home"));
        let missing = OverlayPayload::new(temp.path().join("absent.so"), Vec::new());
        assert!(install_overlay_payload(&missing, &paths).is_err());

        let mut payload = payload(temp.path());
        let unknown = temp.path().join("payload").join("evil.so");
        fs::write(&unknown, b"x").expect("unknown icon");
        payload.icons.push(unknown);
        assert!(install_overlay_payload(&payload, &paths).is_err());

        // A partial icon set is rejected too, and nothing is written.
        let mut partial = payload;
        partial.icons.truncate(1);
        assert!(install_overlay_payload(&partial, &paths).is_err());

        // Empty plugin/icon files are rejected too (cycle 098 parity with
        // the Python route), and completeness sees them as incomplete.
        let fresh = self::payload(temp.path());
        let payload_dir = fresh.plugin.parent().expect("payload dir");
        assert!(payload_is_complete(payload_dir));
        fs::write(&fresh.plugin, b"").expect("empty plugin");
        assert!(!payload_is_complete(payload_dir));
        assert!(install_overlay_payload(&fresh, &paths).is_err());
        let fresh = self::payload(temp.path());
        fs::write(&fresh.icons[0], b"").expect("empty icon");
        assert!(!payload_is_complete(payload_dir));
        assert!(install_overlay_payload(&fresh, &paths).is_err());
        assert!(
            !paths.plugin_dir.exists(),
            "rejection must not create paths"
        );
    }
}
