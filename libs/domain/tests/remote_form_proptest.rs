//! Property invariants for the create-remote parameter assembly (spec 018).
//!
//! The form is a boundary: whatever the daemon announces, the payload can
//! never contain an unannounced key, an empty value or an untrimmed value.

use std::collections::BTreeMap;

use proptest::prelude::*;
use rclone_domain::{parameter_map, ProviderOption, ProviderOptionKind, ProviderSchema};

fn schema_and_values() -> impl Strategy<Value = (ProviderSchema, BTreeMap<String, String>)> {
    (
        prop::collection::vec("[a-z_]{1,8}", 0..5),
        prop::collection::vec(("[a-z_]{1,8}", "[ A-Za-z0-9]{0,6}"), 0..6),
    )
        .prop_map(|(announced, values)| {
            let schema = ProviderSchema::new(
                "test",
                "test",
                announced
                    .into_iter()
                    .map(|name| ProviderOption::new(name, ProviderOptionKind::String))
                    .collect(),
            );
            (schema, values.into_iter().collect())
        })
}

proptest! {
    #[test]
    fn the_payload_only_holds_announced_non_empty_trimmed_values(
        (schema, values) in schema_and_values(),
    ) {
        let map = parameter_map(&schema, &values);
        for (name, value) in &map {
            prop_assert!(schema.option(name).is_some());
            prop_assert!(!value.is_empty());
            prop_assert_eq!(value, value.trim());
            prop_assert_eq!(values.get(name).map(|raw| raw.trim()), Some(value.as_str()));
        }
    }
}
