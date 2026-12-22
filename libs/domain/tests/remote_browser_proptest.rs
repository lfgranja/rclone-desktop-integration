//! Property invariants of the remote browser guard (spec 020).
//!
//! A path accepted by the guard can never escape the remote root.

use proptest::prelude::*;
use rclone_domain::normalize_relative_path;

proptest! {
    #[test]
    fn a_normalized_path_never_escapes(raw in ".{0,24}") {
        if let Some(path) = normalize_relative_path(&raw) {
            prop_assert!(!path.starts_with('/'));
            prop_assert!(!path.split('/').any(|segment| segment == ".."));
        }
    }

    #[test]
    fn normalization_is_idempotent(raw in ".{0,24}") {
        if let Some(path) = normalize_relative_path(&raw) {
            prop_assert_eq!(normalize_relative_path(&path), Some(path));
        }
    }
}
