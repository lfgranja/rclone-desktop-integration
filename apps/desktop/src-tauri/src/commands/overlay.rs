use rclone_domain::{OverlayCapabilities, OverlaySupport};

use crate::dto::OverlaySupportDto;

/// Overlay adapters compiled into this binary.
///
/// No adapter is compiled yet, so the panel honestly reports the FR-007
/// limitation instead of inventing support.
pub const COMPILED_OVERLAY_ADAPTERS: &[OverlayCapabilities] = &[];

/// Aggregates the given adapters into the payload crossing the IPC boundary.
#[must_use]
pub fn overlay_support_impl(adapters: &[OverlayCapabilities]) -> OverlaySupportDto {
    OverlaySupportDto::from(OverlaySupport::from_capabilities(adapters))
}

/// Read-only IPC command reporting which overlay signals the panel may promise.
#[tauri::command]
#[must_use]
pub fn overlay_support() -> OverlaySupportDto {
    overlay_support_impl(COMPILED_OVERLAY_ADAPTERS)
}
