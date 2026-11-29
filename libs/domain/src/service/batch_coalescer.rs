//! Bounded coalescing of visible paths into status queries.
//!
//! One query is issued per 50 visible entries and at most four queries are
//! planned per cycle; the remaining entries are deferred to the next cycle.

use std::collections::HashSet;

use crate::model::ManagedPath;

/// Coalesces visible paths into a bounded number of queries per cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchCoalescer {
    max_batch_size: usize,
    max_batches_per_cycle: usize,
}

impl Default for BatchCoalescer {
    fn default() -> Self {
        Self::default_limits()
    }
}

impl BatchCoalescer {
    /// The normative limits: one query per 50 entries, four queries per cycle.
    #[must_use]
    pub const fn default_limits() -> Self {
        Self {
            max_batch_size: 50,
            max_batches_per_cycle: 4,
        }
    }

    /// Creates a coalescer with explicit limits; a zero batch size is clamped
    /// to one so that chunking can never panic.
    #[must_use]
    pub const fn new(max_batch_size: usize, max_batches_per_cycle: usize) -> Self {
        Self {
            max_batch_size: if max_batch_size == 0 {
                1
            } else {
                max_batch_size
            },
            max_batches_per_cycle,
        }
    }

    /// Maximum number of visible entries folded into a single query.
    #[must_use]
    pub const fn max_batch_size(&self) -> usize {
        self.max_batch_size
    }

    /// Maximum number of queries planned in one cycle.
    #[must_use]
    pub const fn max_batches_per_cycle(&self) -> usize {
        self.max_batches_per_cycle
    }

    /// Plans one cycle: deduplicated batches plus the deferred remainder.
    #[must_use]
    pub fn plan_cycle(&self, visible: &[ManagedPath]) -> BatchPlan {
        let mut unique: Vec<ManagedPath> = Vec::with_capacity(visible.len());
        let mut seen: HashSet<ManagedPath> = HashSet::with_capacity(visible.len());
        for path in visible {
            let owned = path.clone();
            if seen.insert(owned.clone()) {
                unique.push(owned);
            }
        }

        let mut batches = Vec::with_capacity(self.max_batches_per_cycle);
        let mut deferred = Vec::new();
        for chunk in unique.chunks(self.max_batch_size) {
            if batches.len() < self.max_batches_per_cycle {
                batches.push(chunk.to_vec());
            } else {
                deferred.extend_from_slice(chunk);
            }
        }
        BatchPlan { batches, deferred }
    }
}

/// The batches to query now and the entries to carry into the next cycle.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BatchPlan {
    batches: Vec<Vec<ManagedPath>>,
    deferred: Vec<ManagedPath>,
}

impl BatchPlan {
    /// The batches planned for this cycle.
    #[must_use]
    pub fn batches(&self) -> &[Vec<ManagedPath>] {
        &self.batches
    }

    /// Entries deferred because the per-cycle cap was reached.
    #[must_use]
    pub fn deferred(&self) -> &[ManagedPath] {
        &self.deferred
    }

    /// Number of queries this cycle; never above the configured cap.
    #[must_use]
    pub fn query_count(&self) -> usize {
        self.batches.len()
    }

    /// Whether nothing was planned and nothing was deferred.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.batches.is_empty() && self.deferred.is_empty()
    }

    /// Consumes the plan and yields the query batches.
    #[must_use]
    pub fn into_batches(self) -> Vec<Vec<ManagedPath>> {
        self.batches
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::path::PathBuf;
    use std::pin::Pin;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll, Waker};

    use crate::error::StatusError;
    use crate::model::{CanonicalState, ManagedPath, PathStatus};
    use crate::ports::StatusSource;
    use crate::service::degradation::RetryPolicy;
    use crate::service::path_classifier::PathClassifier;
    use crate::service::status_service::StatusService;

    use super::BatchCoalescer;

    /// Minimal executor for sources that answer without pending.
    fn block_on<F: Future>(future: F) -> F::Output {
        let mut context = Context::from_waker(Waker::noop());
        let mut future: Pin<Box<F>> = Box::pin(future);
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("fake status source must answer without pending"),
        }
    }

    /// Echoes one status per requested path while recording source calls.
    #[derive(Default)]
    struct CountingSource {
        calls: AtomicUsize,
        largest_batch: AtomicUsize,
    }

    impl StatusSource for CountingSource {
        async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.largest_batch.fetch_max(paths.len(), Ordering::SeqCst);
            std::future::ready(Ok(paths
                .iter()
                .map(|path| PathStatus::new(path.clone(), CanonicalState::LocalAvailable, None, 1))
                .collect()))
            .await
        }
    }

    #[test]
    fn no_per_file_query_above_1000_entries() {
        let paths: Vec<ManagedPath> = (0..1000)
            .map(|i| ManagedPath::new(format!("/mnt/drive/file-{i:04}.txt")))
            .collect();

        let plan = BatchCoalescer::default().plan_cycle(&paths);

        // Four queries of 50 entries, never one query per file.
        assert_eq!(plan.query_count(), 4);
        assert!(plan.query_count() < paths.len());
        for batch in plan.batches() {
            assert_eq!(batch.len(), 50);
        }
        assert_eq!(plan.deferred().len(), 1000 - 4 * 50);
    }

    #[test]
    fn small_and_duplicate_inputs_are_coalesced() {
        let first = ManagedPath::new("/mnt/drive/a.txt");
        let second = ManagedPath::new("/mnt/drive/b.txt");
        let plan = BatchCoalescer::default().plan_cycle(&[first.clone(), first, second]);

        assert_eq!(plan.query_count(), 1);
        assert_eq!(plan.batches()[0].len(), 2);
        assert_eq!(plan.deferred().first(), None);
    }

    #[test]
    fn zero_batch_size_is_clamped_to_one() {
        let coalescer = BatchCoalescer::new(0, 0);
        assert_eq!(coalescer.max_batch_size(), 1);
        let paths = vec![ManagedPath::new("/mnt/drive/a.txt")];
        let plan = coalescer.plan_cycle(&paths);
        assert_eq!(plan.batches().first(), None);
        assert_eq!(plan.deferred().len(), 1);
    }

    #[test]
    fn ten_thousand_entries_stay_within_four_queries() {
        let paths: Vec<ManagedPath> = (0..10_000)
            .map(|i| ManagedPath::new(format!("/mnt/drive/file-{i:05}.txt")))
            .collect();

        let plan = BatchCoalescer::default().plan_cycle(&paths);

        // SC-007 scale: 10,000 entries cost four batched queries, never one per file.
        assert_eq!(plan.query_count(), 4);
        assert!(plan.query_count() < paths.len());
        for batch in plan.batches() {
            assert_eq!(batch.len(), 50);
        }
        assert_eq!(plan.deferred().len(), 9_800);
    }

    #[test]
    fn two_hundred_visible_entries_match_sc_007() {
        let paths: Vec<ManagedPath> = (0..200)
            .map(|i| ManagedPath::new(format!("/mnt/drive/file-{i:03}.txt")))
            .collect();

        let plan = BatchCoalescer::default().plan_cycle(&paths);

        assert_eq!(plan.query_count(), 4);
        assert_eq!(plan.batches().len(), 4);
        for batch in plan.batches() {
            assert_eq!(batch.len(), 50);
        }
        assert_eq!(plan.deferred().first(), None);
    }

    #[test]
    fn repeated_paths_are_deduplicated_at_sc_007_scale() {
        let paths: Vec<ManagedPath> = (0..10_000)
            .flat_map(|i| {
                let path = ManagedPath::new(format!("/mnt/drive/file-{i:05}.txt"));
                [path.clone(), path]
            })
            .collect();

        let plan = BatchCoalescer::default().plan_cycle(&paths);

        assert_eq!(plan.query_count(), 4);
        for batch in plan.batches() {
            assert_eq!(batch.len(), 50);
        }
        assert_eq!(plan.deferred().len(), 9_800);
    }

    #[test]
    fn query_sc_007_scale_issues_four_source_calls_not_one_per_file() {
        let paths: Vec<ManagedPath> = (0..10_000)
            .map(|i| ManagedPath::new(format!("/mnt/drive/file-{i:05}.txt")))
            .collect();
        let source = CountingSource::default();
        let classifier =
            PathClassifier::new(vec![(PathBuf::from("/mnt/drive"), "drive".to_string())]);
        let service = StatusService::new(
            &source,
            &classifier,
            BatchCoalescer::default(),
            RetryPolicy::default(),
        );

        let report = block_on(service.query(&paths, 1));

        // SC-007 end to end: four batched calls of 50, never one call per file.
        assert_eq!(source.calls.load(Ordering::SeqCst), 4);
        assert_eq!(source.largest_batch.load(Ordering::SeqCst), 50);
        assert_eq!(report.statuses().len(), 4 * 50);
        assert_eq!(report.retry_delays_ms().first(), None);
    }
}
