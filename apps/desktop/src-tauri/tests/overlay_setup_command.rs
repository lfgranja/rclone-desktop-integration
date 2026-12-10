//! Deterministic tests for the overlay integration install/removal commands.
//!
//! Payload and home are injected as temporary directories; no real user
//! directory, adapter or network resource participates.

#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static UNIQUE: AtomicU64 = AtomicU64::new(0);

fn temp_root() -> PathBuf {
    let id = UNIQUE.fetch_add(1, Ordering::Relaxed);
    let root =
        std::env::temp_dir().join(format!("rclone-overlay-setup-{id}-{}", std::process::id()));
    fs::create_dir_all(&root).expect("temp root must be creatable");
    root
}

use rclone_desktop::commands::overlay::{
    install_dolphin_overlay_impl, remove_dolphin_overlay_impl,
};
use rclone_infra::{OverlayInstallPaths, OVERLAY_ICON_FILES};

fn payload_dir(root: &Path) -> PathBuf {
    let payload = root.join("payload");
    fs::create_dir_all(&payload).expect("payload dir");
    fs::write(payload.join("rcloneoverlay.so"), b"plugin").expect("plugin");
    for name in OVERLAY_ICON_FILES {
        fs::write(payload.join(name), name.as_bytes()).expect("icon");
    }
    payload
}

#[test]
fn install_then_remove_round_trips_and_preserves_foreign_files() {
    let temp = temp_root();
    let payload = payload_dir(&temp);
    let home = temp.join("home");
    let data_home = home.join(".local/share");

    let installed = install_dolphin_overlay_impl(&payload, &data_home).expect("install");
    assert_eq!(installed.len(), 7);
    let paths = OverlayInstallPaths::for_data_home(&data_home);
    assert!(paths.plugin_dir.join("rcloneoverlay.so").is_file());
    for name in OVERLAY_ICON_FILES {
        assert!(paths.icon_dir.join(name).is_file(), "{name} installed");
    }
    let foreign = paths.icon_dir.join("someone-else.svg");
    fs::write(&foreign, b"foreign").expect("foreign file");

    assert_eq!(remove_dolphin_overlay_impl(&data_home).expect("remove"), 7);
    assert!(foreign.is_file(), "foreign files must survive");
    assert_eq!(
        remove_dolphin_overlay_impl(&data_home).expect("idempotent"),
        0
    );
    let _ = fs::remove_dir_all(&temp);
}

#[test]
fn install_fails_closed_without_a_complete_payload() {
    let temp = temp_root();
    let payload = temp.join("empty-payload");
    fs::create_dir_all(&payload).expect("payload dir");
    let home = temp.join("home").join(".local/share");

    let error = install_dolphin_overlay_impl(&payload, &home)
        .expect_err("an incomplete payload must be rejected");
    assert_eq!(error, "unable to install overlay integration");
    assert!(!home.exists(), "nothing is created on rejection");
    let _ = fs::remove_dir_all(&temp);
}
