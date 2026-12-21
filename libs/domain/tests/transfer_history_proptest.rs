//! Property invariants of the transfer history (spec 016).
//!
//! The history is a faithful projection of the daemon: a failure is exactly a
//! non-empty error, and failures never exceed the items.

use proptest::prelude::*;
use rclone_domain::{TransferHistory, TransferredItem};

fn history() -> impl Strategy<Value = TransferHistory> {
    prop::collection::vec(
        ("[a-z]{1,8}", 0u64..1_000, prop::option::of("[a-z ]{0,8}")),
        0..6,
    )
    .prop_map(|items| {
        TransferHistory::new(
            items
                .into_iter()
                .enumerate()
                .map(|(index, (name, bytes, error))| {
                    TransferredItem::new(
                        name,
                        bytes,
                        bytes,
                        error.unwrap_or_default(),
                        "transferring",
                        format!("job/{index}"),
                    )
                })
                .collect(),
        )
    })
}

proptest! {
    #[test]
    fn failures_never_exceed_items(history in history()) {
        prop_assert!(history.failure_count() <= history.item_count());
    }

    #[test]
    fn a_failure_is_exactly_a_non_empty_error(history in history()) {
        for item in history.items() {
            prop_assert_eq!(item.is_failure(), !item.error().is_empty());
        }
    }
}
