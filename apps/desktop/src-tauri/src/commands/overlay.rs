use std::path::{Path, PathBuf};

use rclone_domain::{OverlayCapabilities, OverlaySupport};
use rclone_infra::{
    detect_overlay_capabilities, install_overlay_payload, probe_overlay_hosts,
    qt_plugin_dirs_from_env, uninstall_overlay, HostProbe, OverlayInstallPaths, OverlayPayload,
    OVERLAY_ICON_FILES,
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
    let payload_dir = std::env::var("RCLONE_OVERLAY_PAYLOAD_DIR")
        .ok()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "overlay payload is not available".to_owned())?;
    let home = std::env::var("HOME")
        .ok()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "home directory is not available".to_owned())?;
    install_dolphin_overlay_impl(Path::new(&payload_dir), Path::new(&home))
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
    let home = std::env::var("HOME")
        .ok()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "home directory is not available".to_owned())?;
    remove_dolphin_overlay_impl(Path::new(&home))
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn availability_reports_every_host_once() {
        let hosts = overlay_availability();
        assert_eq!(hosts.len(), 6);
        assert_eq!(hosts[0].host, "dolphin");
    }

    #[test]
    fn detection_always_yields_exactly_one_honest_adapter() {
        // Even with nothing installed, the detection result is one adapter
        // with badge=false, never an empty or invented list.
        let adapters = detected_overlay_adapters(&[]);
        assert_eq!(adapters.len(), 1);
        assert!(!adapters[0].badge);
    }
}
