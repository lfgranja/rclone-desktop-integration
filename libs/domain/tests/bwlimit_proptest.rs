//! Property invariants for the bandwidth rate parser (spec 022).
//!
//! The parser is the local gate: whatever it accepts must be a rate the
//! daemon can parse, and parsing is idempotent.

use proptest::prelude::*;
use rclone_domain::parse_bandwidth_rate;

proptest! {
    #[test]
    fn an_accepted_rate_has_at_most_two_sides(raw in ".{0,24}") {
        if let Some(rate) = parse_bandwidth_rate(&raw) {
            let sides: Vec<&str> = rate.split(':').collect();
            prop_assert!(!sides.is_empty() && sides.len() <= 2);
            for side in sides {
                prop_assert!(side == "off" || side.chars().next().is_some_and(|c| c.is_ascii_digit()));
            }
        }
    }

    #[test]
    fn parsing_is_idempotent(raw in ".{0,24}") {
        if let Some(rate) = parse_bandwidth_rate(&raw) {
            prop_assert_eq!(parse_bandwidth_rate(&rate), Some(rate));
        }
    }
}

#[test]
fn the_daemons_canonical_forms_are_accepted() {
    for rate in ["off", "1Mi", "1Mi:2Mi", "off:1Mi", "1Mi:off", "512Ki"] {
        assert!(parse_bandwidth_rate(rate).is_some(), "{rate}");
    }
}
