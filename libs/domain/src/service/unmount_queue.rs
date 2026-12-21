#![allow(clippy::module_name_repetitions)]
//! Pure decision for the unmount gate (spec 015).
//!
//! The service never performs IO: the queue snapshot arrives as data and the
//! clock is injected, so the warning and drain decisions are deterministic.

use crate::model::VfsQueueSnapshot;

/// Default time the observed drain waits before offering the escape (spec 015).
pub const DRAIN_TIMEOUT_MS: u64 = 30_000;

/// What the unmount flow should do before proceeding (spec 015).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnmountPrompt {
    /// Nothing pending, or the queue is not observable: keep the native path.
    Proceed,
    /// Uploads pending: warn with the snapshot before unmounting.
    Warn,
}

/// Decides whether an unmount must warn (spec 015).
///
/// `None` means the queue is not observable (old daemon, cache off or an RC
/// error): never warn and never claim everything was saved.
#[must_use]
pub fn prompt_for(snapshot: Option<&VfsQueueSnapshot>) -> UnmountPrompt {
    match snapshot {
        Some(snapshot) if !snapshot.is_empty() => UnmountPrompt::Warn,
        _ => UnmountPrompt::Proceed,
    }
}

/// Outcome of one drain poll (spec 015).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrainTick {
    /// Uploads are still pending and the timeout is not reached.
    Continue,
    /// The queue is empty: the drain finished.
    Drained,
    /// The timeout expired: offer the escape.
    TimedOut,
}

/// One observed drain with a renewable timeout (spec 015).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrainSession {
    deadline_ms: u64,
    timeout_ms: u64,
}

impl DrainSession {
    /// Starts a drain at `now_ms` with the given timeout.
    #[must_use]
    pub fn new(now_ms: u64, timeout_ms: u64) -> Self {
        Self {
            deadline_ms: now_ms.saturating_add(timeout_ms),
            timeout_ms,
        }
    }

    /// Classifies one poll: an empty queue drains first, then the deadline.
    #[must_use]
    pub fn tick(&self, now_ms: u64, snapshot: &VfsQueueSnapshot) -> DrainTick {
        if snapshot.is_empty() {
            DrainTick::Drained
        } else if now_ms >= self.deadline_ms {
            DrainTick::TimedOut
        } else {
            DrainTick::Continue
        }
    }

    /// Renews the deadline from `now_ms` (the user chose to keep waiting).
    pub fn renew(&mut self, now_ms: u64) {
        // Never shorten the wait: a backwards clock must not expire the drain.
        self.deadline_ms = self
            .deadline_ms
            .max(now_ms.saturating_add(self.timeout_ms));
    }

    /// The configured timeout in milliseconds.
    #[must_use]
    pub const fn timeout_ms(&self) -> u64 {
        self.timeout_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::VfsQueueItem;

    fn snapshot(sizes: &[u64]) -> VfsQueueSnapshot {
        VfsQueueSnapshot::new(
            sizes
                .iter()
                .enumerate()
                .map(|(index, size)| {
                    VfsQueueItem::new(
                        i64::try_from(index).unwrap_or_default(),
                        format!("file-{index}.bin"),
                        *size,
                        0,
                        false,
                    )
                })
                .collect(),
        )
    }

    #[test]
    fn unobservable_or_empty_queue_proceeds() {
        assert_eq!(prompt_for(None), UnmountPrompt::Proceed);
        assert_eq!(prompt_for(Some(&snapshot(&[]))), UnmountPrompt::Proceed);
    }

    #[test]
    fn pending_uploads_warn() {
        assert_eq!(prompt_for(Some(&snapshot(&[6]))), UnmountPrompt::Warn);
    }

    #[test]
    fn totals_sum_saturating() {
        assert_eq!(snapshot(&[6, 4]).total_bytes(), 10);
        assert_eq!(snapshot(&[u64::MAX, 1]).total_bytes(), u64::MAX);
    }

    #[test]
    fn drain_waits_until_the_deadline_then_times_out() {
        let session = DrainSession::new(1_000, DRAIN_TIMEOUT_MS);
        assert_eq!(session.tick(1_001, &snapshot(&[6])), DrainTick::Continue);
        assert_eq!(
            session.tick(1_000 + DRAIN_TIMEOUT_MS, &snapshot(&[6])),
            DrainTick::TimedOut
        );
    }

    #[test]
    fn drained_wins_over_the_deadline() {
        let session = DrainSession::new(1_000, DRAIN_TIMEOUT_MS);
        assert_eq!(
            session.tick(1_000 + DRAIN_TIMEOUT_MS + 5, &snapshot(&[])),
            DrainTick::Drained
        );
    }

    #[test]
    fn renew_restarts_the_timeout() {
        let mut session = DrainSession::new(1_000, DRAIN_TIMEOUT_MS);
        let late = 1_000 + DRAIN_TIMEOUT_MS - 1;
        session.renew(late);
        assert_eq!(session.tick(late + 1, &snapshot(&[6])), DrainTick::Continue);
        assert_eq!(session.timeout_ms(), DRAIN_TIMEOUT_MS);
    }
}
