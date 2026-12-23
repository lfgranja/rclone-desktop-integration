//! Pure liveness classification for one VFS mount (spec 024).
//!
//! The caller observes one probe -- how long it took, whether it failed, when
//! the mount last answered -- and this module decides what the panel may say.
//! No IO: the probe itself lives in the adapter.

/// What one probe observed about a mount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountObservation {
    /// Wall-clock milliseconds of the last successful answer, if any.
    pub last_success_ms: Option<u64>,
    /// Wall-clock milliseconds of the last resume from suspend, if any.
    pub resumed_at_ms: Option<u64>,
    /// Wall-clock milliseconds of this observation.
    pub now_ms: u64,
    /// How long the probe took.
    pub probe_elapsed_ms: u64,
    /// The probe's budget.
    pub probe_timeout_ms: u64,
    /// Whether the probe failed (timeout or transport error).
    pub probe_failed: bool,
    /// Whether the daemon itself is disconnected.
    pub disconnected: bool,
}

/// What the panel may claim about one mount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountLiveness {
    /// Answered within budget.
    Responsive,
    /// Answered, but slowly.
    Slow,
    /// No answer within the budget.
    Unresponsive,
    /// The daemon is not connected; liveness is not the question.
    Disconnected,
    /// The last success predates a resume; the mount needs a fresh answer.
    StaleAfterResume,
}

impl MountLiveness {
    /// Whether the state deserves the user's attention (alarm surface).
    #[must_use]
    pub const fn needs_attention(self) -> bool {
        matches!(
            self,
            Self::Slow | Self::Unresponsive | Self::Disconnected | Self::StaleAfterResume
        )
    }
}

/// A successful probe at or above half its budget is `Slow`.
const SLOW_DIVISOR: u64 = 2;

/// Classifies one observation.
///
/// `Disconnected` wins over everything: liveness is not the question when the
/// daemon is gone. A failure is always `Unresponsive` (a probe that did not
/// answer cannot prove liveness). A resume newer than the last success makes
/// the answer `StaleAfterResume`. Otherwise a success at or above half the
/// budget (rounded up) is `Slow` and the rest is `Responsive`.
#[must_use]
pub fn classify_liveness(observation: MountObservation) -> MountLiveness {
    if observation.disconnected {
        return MountLiveness::Disconnected;
    }
    if observation.probe_failed {
        return MountLiveness::Unresponsive;
    }
    let stale = observation.resumed_at_ms.is_some_and(|resumed| {
        observation
            .last_success_ms
            .is_none_or(|last| last < resumed)
    });
    if stale {
        return MountLiveness::StaleAfterResume;
    }
    if observation.probe_elapsed_ms >= observation.probe_timeout_ms.div_ceil(SLOW_DIVISOR) {
        return MountLiveness::Slow;
    }
    MountLiveness::Responsive
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observation() -> MountObservation {
        MountObservation {
            last_success_ms: Some(1_000),
            resumed_at_ms: None,
            now_ms: 2_000,
            probe_elapsed_ms: 10,
            probe_timeout_ms: 1_000,
            probe_failed: false,
            disconnected: false,
        }
    }

    #[test]
    fn a_fast_success_is_responsive() {
        assert_eq!(classify_liveness(observation()), MountLiveness::Responsive);
    }

    #[test]
    fn a_slow_success_is_slow() {
        let slow = MountObservation {
            probe_elapsed_ms: 600,
            ..observation()
        };
        assert_eq!(classify_liveness(slow), MountLiveness::Slow);
    }

    #[test]
    fn an_odd_budget_rounds_the_slow_boundary_up() {
        let fast = MountObservation {
            probe_elapsed_ms: 0,
            probe_timeout_ms: 1,
            ..observation()
        };
        assert_eq!(classify_liveness(fast), MountLiveness::Responsive);
        let answered = MountObservation {
            probe_elapsed_ms: 1,
            probe_timeout_ms: 1,
            ..observation()
        };
        assert_eq!(classify_liveness(answered), MountLiveness::Slow);
    }

    #[test]
    fn a_zero_budget_documents_its_degenerate_behaviour() {
        // A zero budget cannot prove anything: any answer is above it, so it
        // is reported as Slow rather than claimed Responsive.
        let zero = MountObservation {
            probe_elapsed_ms: 0,
            probe_timeout_ms: 0,
            ..observation()
        };
        assert_eq!(classify_liveness(zero), MountLiveness::Slow);
    }

    #[test]
    fn a_failure_is_unresponsive() {
        let failed = MountObservation {
            probe_failed: true,
            probe_elapsed_ms: 1_000,
            ..observation()
        };
        assert_eq!(classify_liveness(failed), MountLiveness::Unresponsive);
    }

    #[test]
    fn disconnection_wins_over_a_failure() {
        let disconnected = MountObservation {
            probe_failed: true,
            disconnected: true,
            ..observation()
        };
        assert_eq!(classify_liveness(disconnected), MountLiveness::Disconnected);
    }

    #[test]
    fn a_resume_after_the_last_success_is_stale() {
        let resumed = MountObservation {
            resumed_at_ms: Some(1_500),
            now_ms: 1_600,
            ..observation()
        };
        assert_eq!(classify_liveness(resumed), MountLiveness::StaleAfterResume);
    }

    #[test]
    fn a_resume_before_the_last_success_is_not_stale() {
        let resumed = MountObservation {
            resumed_at_ms: Some(500),
            ..observation()
        };
        assert_eq!(classify_liveness(resumed), MountLiveness::Responsive);
    }

    #[test]
    fn only_healthy_states_skip_attention() {
        assert!(!MountLiveness::Responsive.needs_attention());
        for state in [
            MountLiveness::Slow,
            MountLiveness::Unresponsive,
            MountLiveness::Disconnected,
            MountLiveness::StaleAfterResume,
        ] {
            assert!(state.needs_attention(), "{state:?}");
        }
    }
}
