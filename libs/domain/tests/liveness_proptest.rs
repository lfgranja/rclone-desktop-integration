//! Property invariants for the mount liveness classifier (spec 024).

use proptest::prelude::*;
use rclone_domain::{classify_liveness, MountLiveness, MountObservation};

fn observation() -> impl Strategy<Value = MountObservation> {
    (
        proptest::option::of(0u64..10_000),
        proptest::option::of(0u64..10_000),
        0u64..10_000,
        0u64..2_000,
        1u64..2_000,
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(
            |(
                last_success_ms,
                resumed_at_ms,
                now_ms,
                probe_elapsed_ms,
                probe_timeout_ms,
                probe_failed,
                disconnected,
            )| MountObservation {
                last_success_ms,
                resumed_at_ms,
                now_ms,
                probe_elapsed_ms,
                probe_timeout_ms,
                probe_failed,
                disconnected,
            },
        )
}

proptest! {
    #[test]
    fn disconnected_always_wins(observation in observation()) {
        let disconnected = MountObservation { disconnected: true, ..observation };
        prop_assert_eq!(classify_liveness(disconnected), MountLiveness::Disconnected);
    }

    #[test]
    fn a_healthy_fast_probe_is_responsive(observation in observation()) {
        let healthy = MountObservation {
            probe_failed: false,
            disconnected: false,
            probe_elapsed_ms: 0,
            probe_timeout_ms: observation.probe_timeout_ms.max(2),
            resumed_at_ms: None,
            ..observation
        };
        prop_assert_eq!(classify_liveness(healthy), MountLiveness::Responsive);
    }

    #[test]
    fn a_failure_is_never_presented_as_healthy(observation in observation()) {
        let failed = MountObservation { probe_failed: true, disconnected: false, ..observation };
        prop_assert_eq!(classify_liveness(failed), MountLiveness::Unresponsive);
    }

    #[test]
    fn stale_only_after_a_newer_resume(observation in observation()) {
        let checked = MountObservation { probe_failed: false, disconnected: false, ..observation };
        if classify_liveness(checked) == MountLiveness::StaleAfterResume {
            let resumed = checked.resumed_at_ms;
            prop_assert!(resumed.is_some());
            if let Some(resumed) = resumed {
                prop_assert!(checked.last_success_ms.is_none_or(|last| last < resumed));
            }
        }
    }

    #[test]
    fn responsive_never_exceeds_half_the_budget(observation in observation()) {
        let checked = MountObservation { probe_failed: false, disconnected: false, resumed_at_ms: None, ..observation };
        if classify_liveness(checked) == MountLiveness::Responsive {
            prop_assert!(checked.probe_elapsed_ms < checked.probe_timeout_ms / 2);
        }
    }

    #[test]
    fn classification_is_monotone_in_elapsed(observation in observation(), extra in 0u64..1_000) {
        let base = MountObservation { probe_failed: false, disconnected: false, resumed_at_ms: None, ..observation };
        let slower = MountObservation {
            probe_elapsed_ms: base.probe_elapsed_ms.saturating_add(extra),
            ..base
        };
        if classify_liveness(base) == MountLiveness::Slow {
            prop_assert_eq!(classify_liveness(slower), MountLiveness::Slow);
        }
    }
}
