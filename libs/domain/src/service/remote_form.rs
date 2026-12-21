#![allow(clippy::module_name_repetitions)]
//! Pure assembly of the create-remote parameters (spec 018).
//!
//! The service never performs IO: the provider schema and the typed values
//! arrive as data, and only announced options with a non-empty value survive.

use std::collections::BTreeMap;

use crate::model::ProviderSchema;

/// Builds the parameter map sent to `config/create` (spec 018).
///
/// Values are trimmed; empty values and options the provider did not announce
/// are dropped - the form can never send a field the daemon does not know.
#[must_use]
pub fn parameter_map(
    schema: &ProviderSchema,
    values: &BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    values
        .iter()
        .filter(|(name, value)| !value.trim().is_empty() && schema.option(name).is_some())
        .map(|(name, value)| (name.clone(), value.trim().to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ProviderOption, ProviderOptionKind};

    fn schema() -> ProviderSchema {
        ProviderSchema::new(
            "s3",
            "s3",
            vec![
                ProviderOption::new("provider", ProviderOptionKind::Enum),
                ProviderOption::new("access_key_id", ProviderOptionKind::String),
                ProviderOption::new("env_auth", ProviderOptionKind::Bool),
            ],
        )
    }

    fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn keeps_only_announced_and_filled_options() {
        let map = parameter_map(
            &schema(),
            &values(&[
                ("provider", " AWS "),
                ("access_key_id", "KEY"),
                ("unknown", "x"),
                ("env_auth", "   "),
            ]),
        );
        assert_eq!(map.get("provider"), Some(&"AWS".to_owned()));
        assert_eq!(map.get("access_key_id"), Some(&"KEY".to_owned()));
        assert!(!map.contains_key("unknown"));
        assert!(!map.contains_key("env_auth"));
    }

    #[test]
    fn an_empty_schema_maps_nothing() {
        let map = parameter_map(&ProviderSchema::default(), &values(&[("a", "1")]));
        assert!(map.is_empty());
    }
}
