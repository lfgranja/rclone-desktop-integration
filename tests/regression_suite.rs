//! SC-008: three consecutive runs of the core pipeline must agree.
//!
//! The suite feeds the same deterministic inputs through the canonical status
//! pipeline and the overlay projection three times and requires identical
//! outputs; any divergence is a functional regression even when each run
//! individually looks plausible.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use rclone_domain::service::{BatchCoalescer, PathClassifier, RetryPolicy, StatusService};
use rclone_domain::{CanonicalState, ManagedPath, PathStatus};
use rclone_infra::FakeStatusSource;
#[cfg(unix)]
use rclone_infra::OverlayProjectionPublisher;

const RUNS: usize = 3;
const NOW: u64 = 100;

/// Minimal executor: the fake source is always ready, so no runtime is needed.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    let mut future: Pin<Box<F>> = Box::pin(future);
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("fake status source must answer without pending"),
    }
}

fn paths() -> Vec<ManagedPath> {
    (0..120)
        .map(|index| ManagedPath::new(format!("/mnt/rclone/file-{index:03}.txt")))
        .collect()
}

fn state_for(index: usize) -> CanonicalState {
    CanonicalState::ALL[index % CanonicalState::ALL.len()]
}

fn pipeline_once() -> Vec<PathStatus> {
    let paths = paths();
    let source = FakeStatusSource::new(
        paths
            .iter()
            .enumerate()
            .map(|(index, path)| (path.clone(), state_for(index), Some(40))),
        7,
    );
    let classifier = PathClassifier::new(vec![(PathBuf::from("/mnt/rclone"), "mnt".to_owned())]);
    let service = StatusService::new(
        &source,
        &classifier,
        BatchCoalescer::default(),
        RetryPolicy::default(),
    );
    block_on(service.query(&paths, NOW)).into_statuses()
}

#[test]
fn status_pipeline_is_identical_across_three_runs() {
    let first = pipeline_once();
    assert!(!first.is_empty(), "the scenario must produce statuses");
    for run in 1..RUNS {
        assert_eq!(pipeline_once(), first, "run {run} diverged from run 0");
    }
}

// The projection writes into a Unix runtime directory through secure file
// modes; it is unavailable on non-Unix platforms by design.
#[cfg(unix)]
#[test]
fn overlay_projection_is_identical_across_three_runs() {
    let temp = tempfile::tempdir().expect("tempdir");
    let publisher = OverlayProjectionPublisher::new(
        temp.path().join("projection.json"),
        vec![PathBuf::from("/mnt/rclone")],
    )
    .with_ttl(60_000);
    let statuses = pipeline_once();

    let first = publisher.publish(&statuses, NOW).expect("first publish");
    assert!(
        !first.entries.is_empty(),
        "the scenario must produce projection entries"
    );
    for run in 1..RUNS {
        let next = publisher.publish(&statuses, NOW).expect("next publish");
        assert_eq!(next, first, "run {run} diverged from run 0");
    }
}
