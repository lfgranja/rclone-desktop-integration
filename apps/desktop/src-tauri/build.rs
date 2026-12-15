use tauri_build::{AppManifest, Attributes};

fn main() {
    tauri_build::try_build(
        Attributes::new().app_manifest(AppManifest::new().commands(&[
            "query_status",
            "discover_paths",
            "remote_lifecycle",
            "list_remotes",
            "remote_lifecycles",
            "create_remote",
            "remove_remote",
            "update_remote",
            "mount_remote",
            "unmount_remote",
            "overlay_support",
            "install_dolphin_overlay",
            "remove_dolphin_overlay",
            "install_python_overlay",
            "remove_python_overlay",
            "python_overlay_installed",
            "overlay_availability",
            "pending_copy_request",
            "confirm_copy",
            "cancel_copy",
            "list_transfers",
            "stop_transfer",
            "remote_quota",
            "setup_diagnostics",
        ])),
    )
    .expect("valid Tauri build manifest");
}
