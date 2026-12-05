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
        ])),
    )
    .expect("valid Tauri build manifest");
}
