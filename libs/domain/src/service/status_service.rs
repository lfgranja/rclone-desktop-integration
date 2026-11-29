//! Coordinates classification, batching and bounded retries for callers.
//!
//! The service is used by both the future status panel and the overlay
//! adapters. It never touches IO itself: it plans work, delegates queries to a
//! [`crate::ports::StatusSource`] and presents only current observations.

use crate::model::{CanonicalState, ManagedPath, PathStatus};
use crate::ports::StatusSource;

use super::batch_coalescer::{BatchCoalescer, BatchPlan};
use super::degradation::{self, RetryPolicy, RetryState};
use super::path_classifier::PathClassifier;

/// Composes the pure services consumed by the panel and the overlays.
pub struct StatusService<'a, S> {
    source: &'a S,
    classifier: &'a PathClassifier,
    coalescer: BatchCoalescer,
    policy: RetryPolicy,
}

/// Outcome of one query cycle: safe-to-present statuses and retry delays.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct QueryReport {
    statuses: Vec<PathStatus>,
    retry_delays_ms: Vec<u64>,
}

impl QueryReport {
    /// Statuses that may be presented as current at the requested tick.
    #[must_use]
    pub fn statuses(&self) -> &[PathStatus] {
        &self.statuses
    }

    /// Backoff delays produced by retries; the runtime decides how to wait.
    #[must_use]
    pub fn retry_delays_ms(&self) -> &[u64] {
        &self.retry_delays_ms
    }

    /// Consumes the report and yields the safe-to-present statuses.
    #[must_use]
    pub fn into_statuses(self) -> Vec<PathStatus> {
        self.statuses
    }
}

impl<'a, S: StatusSource> StatusService<'a, S> {
    /// Builds a service over a source, classifier, coalescer and retry policy.
    #[must_use]
    pub fn new(
        source: &'a S,
        classifier: &'a PathClassifier,
        coalescer: BatchCoalescer,
        policy: RetryPolicy,
    ) -> Self {
        Self {
            source,
            classifier,
            coalescer,
            policy,
        }
    }

    /// Plans one cycle for the managed subset of `visible`, without IO.
    #[must_use]
    pub fn plan(&self, visible: &[ManagedPath]) -> BatchPlan {
        let managed: Vec<ManagedPath> = visible
            .iter()
            .filter(|path| self.classifier.is_managed(path.as_path()))
            .cloned()
            .collect();
        self.coalescer.plan_cycle(&managed)
    }

    /// Filters observations through the classifier and the staleness rule.
    #[must_use]
    pub fn present(&self, statuses: Vec<PathStatus>, now: u64) -> Vec<PathStatus> {
        present_current(statuses, self.classifier, now)
    }

    /// Queries with bounded retries, mapping exhausted failures to degraded
    /// states. No panic is possible: retries are counted with saturating math.
    pub async fn query(&self, visible: &[ManagedPath], now: u64) -> QueryReport {
        let plan = self.plan(visible);
        let mut report = QueryReport::default();

        for batch in plan.into_batches() {
            let mut retry = RetryState::default();
            loop {
                match self.source.query(&batch).await {
                    Ok(statuses) => {
                        retry.reset();
                        report.statuses.extend(self.present(statuses, now));
                        break;
                    }
                    Err(error) => {
                        retry.record_failure();
                        if retry.exhausted(self.policy) {
                            let state = degradation::failure_state(&error);
                            for path in &batch {
                                report.statuses.push(synthetic_status(path, state, now));
                            }
                            break;
                        }
                        report
                            .retry_delays_ms
                            .push(retry.next_delay_ms(self.policy));
                    }
                }
            }
        }
        report
    }
}

/// Drops stale, future and unmanaged observations at tick `now`.
///
/// Every returned status satisfies `current_state_as_of(now).is_some()`, so a
/// stale observation can never be shown as current.
#[must_use]
pub fn present_current(
    statuses: Vec<PathStatus>,
    classifier: &PathClassifier,
    now: u64,
) -> Vec<PathStatus> {
    statuses
        .into_iter()
        .filter(|status| status.is_current_as_of(now))
        .filter(|status| classifier.is_managed(status.path().as_path()))
        .collect()
}

/// Builds a current, percentage-free status for a degraded path.
fn synthetic_status(path: &ManagedPath, state: CanonicalState, now: u64) -> PathStatus {
    PathStatus::with_observation(path.clone(), "", state, None, now, false, 0)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::model::{CanonicalState, ManagedPath, PathStatus};
    use crate::service::path_classifier::PathClassifier;

    use super::{present_current, synthetic_status};

    fn classifier() -> PathClassifier {
        PathClassifier::new(vec![(PathBuf::from("/mnt/drive"), "drive".to_string())])
    }

    #[test]
    fn stale_observations_are_never_presented_as_current() {
        let c = classifier();
        let managed = ManagedPath::new("/mnt/drive/file.txt");
        let current = PathStatus::with_observation(
            managed.clone(),
            "drive",
            CanonicalState::Uploading,
            Some(40),
            10,
            false,
            3,
        );
        let stale = PathStatus::with_observation(
            managed.clone(),
            "drive",
            CanonicalState::Uploading,
            Some(90),
            10,
            true,
            3,
        );
        let future = PathStatus::with_observation(
            managed.clone(),
            "drive",
            CanonicalState::LocalAvailable,
            None,
            100,
            false,
            4,
        );
        let unmanaged = PathStatus::with_observation(
            ManagedPath::new("/etc/passwd"),
            "",
            CanonicalState::LocalAvailable,
            None,
            10,
            false,
            1,
        );

        let presented = present_current(vec![current, stale, future, unmanaged], &c, 10);

        assert_eq!(presented.len(), 1);
        assert_eq!(presented[0].path(), &managed);
        assert_eq!(
            presented[0].current_state_as_of(10),
            Some(CanonicalState::Uploading)
        );
        assert!(presented
            .iter()
            .all(|status| status.current_state_as_of(10).is_some()));
    }

    #[test]
    fn degraded_status_is_current_and_carries_no_progress() {
        let status = synthetic_status(
            &ManagedPath::new("/mnt/drive/a.txt"),
            CanonicalState::Unavailable,
            5,
        );
        assert_eq!(
            status.current_state_as_of(5),
            Some(CanonicalState::Unavailable)
        );
        assert_eq!(status.percentage(), None);
        assert!(!status.stale());
    }
}
