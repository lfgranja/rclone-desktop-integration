//! Property invariants for the mount option allowlist (spec 014).
//!
//! The allowlist is load-bearing: whatever the daemon announces, a forbidden
//! family never reaches the draft, accepted values are keyed only by the Go
//! field name, and an invalid value never enters.

use proptest::prelude::*;
use rclone_domain::{
    set_option, MountBlock, MountGuards, MountOption, MountOptionType, MountOptionsDraft,
};

fn forbidden_name() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "daemon-timeout",
        "DaemonTimeout",
        "option",
        "Option",
        "debug-fuse",
        "DebugFUSE",
        "fuse-flag",
        "FuseFlag",
    ])
}

fn not_a_bool_literal() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_ ]{0,10}".prop_filter("bool literals are valid values", |raw| {
        raw.trim() != "true" && raw.trim() != "false"
    })
}

proptest! {
    #[test]
    fn forbidden_options_never_enter_the_draft(
        name in forbidden_name(),
        raw in ".{0,16}",
        guard in any::<bool>(),
    ) {
        let option = MountOption::new(name, name, MountOptionType::String, "", "", false, false);
        let mut draft = MountOptionsDraft::new();
        let result = set_option(
            &mut draft,
            MountBlock::Mount,
            &option,
            &raw,
            MountGuards::new(guard),
        );
        prop_assert!(result.is_err());
        prop_assert!(draft.is_empty());
    }

    #[test]
    fn accepted_values_are_keyed_by_field_name_only(
        field in "X[A-Za-z0-9]{0,10}",
        raw in "[0-9]{1,6}",
    ) {
        let option = MountOption::new("cli-name", &field, MountOptionType::Int, "", "", false, false);
        let mut draft = MountOptionsDraft::new();
        set_option(
            &mut draft,
            MountBlock::Vfs,
            &option,
            &raw,
            MountGuards::new(true),
        )
        .expect("an int value is valid");
        prop_assert_eq!(draft.vfs().keys().cloned().collect::<Vec<_>>(), vec![field]);
        prop_assert!(!draft.vfs().contains_key("cli-name"));
    }

    #[test]
    fn invalid_values_never_enter_the_draft(raw in not_a_bool_literal()) {
        let option = MountOption::new("read-only", "ReadOnly", MountOptionType::Bool, "", "", false, false);
        let mut draft = MountOptionsDraft::new();
        let result = set_option(
            &mut draft,
            MountBlock::Mount,
            &option,
            &raw,
            MountGuards::new(true),
        );
        if raw.trim().is_empty() {
            prop_assert!(result.is_ok(), "an empty value clears the option");
        } else {
            prop_assert!(result.is_err());
        }
        prop_assert!(draft.is_empty());
    }
}
