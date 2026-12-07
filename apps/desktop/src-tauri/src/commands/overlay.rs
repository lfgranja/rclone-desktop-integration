use std::path::PathBuf;

use rclone_domain::{OverlayCapabilities, OverlaySupport};
use rclone_infra::{detect_overlay_capabilities, qt_plugin_dirs_from_env};

use crate::dto::OverlaySupportDto;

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
    fn detection_always_yields_exactly_one_honest_adapter() {
        // Even with nothing installed, the detection result is one adapter
        // with badge=false, never an empty or invented list.
        let adapters = detected_overlay_adapters(&[]);
        assert_eq!(adapters.len(), 1);
        assert!(!adapters[0].badge);
    }
}
