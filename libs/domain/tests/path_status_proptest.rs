//! Property-based invariants for the canonical status model (constitution II).
//!
//! These tests never touch IO: they build `PathStatus` values and check the
//! guarantees every adapter can rely on. Random cases come from `proptest`;
//! the FR-002 state set and percentage boundaries are also pinned in source
//! so they are exercised deterministically.

use std::path::PathBuf;

use proptest::prelude::*;
use rclone_domain::{CanonicalState, ManagedPath, OverlayDecision, PathStatus};

/// The ten FR-002 states in declaration order, pinned in source.
const FR_002_STATES: [CanonicalState; 10] = [
    CanonicalState::LocalAvailable,
    CanonicalState::RemoteOnly,
    CanonicalState::Partial,
    CanonicalState::PendingUpload,
    CanonicalState::Uploading,
    CanonicalState::Error,
    CanonicalState::Unavailable,
    CanonicalState::Disconnected,
    CanonicalState::CacheRestarting,
    CanonicalState::Unmanaged,
];

fn state_strategy() -> impl Strategy<Value = CanonicalState> {
    prop::sample::select(CanonicalState::ALL.to_vec())
}

fn decision_state_strategy() -> impl Strategy<Value = CanonicalState> {
    state_strategy().prop_filter("Unmanaged has no emblem and no decision", |state| {
        *state != CanonicalState::Unmanaged
    })
}

fn path_strategy() -> impl Strategy<Value = ManagedPath> {
    any::<u64>().prop_map(|id| ManagedPath::from(PathBuf::from(format!("mount-{id}/file"))))
}

fn mount_strategy() -> impl Strategy<Value = String> {
    any::<u16>().prop_map(|id| format!("mount-{id}"))
}

fn pinned_path() -> ManagedPath {
    ManagedPath::from(PathBuf::from("mount/file"))
}

#[test]
fn pinned_canonical_states_are_exhaustive_and_ordered() {
    assert_eq!(CanonicalState::ALL.len(), 10);
    assert_eq!(CanonicalState::ALL, FR_002_STATES);
    for (index, state) in CanonicalState::ALL.into_iter().enumerate() {
        assert_eq!(state as usize, index, "ALL must follow declaration order");
        assert_eq!(
            state.is_upload(),
            matches!(
                state,
                CanonicalState::PendingUpload | CanonicalState::Uploading
            ),
            "state={state:?}"
        );
    }
}

#[test]
fn pinned_percentage_boundaries_hold_for_every_state() {
    for state in CanonicalState::ALL {
        for raw in [None, Some(0), Some(50), Some(100), Some(101), Some(u8::MAX)] {
            let status = PathStatus::new(pinned_path(), state, raw, 1);
            let expected = if state.is_upload() {
                raw.filter(|value| *value <= 100)
            } else {
                None
            };
            assert_eq!(status.percentage(), expected, "state={state:?} raw={raw:?}");
            assert!(status.has_valid_percentage(), "state={state:?} raw={raw:?}");
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn generated_states_are_canonical_and_preserved(
        state in state_strategy(),
        path in path_strategy(),
        generation in any::<u64>(),
    ) {
        prop_assert!(CanonicalState::ALL.contains(&state));
        prop_assert!((state as usize) < CanonicalState::ALL.len());
        let status = PathStatus::new(path, state, None, generation);
        prop_assert_eq!(status.state(), state);
        prop_assert_eq!(status.generation(), generation);
    }

    #[test]
    fn percentage_is_upload_only_and_in_range(
        state in state_strategy(),
        raw in prop::option::of(any::<u8>()),
        path in path_strategy(),
        generation in any::<u64>(),
    ) {
        let status = PathStatus::new(path, state, raw, generation);
        let expected = if state.is_upload() {
            raw.filter(|value| *value <= 100)
        } else {
            None
        };
        prop_assert_eq!(status.percentage(), expected);
        prop_assert!(status.has_valid_percentage());
        if let Some(value) = status.percentage() {
            prop_assert!(state.is_upload());
            prop_assert!(value <= 100);
        }
    }

    #[test]
    fn observation_percentage_is_upload_only_and_in_range(
        state in state_strategy(),
        raw in prop::option::of(any::<u8>()),
        path in path_strategy(),
        mount_id in mount_strategy(),
        observed_at in any::<u64>(),
        is_stale in any::<bool>(),
        generation in any::<u64>(),
    ) {
        let status = PathStatus::with_observation(
            path,
            mount_id.clone(),
            state,
            raw,
            observed_at,
            is_stale,
            generation,
        );
        let expected = if state.is_upload() {
            raw.filter(|value| *value <= 100)
        } else {
            None
        };
        prop_assert_eq!(status.percentage(), expected);
        prop_assert!(status.has_valid_percentage());
        prop_assert_eq!(status.state(), state);
        prop_assert_eq!(status.mount_id(), mount_id);
        prop_assert_eq!(status.observed_at(), observed_at);
        prop_assert_eq!(status.stale(), is_stale);
        prop_assert_eq!(status.is_stale(), is_stale);
        prop_assert_eq!(status.generation(), generation);
    }

    #[test]
    fn unmanaged_is_stable_and_never_presented(
        raw in prop::option::of(any::<u8>()),
        path in path_strategy(),
        mount_id in mount_strategy(),
        observed_at in any::<u64>(),
        is_stale in any::<bool>(),
        now in any::<u64>(),
        generation in any::<u64>(),
    ) {
        let plain = PathStatus::new(path.clone(), CanonicalState::Unmanaged, raw, generation);
        prop_assert_eq!(plain.state(), CanonicalState::Unmanaged);
        prop_assert_eq!(plain.percentage(), None);
        prop_assert_eq!(plain.generation(), generation);
        prop_assert_eq!(OverlayDecision::new(&plain, now), None);

        let observed = PathStatus::with_observation(
            path,
            mount_id.clone(),
            CanonicalState::Unmanaged,
            raw,
            observed_at,
            is_stale,
            generation,
        );
        prop_assert_eq!(observed.state(), CanonicalState::Unmanaged);
        prop_assert_eq!(observed.percentage(), None);
        prop_assert_eq!(observed.path(), plain.path());
        prop_assert_eq!(observed.mount_id(), mount_id);
        prop_assert_eq!(observed.generation(), generation);
        // No emblem exists for Unmanaged, whatever the tick or staleness.
        prop_assert_eq!(OverlayDecision::new(&observed, now), None);
        prop_assert_eq!(OverlayDecision::new(&observed, u64::MAX), None);
        if is_stale || observed_at > now {
            prop_assert_eq!(observed.current_state_as_of(now), None);
            prop_assert_eq!(observed.current_percentage_as_of(now), None);
        }

        let mutated = observed
            .with_mount_id("other-mount")
            .with_observed_at(now)
            .with_stale(!is_stale);
        prop_assert_eq!(mutated.state(), CanonicalState::Unmanaged);
        prop_assert_eq!(mutated.percentage(), None);
        prop_assert_eq!(mutated.path(), plain.path());
        prop_assert_eq!(mutated.generation(), generation);
        prop_assert_eq!(OverlayDecision::new(&mutated, now), None);
    }

    #[test]
    fn generation_is_carried_and_drives_overlay_change(
        state in decision_state_strategy(),
        raw in prop::option::of(any::<u8>()),
        observed_at in any::<u64>(),
        tick_delta in any::<u64>(),
        generation in 0u64..u64::MAX,
        path in path_strategy(),
    ) {
        let status = PathStatus::with_observation(
            path,
            "mount",
            state,
            raw,
            observed_at,
            false,
            generation,
        );
        let decision = OverlayDecision::new(&status, observed_at)
            .expect("a current observable status must yield a decision");
        prop_assert_eq!(status.generation(), generation);
        prop_assert_eq!(decision.source_generation(), generation);

        // An unchanged generation does not refresh the overlay, even later.
        let later = OverlayDecision::new(&status, observed_at.saturating_add(tick_delta))
            .expect("a current observable status must stay current later");
        prop_assert!(!later.has_change_from(Some(&decision)));

        let next = PathStatus::with_observation(
            status.path().clone(),
            "mount",
            state,
            raw,
            observed_at,
            false,
            generation + 1,
        );
        let next_decision = OverlayDecision::new(&next, observed_at)
            .expect("the next generation must still yield a decision");
        prop_assert_eq!(next_decision.source_generation(), generation + 1);
        prop_assert!(next_decision.has_change_from(Some(&decision)));
    }

    #[test]
    fn generation_monotonicity_is_preserved_by_new(
        state in decision_state_strategy(),
        raw in prop::option::of(any::<u8>()),
        base in 0u64..=u64::MAX / 2,
        delta in 0u64..=u64::MAX / 2,
        path in path_strategy(),
    ) {
        let older = PathStatus::new(path.clone(), state, raw, base);
        let newer = PathStatus::new(path, state, raw, base + delta);
        prop_assert_eq!(older.generation(), base);
        prop_assert_eq!(newer.generation(), base + delta);
        prop_assert!(older.generation() <= newer.generation());

        let older_decision = OverlayDecision::new(&older, 0)
            .expect("a fresh observable status must yield a decision");
        let newer_decision = OverlayDecision::new(&newer, 0)
            .expect("a fresh observable status must yield a decision");
        prop_assert!(older_decision.source_generation() <= newer_decision.source_generation());
        prop_assert_eq!(
            newer_decision.has_change_from(Some(&older_decision)),
            delta != 0
        );
    }
}
