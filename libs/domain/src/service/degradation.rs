//! Bounded exponential retry policy and error-to-state mapping.
//!
//! Delays are plain numbers: the caller's runtime decides how to wait. This
//! module performs no sleeping, IO or clock reads and cannot overflow.

use crate::error::StatusError;
use crate::model::CanonicalState;

/// Numeric retry policy; every delay is capped at `max_delay_ms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    max_attempts: u32,
    base_delay_ms: u64,
    max_delay_ms: u64,
    multiplier: u32,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl RetryPolicy {
    /// Four attempts, `50ms` base, doubling up to `800ms`.
    pub const DEFAULT: Self = Self {
        max_attempts: 4,
        base_delay_ms: 50,
        max_delay_ms: 800,
        multiplier: 2,
    };

    /// Creates a policy; a zero attempt count or multiplier is clamped to one.
    #[must_use]
    pub const fn new(
        max_attempts: u32,
        base_delay_ms: u64,
        max_delay_ms: u64,
        multiplier: u32,
    ) -> Self {
        Self {
            max_attempts: if max_attempts == 0 { 1 } else { max_attempts },
            base_delay_ms,
            max_delay_ms,
            multiplier: if multiplier == 0 { 1 } else { multiplier },
        }
    }

    /// Number of attempts before a failure is reported as a canonical state.
    #[must_use]
    pub const fn max_attempts(&self) -> u32 {
        self.max_attempts
    }

    /// Delay for a zero-based retry index, saturating at the configured cap.
    #[must_use]
    pub fn delay_for_attempt(&self, attempt: u32) -> u64 {
        let factor = self.multiplier.saturating_pow(attempt);
        self.base_delay_ms
            .saturating_mul(u64::from(factor))
            .min(self.max_delay_ms)
    }
}

/// Maps a source failure onto a degraded canonical state.
#[must_use]
pub fn failure_state(error: &StatusError) -> CanonicalState {
    match error {
        StatusError::Timeout => CanonicalState::Disconnected,
        StatusError::Unauthorized
        | StatusError::Unavailable
        | StatusError::InvalidConfig { .. } => CanonicalState::Unavailable,
    }
}

/// Tracks consecutive failures so backoff stays bounded and never overflows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RetryState {
    consecutive_failures: u32,
}

impl RetryState {
    /// Number of consecutive failures recorded so far.
    #[must_use]
    pub const fn consecutive_failures(&self) -> u32 {
        self.consecutive_failures
    }

    /// Delay to apply for the next retry under `policy`.
    #[must_use]
    pub fn next_delay_ms(&self, policy: RetryPolicy) -> u64 {
        policy.delay_for_attempt(self.consecutive_failures)
    }

    /// Records one more failure, saturating instead of overflowing.
    pub fn record_failure(&mut self) {
        self.consecutive_failures = self.consecutive_failures.saturating_add(1);
    }

    /// Clears the failure streak after a successful query.
    pub fn reset(&mut self) {
        self.consecutive_failures = 0;
    }

    /// Whether the attempt budget is spent under `policy`.
    #[must_use]
    pub const fn exhausted(&self, policy: RetryPolicy) -> bool {
        self.consecutive_failures >= policy.max_attempts
    }
}

#[cfg(test)]
mod tests {
    use crate::error::StatusError;
    use crate::model::CanonicalState;

    use super::{failure_state, RetryPolicy, RetryState};

    #[test]
    fn exponential_delay_is_bounded() {
        let policy = RetryPolicy::default();
        assert_eq!(policy.delay_for_attempt(0), 50);
        assert_eq!(policy.delay_for_attempt(1), 100);
        assert_eq!(policy.delay_for_attempt(2), 200);
        assert_eq!(policy.delay_for_attempt(3), 400);
        assert_eq!(policy.delay_for_attempt(4), 800);
        assert_eq!(policy.delay_for_attempt(u32::MAX), 800);
    }

    #[test]
    fn failures_map_to_unavailable_or_disconnected() {
        assert_eq!(
            failure_state(&StatusError::Timeout),
            CanonicalState::Disconnected
        );
        assert_eq!(
            failure_state(&StatusError::Unavailable),
            CanonicalState::Unavailable
        );
        assert_eq!(
            failure_state(&StatusError::Unauthorized),
            CanonicalState::Unavailable
        );
        assert_eq!(
            failure_state(&StatusError::InvalidConfig {
                detail: "bad".to_string()
            }),
            CanonicalState::Unavailable
        );
    }

    #[test]
    fn retry_state_is_bounded_and_resets() {
        let policy = RetryPolicy::default();
        let mut state = RetryState::default();
        assert!(!state.exhausted(policy));
        for _ in 0..10 {
            state.record_failure();
        }
        assert_eq!(state.consecutive_failures(), 10);
        assert!(state.exhausted(policy));
        assert_eq!(state.next_delay_ms(policy), 800);
        state.reset();
        assert_eq!(state.consecutive_failures(), 0);
        assert!(!state.exhausted(policy));
    }
}
