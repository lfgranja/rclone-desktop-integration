//! Overlay projection adapters between the domain decisions and OS shells.
//!
//! Only the ephemeral projection publisher lives here (ADR 0005): it turns
//! canonical statuses into the TTL-bound snapshot that thin per-shell
//! extensions may read. Shell-facing plugins (Dolphin, GNOME family, …) are
//! separate artifacts that consume this snapshot; they never query rclone.

pub mod availability;
pub mod broker;
pub mod capability;
pub mod projection;
pub mod setup;

pub use availability::{
    probe_overlay_hosts, HostProbe, OverlayAvailability, OverlayHost, OverlayHostStatus,
};
pub use broker::{
    broker_socket_path, dispatch_line, ensure_runtime_dir, BrokerServer, CapabilityCache,
    RcOverlayActionService, RefreshHook,
};
pub use capability::{
    detect_overlay_capabilities, qt_plugin_dirs_from_env, DOLPHIN_ACTION_PLUGIN,
    DOLPHIN_OVERLAY_PLUGIN,
};
pub use projection::{
    BadgeVisual, OverlayProjectionPublisher, ProjectionEntry, ProjectionSnapshot, DEFAULT_TTL_MS,
    PROJECTION_SCHEMA_VERSION,
};
pub use setup::{
    install_overlay_payload, install_python_overlay_bytes, install_python_overlay_payload,
    is_readable_file, payload_is_complete, uninstall_overlay, uninstall_python_overlay,
    OverlayInstallPaths, OverlayPayload, PythonOverlayBytes, PythonOverlayInstallPaths,
    PythonOverlayPayload, OVERLAY_ICON_FILES, PYTHON_OVERLAY_EXTENSION, PYTHON_PNG_CONTEXTS,
    PYTHON_PNG_SIZES,
};
