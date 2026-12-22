//! Property invariants for the capability map (spec 019).
//!
//! Fail-open is load-bearing: a failed discovery must never hide an action.

use proptest::prelude::*;
use rclone_domain::{CapabilityMap, RemoteFeatures};

proptest! {
    #[test]
    fn an_empty_map_never_hides(method in "[a-z/]{1,12}") {
        let map = CapabilityMap::unknown();
        prop_assert!(!map.is_known());
        prop_assert!(map.supports(&method));
    }

    #[test]
    fn a_known_map_hides_exactly_the_absent_methods(
        announced in prop::collection::btree_set("[a-z/]{1,12}", 1..4),
        method in "[a-z/]{1,12}",
    ) {
        let map = CapabilityMap::new(announced.iter().cloned());
        prop_assert!(map.is_known());
        prop_assert_eq!(map.supports(&method), announced.contains(&method));
    }

    #[test]
    fn unknown_remote_features_never_hide(feature in "[A-Za-z]{1,10}") {
        let features = RemoteFeatures::default();
        prop_assert!(features.has_feature(&feature));
    }
}
