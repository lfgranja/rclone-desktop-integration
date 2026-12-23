//! Contract test: `FileStateStore` must be usable through the domain's
//! `StateStore` port, not only through its inherent methods.
//!
//! Unix only: the store writes through secure Unix file modes.

#![cfg(unix)]

use std::error::Error;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use rclone_domain::{Preference, StateStore};
use rclone_infra::FileStateStore;

/// Unique temporary directory removed on every exit path.
struct TestDir {
    path: PathBuf,
}

impl TestDir {
    fn new() -> Result<Self, Box<dyn Error>> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        for attempt in 0..64_u32 {
            let path = std::env::temp_dir().join(format!(
                "rclone-state-store-contract-{}-{nanos}-{attempt}",
                std::process::id()
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self { path }),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(err) => return Err(Box::new(err)),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "no unused temporary directory name available",
        )
        .into())
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _cleanup = std::fs::remove_dir_all(&self.path);
    }
}

// The store writes through secure Unix file modes; unavailable on non-Unix.
#[cfg(unix)]
#[test]
fn state_store_trait_round_trip() -> Result<(), Box<dyn Error>> {
    let dir = TestDir::new()?;
    let store = FileStateStore::new(dir.path.clone());
    let expected = Preference {
        theme: "dark".to_owned(),
        rclone_config_path: dir.path.join("rclone.conf"),
        overlay_enabled: true,
        last_remote_id: None,
        contract: "fork".to_owned(),
        credential_ref: None,
    };

    // UFCS forces trait dispatch rather than the inherent methods.
    StateStore::save_preferences(&store, &expected)?;
    let loaded = StateStore::load_preferences(&store)?;

    assert_eq!(loaded, expected);
    Ok(())
}
