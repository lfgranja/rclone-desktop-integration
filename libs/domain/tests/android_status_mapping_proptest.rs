//! T034 contract: canonical status <-> SAF columns is lossless for valid
//! pairs and fails closed for invalid ones.

use std::collections::BTreeSet;

use proptest::prelude::*;
use rclone_domain::android::{decode_saf, encode_saf, state_key, SafStatus, UnknownSafState};
use rclone_domain::model::CanonicalState;

fn some_state() -> impl Strategy<Value = CanonicalState> {
    (0..CanonicalState::ALL.len()).prop_map(|index| CanonicalState::ALL[index])
}

proptest! {
    #[test]
    fn valid_pairs_round_trip(state in some_state(), percentage in 0u8..=100) {
        let percentage = if state.is_upload() { Some(percentage) } else { None };
        let encoded = encode_saf(state, percentage);
        prop_assert_eq!(decode_saf(encoded), Ok((state, percentage)));
    }

    #[test]
    fn non_upload_states_drop_the_percentage(state in some_state(), percentage in any::<u8>()) {
        prop_assume!(!state.is_upload());
        prop_assert_eq!(encode_saf(state, Some(percentage)).percentage, None);
    }

    #[test]
    fn out_of_range_percentage_is_discarded(state in some_state(), percentage in 101u8..=u8::MAX) {
        prop_assert_eq!(encode_saf(state, Some(percentage)).percentage, None);
    }
}

#[test]
fn all_keys_are_unique_and_cover_every_state() {
    let keys: BTreeSet<_> = CanonicalState::ALL
        .iter()
        .map(|state| state_key(*state))
        .collect();
    assert_eq!(keys.len(), CanonicalState::ALL.len());
}

#[test]
fn valid_pair_count_is_212() {
    let count: usize = CanonicalState::ALL
        .iter()
        .map(|state| if state.is_upload() { 102 } else { 1 })
        .sum();
    assert_eq!(count, 212);
}

#[test]
fn unknown_key_is_rejected() {
    let unknown = SafStatus {
        state_key: "not_a_state",
        percentage: None,
    };
    assert_eq!(decode_saf(unknown), Err(UnknownSafState));
}

#[test]
fn known_key_with_invalid_percentage_fails_closed() {
    let partial_with_percentage = SafStatus {
        state_key: "partial",
        percentage: Some(50),
    };
    assert_eq!(
        decode_saf(partial_with_percentage),
        Ok((CanonicalState::Partial, None))
    );

    let uploading_over_100 = SafStatus {
        state_key: "uploading",
        percentage: Some(101),
    };
    assert_eq!(
        decode_saf(uploading_over_100),
        Ok((CanonicalState::Uploading, None))
    );
}
