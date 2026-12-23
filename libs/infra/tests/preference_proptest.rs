//! Property-based invariants for the preference-only state store.
//!
//! Covers FR-012/FR-013/FR-015: arbitrary preferences must round-trip
//! stably through the atomic JSON file, and the persisted payload must
//! contain only the six preference fields — never remote, VFS-cache or
//! upload state, which belong to rclone alone.

#![forbid(unsafe_code)]
// The preference store writes through secure Unix file modes; the non-Unix
// adapter is unavailable by design.
#![cfg(unix)]

use std::path::PathBuf;

use proptest::prelude::*;
use rclone_domain::Preference;
use rclone_infra::FileStateStore;

/// The only keys the store is allowed to persist.
const PREFERENCE_KEYS: [&str; 6] = [
    "theme",
    "rclone_config_path",
    "overlay_enabled",
    "last_remote_id",
    "contract",
    "credential_ref",
];

fn preference_strategy() -> impl Strategy<Value = Preference> {
    (
        any::<String>(),
        any::<String>(),
        any::<bool>(),
        proptest::option::of(any::<String>()),
        any::<String>(),
        proptest::option::of(any::<String>()),
    )
        .prop_map(
            |(theme, config_path, overlay_enabled, last_remote_id, contract, credential_ref)| {
                Preference {
                    theme,
                    rclone_config_path: PathBuf::from(config_path),
                    overlay_enabled,
                    last_remote_id,
                    contract,
                    credential_ref,
                }
            },
        )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, .. ProptestConfig::default() })]

    /// A saved preference is read back unchanged, and a second save/load
    /// cycle is stable (no drift from serialization).
    #[test]
    fn preferences_round_trip_stably(preference in preference_strategy()) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = FileStateStore::new(dir.path().to_path_buf());

        store.save_preferences(&preference).expect("save");
        let loaded = store.load_preferences().expect("load");
        prop_assert_eq!(&loaded, &preference);

        store.save_preferences(&loaded).expect("re-save");
        let reloaded = store.load_preferences().expect("reload");
        prop_assert_eq!(&reloaded, &preference);
    }

    /// The persisted JSON object contains exactly the preference keys and
    /// never operational-state keys.
    #[test]
    fn persisted_payload_has_only_preference_keys(preference in preference_strategy()) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = FileStateStore::new(dir.path().to_path_buf());
        store.save_preferences(&preference).expect("save");

        let bytes = std::fs::read(dir.path().join("preferences.json")).expect("read");
        let value: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
        let object = value.as_object().expect("object");

        let mut persisted: Vec<&str> = object.keys().map(String::as_str).collect();
        persisted.sort_unstable();
        let mut expected = PREFERENCE_KEYS.to_vec();
        expected.sort_unstable();
        prop_assert_eq!(
            persisted, expected,
            "persisted keys must be exactly the preference keys"
        );
    }
}
