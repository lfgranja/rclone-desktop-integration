//! Coordinates classification, batching and bounded retries for callers.
//!
//! The service is used by both the future status panel and the overlay
//! adapters. It never touches IO itself: it plans work, delegates queries to a
//! [`crate::ports::StatusSource`] and presents only current observations.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::model::{CanonicalState, ManagedPath, PathCandidate, PathStatus};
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
    last_generation: Arc<AtomicU64>,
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
        Self::new_with_generation(
            source,
            classifier,
            coalescer,
            policy,
            Arc::new(AtomicU64::new(0)),
        )
    }

    /// Builds a service whose generation allocator is shared across instances.
    #[must_use]
    pub fn new_with_generation(
        source: &'a S,
        classifier: &'a PathClassifier,
        coalescer: BatchCoalescer,
        policy: RetryPolicy,
        last_generation: Arc<AtomicU64>,
    ) -> Self {
        Self {
            source,
            classifier,
            coalescer,
            policy,
            last_generation,
        }
    }

    /// Plans one cycle for the managed subset of `visible`, without IO.
    #[must_use]
    pub fn plan(&self, visible: &[ManagedPath]) -> BatchPlan {
        let candidates: Vec<PathCandidate> =
            visible.iter().map(PathCandidate::from_managed).collect();
        self.plan_candidates(&candidates)
    }

    /// Plans one cycle for candidate paths, including symlink targets.
    #[must_use]
    pub fn plan_candidates(&self, visible: &[PathCandidate]) -> BatchPlan {
        let managed: Vec<ManagedPath> = visible
            .iter()
            .filter(|candidate| self.classifier.manages_candidate(candidate))
            .map(|candidate| candidate.path().clone())
            .collect();
        self.coalescer.plan_cycle(&managed)
    }

    /// Filters observations through the classifier and the staleness rule.
    #[must_use]
    pub fn present(&self, statuses: Vec<PathStatus>, now: u64) -> Vec<PathStatus> {
        present_current(statuses, self.classifier, now)
    }

    /// Queries with bounded retries, mapping exhausted failures to degraded
    /// states. One retry streak spans every batch in the cycle: a successful
    /// batch resets it, so a later failure starts with the first delay again.
    /// No panic is possible: retries are counted with saturating math.
    pub async fn query(&self, visible: &[ManagedPath], now: u64) -> QueryReport {
        let candidates: Vec<PathCandidate> =
            visible.iter().map(PathCandidate::from_managed).collect();
        self.query_candidates(&candidates, now).await
    }

    /// Same cycle as [`Self::query`] for callers that can supply the raw text
    /// of a symlink target. Resolution stays inside the IO-free domain.
    pub async fn query_candidates(&self, visible: &[PathCandidate], now: u64) -> QueryReport {
        let plan = self.plan_candidates(visible);
        let mut report = QueryReport::default();
        let mut retry = RetryState::default();

        for batch in plan.into_batches() {
            loop {
                match self.source.query(&batch).await {
                    Ok(statuses) => {
                        let observed = statuses
                            .iter()
                            .map(PathStatus::generation)
                            .max()
                            .unwrap_or(0);
                        self.last_generation.fetch_max(observed, Ordering::Relaxed);
                        retry.reset();
                        report.statuses.extend(self.present(statuses, now));
                        break;
                    }
                    Err(error) => {
                        retry.record_failure();
                        if retry.exhausted(self.policy) {
                            let state = degradation::failure_state(&error);
                            let generation = self.allocate_generation();
                            for path in &batch {
                                report
                                    .statuses
                                    .push(synthetic_status(path, state, now, generation));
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

        // FR-014/FR-015: an unmanaged candidate is classified once, never queried.
        let unmanaged_generation = self.allocate_generation();
        let mut seen: HashSet<ManagedPath> = HashSet::new();
        for candidate in visible
            .iter()
            .filter(|candidate| !self.classifier.manages_candidate(candidate))
        {
            let path = candidate.path();
            if seen.insert(path.clone()) {
                report.statuses.push(synthetic_status(
                    path,
                    CanonicalState::Unmanaged,
                    now,
                    unmanaged_generation,
                ));
            }
        }
        report
    }

    /// Allocates a generation strictly greater than every generation recorded
    /// so far. The compare-exchange loop keeps concurrent allocations distinct;
    /// saturating math makes `u64::MAX` a safe terminal value.
    fn allocate_generation(&self) -> u64 {
        let mut last = self.last_generation.load(Ordering::Relaxed);
        loop {
            let next = last.saturating_add(1);
            match self.last_generation.compare_exchange_weak(
                last,
                next,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return next,
                Err(observed) => last = observed,
            }
        }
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
fn synthetic_status(
    path: &ManagedPath,
    state: CanonicalState,
    now: u64,
    generation: u64,
) -> PathStatus {
    PathStatus::with_observation(path.clone(), "", state, None, now, false, generation)
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::path::{Path, PathBuf};
    use std::pin::Pin;
    use std::sync::atomic::AtomicU64;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::task::{Context, Poll, Waker};

    use crate::error::StatusError;
    use crate::model::{CanonicalState, ManagedPath, PathCandidate, PathStatus};
    use crate::ports::StatusSource;
    use crate::service::batch_coalescer::BatchCoalescer;
    use crate::service::degradation::RetryPolicy;
    use crate::service::path_classifier::PathClassifier;

    use super::{present_current, synthetic_status, StatusService};

    /// Minimal executor: every fake answers without pending.
    fn block_on<F: Future>(future: F) -> F::Output {
        let mut context = Context::from_waker(Waker::noop());
        let mut future: Pin<Box<F>> = Box::pin(future);
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("fake status source must answer without pending"),
        }
    }

    fn classifier() -> PathClassifier {
        PathClassifier::new(vec![(PathBuf::from("/mnt/drive"), "drive".to_string())])
    }

    /// `StatusError` is not `Clone`, so fakes store only the constructible kinds.
    enum Failure {
        Unavailable,
        Timeout,
    }

    impl Failure {
        fn error(&self) -> StatusError {
            match self {
                Self::Unavailable => StatusError::Unavailable,
                Self::Timeout => StatusError::Timeout,
            }
        }
    }

    enum Behavior {
        AlwaysErr(Failure),
        /// Zero-based call indices that fail before the source answers with paths.
        FailThenOk {
            failures: &'static [usize],
            error: Failure,
        },
        /// Answers with `replies` on the first call, then always fails.
        RepliesThenErr {
            replies: Vec<PathStatus>,
            error: Failure,
        },
        Replies(Vec<PathStatus>),
    }

    struct CountingSource {
        behavior: Behavior,
        calls: AtomicUsize,
    }

    impl CountingSource {
        fn new(behavior: Behavior) -> Self {
            Self {
                behavior,
                calls: AtomicUsize::new(0),
            }
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl StatusSource for CountingSource {
        async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
            let call = self.calls.fetch_add(1, Ordering::SeqCst);
            std::future::ready(match &self.behavior {
                Behavior::RepliesThenErr { replies, .. } if call == 0 => Ok(replies.clone()),
                Behavior::AlwaysErr(error) | Behavior::RepliesThenErr { error, .. } => {
                    Err(error.error())
                }
                Behavior::FailThenOk { failures, error } if failures.contains(&call) => {
                    Err(error.error())
                }
                Behavior::FailThenOk { .. } => Ok(paths
                    .iter()
                    .map(|path| {
                        PathStatus::new(path.clone(), CanonicalState::LocalAvailable, None, 1)
                    })
                    .collect()),
                Behavior::Replies(replies) => Ok(replies.clone()),
            })
            .await
        }
    }

    #[test]
    fn query_emits_degraded_status_after_exhausted_retries() {
        const NOW: u64 = 7;
        let source = CountingSource::new(Behavior::AlwaysErr(Failure::Unavailable));
        let c = classifier();
        let policy = RetryPolicy::new(3, 5, 20, 2);
        let service = StatusService::new(&source, &c, BatchCoalescer::default(), policy);
        let first = ManagedPath::new("/mnt/drive/a.txt");
        let second = ManagedPath::new("/mnt/drive/b.txt");

        let report = block_on(service.query(&[first.clone(), second.clone()], NOW));

        // One batch, three attempts, two scheduled retries: the budget is bounded.
        assert_eq!(source.calls(), 3);
        assert_eq!(report.retry_delays_ms().len(), 2);
        assert!(report
            .retry_delays_ms()
            .iter()
            .all(|delay| *delay <= policy.delay_for_attempt(3)));
        assert_eq!(report.statuses().len(), 2);
        assert!(report.statuses().iter().all(|status| {
            status.current_state_as_of(NOW) == Some(CanonicalState::Unavailable)
                && status.percentage().is_none()
        }));
    }

    #[test]
    fn shared_generation_allocator_keeps_degraded_states_monotonic() {
        const NOW: u64 = 7;
        let source = CountingSource::new(Behavior::AlwaysErr(Failure::Unavailable));
        let c = classifier();
        let policy = RetryPolicy::new(3, 5, 20, 2);
        let generation = Arc::new(AtomicU64::new(0));
        let path = ManagedPath::new("/mnt/drive/a.txt");

        let first = StatusService::new_with_generation(
            &source,
            &c,
            BatchCoalescer::default(),
            policy,
            Arc::clone(&generation),
        );
        let second = StatusService::new_with_generation(
            &source,
            &c,
            BatchCoalescer::default(),
            policy,
            Arc::clone(&generation),
        );

        let first_report = block_on(first.query(std::slice::from_ref(&path), NOW));
        let second_report = block_on(second.query(std::slice::from_ref(&path), NOW));

        let first_generation = first_report.statuses()[0].generation();
        let second_generation = second_report.statuses()[0].generation();
        assert!(second_generation > first_generation);
    }

    #[test]
    fn outside_mount_path_is_reported_as_unmanaged_without_query() {
        const NOW: u64 = 7;
        let source = CountingSource::new(Behavior::Replies(Vec::new()));
        let c = classifier();
        let policy = RetryPolicy::new(3, 5, 20, 2);
        let service = StatusService::new(&source, &c, BatchCoalescer::default(), policy);
        let outside = ManagedPath::new("/etc/passwd");

        let report = block_on(service.query(std::slice::from_ref(&outside), NOW));

        assert_eq!(source.calls(), 0);
        assert_eq!(report.statuses().len(), 1);
        assert_eq!(report.statuses()[0].path().as_path(), outside.as_path());
        assert_eq!(report.statuses()[0].state(), CanonicalState::Unmanaged);
        assert_eq!(
            report.statuses()[0].current_state_as_of(NOW),
            Some(CanonicalState::Unmanaged)
        );
    }

    #[test]
    fn escaping_symlink_is_unmanaged_without_source_query() {
        const NOW: u64 = 7;
        let source = CountingSource::new(Behavior::Replies(Vec::new()));
        let c = classifier();
        let policy = RetryPolicy::new(3, 5, 20, 2);
        let service = StatusService::new(&source, &c, BatchCoalescer::default(), policy);
        let link = PathCandidate::with_symlink_target("/mnt/drive/shortcut", "../../etc/passwd");

        let report = block_on(service.query_candidates(std::slice::from_ref(&link), NOW));

        assert_eq!(source.calls(), 0);
        assert_eq!(report.statuses().len(), 1);
        assert_eq!(
            report.statuses()[0].path().as_path(),
            Path::new("/mnt/drive/shortcut")
        );
        assert_eq!(report.statuses()[0].state(), CanonicalState::Unmanaged);
        assert_eq!(
            report.statuses()[0].current_state_as_of(NOW),
            Some(CanonicalState::Unmanaged)
        );
    }

    #[test]
    fn repeated_unmanaged_paths_emit_one_status() {
        const NOW: u64 = 7;
        let source = CountingSource::new(Behavior::Replies(Vec::new()));
        let c = classifier();
        let policy = RetryPolicy::new(3, 5, 20, 2);
        let service = StatusService::new(&source, &c, BatchCoalescer::default(), policy);
        let outside = ManagedPath::new("/etc/passwd");

        let report = block_on(service.query(&[outside.clone(), outside], NOW));

        assert_eq!(source.calls(), 0);
        assert_eq!(report.statuses().len(), 1);
        assert_eq!(report.statuses()[0].state(), CanonicalState::Unmanaged);
    }

    #[test]
    fn textually_distinct_unmanaged_paths_emit_one_status() {
        const NOW: u64 = 7;
        let source = CountingSource::new(Behavior::Replies(Vec::new()));
        let c = classifier();
        let policy = RetryPolicy::new(3, 5, 20, 2);
        let service = StatusService::new(&source, &c, BatchCoalescer::default(), policy);
        let first = ManagedPath::new("/etc/passwd");
        let second = ManagedPath::new("/etc/./passwd");

        let report = block_on(service.query(&[first, second], NOW));

        assert_eq!(source.calls(), 0);
        assert_eq!(report.statuses().len(), 1);
        assert_eq!(report.statuses()[0].state(), CanonicalState::Unmanaged);
    }

    #[test]
    fn query_maps_timeout_to_disconnected() {
        const NOW: u64 = 3;
        let source = CountingSource::new(Behavior::AlwaysErr(Failure::Timeout));
        let c = classifier();
        let policy = RetryPolicy::new(2, 5, 20, 2);
        let service = StatusService::new(&source, &c, BatchCoalescer::default(), policy);
        let path = ManagedPath::new("/mnt/drive/file.txt");

        let report = block_on(service.query(std::slice::from_ref(&path), NOW));

        assert_eq!(source.calls(), 2);
        assert_eq!(report.retry_delays_ms().len(), 1);
        assert_eq!(report.statuses().len(), 1);
        assert_eq!(
            report.statuses()[0].current_state_as_of(NOW),
            Some(CanonicalState::Disconnected)
        );
        assert_eq!(report.statuses()[0].percentage(), None);
    }

    #[test]
    fn query_resets_retry_streak_after_success() {
        const NOW: u64 = 10;
        // Two single-path batches: each fails once, then succeeds.
        let source = CountingSource::new(Behavior::FailThenOk {
            failures: &[0, 2],
            error: Failure::Unavailable,
        });
        let c = classifier();
        let policy = RetryPolicy::new(3, 5, 20, 2);
        let service = StatusService::new(&source, &c, BatchCoalescer::new(1, 4), policy);
        let first = ManagedPath::new("/mnt/drive/a.txt");
        let second = ManagedPath::new("/mnt/drive/b.txt");

        let report = block_on(service.query(&[first.clone(), second.clone()], NOW));

        assert_eq!(source.calls(), 4);
        assert_eq!(report.statuses().len(), 2);
        assert!(report
            .statuses()
            .iter()
            .all(|status| status.state() == CanonicalState::LocalAvailable));
        // The streak is shared across batches; the success in between must
        // reset it so the later failure pays the first delay again.
        let first_delay = policy.delay_for_attempt(1);
        assert_eq!(report.retry_delays_ms(), &[first_delay, first_delay][..]);
    }

    #[test]
    fn retry_streak_is_shared_and_reset_across_batches() {
        const NOW: u64 = 10;
        // Batch 1 fails twice then succeeds; batch 2 fails once then succeeds.
        let source = CountingSource::new(Behavior::FailThenOk {
            failures: &[0, 1, 3],
            error: Failure::Unavailable,
        });
        let c = classifier();
        let policy = RetryPolicy::new(4, 5, 1_000, 2);
        let service = StatusService::new(&source, &c, BatchCoalescer::new(1, 4), policy);
        let first = ManagedPath::new("/mnt/drive/a.txt");
        let second = ManagedPath::new("/mnt/drive/b.txt");

        let report = block_on(service.query(&[first.clone(), second.clone()], NOW));

        assert_eq!(source.calls(), 5);
        assert_eq!(report.statuses().len(), 2);
        // Without reset the third delay would compound to attempt 3 (40ms).
        assert_eq!(
            report.retry_delays_ms(),
            &[
                policy.delay_for_attempt(1),
                policy.delay_for_attempt(2),
                policy.delay_for_attempt(1),
            ][..],
        );
    }

    #[test]
    fn query_suppresses_stale_and_future_observations() {
        const NOW: u64 = 10;
        let path = ManagedPath::new("/mnt/drive/file.txt");
        let current = PathStatus::with_observation(
            path.clone(),
            "drive",
            CanonicalState::Uploading,
            Some(40),
            NOW,
            false,
            3,
        );
        let stale = PathStatus::with_observation(
            path.clone(),
            "drive",
            CanonicalState::Uploading,
            Some(90),
            NOW,
            true,
            3,
        );
        let future = PathStatus::with_observation(
            path.clone(),
            "drive",
            CanonicalState::LocalAvailable,
            None,
            NOW + 1,
            false,
            4,
        );
        let source = CountingSource::new(Behavior::Replies(vec![stale, future, current.clone()]));
        let c = classifier();
        let service = StatusService::new(
            &source,
            &c,
            BatchCoalescer::default(),
            RetryPolicy::default(),
        );

        let report = block_on(service.query(std::slice::from_ref(&path), NOW));

        assert_eq!(source.calls(), 1);
        assert_eq!(report.statuses(), std::slice::from_ref(&current));
        assert_eq!(report.retry_delays_ms().first(), None);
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
            0,
        );
        assert_eq!(
            status.current_state_as_of(5),
            Some(CanonicalState::Unavailable)
        );
        assert_eq!(status.percentage(), None);
        assert!(!status.stale());
    }

    #[test]
    fn degraded_generation_advances_past_last_successful_observation() {
        const NOW: u64 = 7;
        const GENERATION: u64 = 42;
        let path = ManagedPath::new("/mnt/drive/a.txt");
        let c = classifier();
        let policy = RetryPolicy::new(3, 5, 20, 2);

        let source = CountingSource::new(Behavior::RepliesThenErr {
            replies: vec![PathStatus::new(
                path.clone(),
                CanonicalState::LocalAvailable,
                None,
                GENERATION,
            )],
            error: Failure::Unavailable,
        });
        let service = StatusService::new(&source, &c, BatchCoalescer::default(), policy);
        let observed = block_on(service.query(std::slice::from_ref(&path), NOW));
        assert_eq!(observed.statuses().len(), 1);
        assert_eq!(observed.statuses()[0].generation(), GENERATION);

        let degraded = block_on(service.query(std::slice::from_ref(&path), NOW));
        assert_eq!(degraded.statuses().len(), 1);
        let generation = degraded.statuses()[0].generation();
        assert!(
            generation > GENERATION,
            "degraded generation {generation} must exceed the last successful generation {GENERATION}"
        );
    }
}
