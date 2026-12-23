#![forbid(unsafe_code)]
//! Deterministic infrastructure adapters for tests and local development.
//!
//! This crate depends only on `rclone-domain`: no connected network client
//! and no secret storage live here. The `storage` adapter writes only GUI
//! preferences atomically under `0o600`; operational state stays in rclone.

pub mod fake;
pub mod overlays;
pub mod rc;
pub mod storage;

pub use fake::{FakeStatus, FakeStatusSource};
pub use overlays::{
    broker_socket_path, detect_overlay_capabilities, dispatch_line, ensure_runtime_dir,
    install_overlay_payload, install_python_overlay_bytes, install_python_overlay_payload,
    is_readable_file, payload_is_complete, probe_overlay_hosts, qt_plugin_dirs_from_env,
    uninstall_overlay, uninstall_python_overlay, BadgeVisual, BrokerServer, CapabilityCache,
    HostProbe, OverlayAvailability, OverlayHost, OverlayHostStatus, OverlayInstallPaths,
    OverlayPayload, OverlayProjectionPublisher, ProjectionEntry, ProjectionSnapshot,
    PythonOverlayBytes, PythonOverlayInstallPaths, PythonOverlayPayload, RcOverlayActionService,
    RefreshHook, DOLPHIN_ACTION_PLUGIN, DOLPHIN_OVERLAY_PLUGIN, OVERLAY_ICON_FILES,
    PYTHON_OVERLAY_EXTENSION, PYTHON_PNG_CONTEXTS, PYTHON_PNG_SIZES,
};
pub use rc::contract::{parse_contract, parse_fork, parse_upstream, RcContractConfig};
pub use rc::FileAuthProvider;
pub use rc::HttpRcClient;
pub use rc::InMemoryRcClient;
pub use rc::{
    binary_in_dirs, classify_credential_bytes, diagnose_credential, effective_credential_root,
    find_binary, per_user_binary_path, provisioned_binary, write_credential_no_clobber,
    CredentialCheck, CredentialWriteError, PinnedProvisioner, SystemdUserDaemon, PINNED_VERSION,
    RC_IO_TIMEOUT_MS, UNIT_NAME as DAEMON_UNIT_NAME,
};
pub use rclone_domain::{RemoteConfig, StateStore};
pub use storage::{
    FileStateStore, MountProfileStore, PathValidator, SecureFileCreator, StoreError,
};
