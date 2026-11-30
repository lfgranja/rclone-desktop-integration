//! Deterministic bind/auth and query-coalescing matrix for the RC adapter.
//!
//! RED was captured with this target missing (`cargo test -p rclone-infra
//! --test rc_bind_auth_matrix`, rc=101). Everything here uses only `std`,
//! `rclone_domain` and `rclone_infra`: no async runtime, socket, filesystem,
//! credential or network. Non-loopback endpoints are rejected by the adapter
//! before any IO, and the scale case counts `StatusSource` calls directly.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use rclone_domain::service::{BatchCoalescer, RetryPolicy, StatusService};
use rclone_domain::{
    BindMode, CanonicalState, ManagedPath, PathClassifier, PathStatus, RcConfig, StatusError,
    StatusSource,
};
use rclone_infra::{HttpRcClient, RcContractConfig};

/// Polls a future on the current thread, yielding while it is pending.
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    let mut future: Pin<Box<F>> = Box::pin(future);

    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

/// Echoes one current status per requested path and records the query shape.
#[derive(Default)]
struct CountingSource {
    calls: AtomicUsize,
    largest_batch: AtomicUsize,
    queried_paths: AtomicUsize,
}

impl CountingSource {
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }

    fn largest_batch(&self) -> usize {
        self.largest_batch.load(Ordering::SeqCst)
    }

    fn queried_paths(&self) -> usize {
        self.queried_paths.load(Ordering::SeqCst)
    }
}

impl StatusSource for CountingSource {
    async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.largest_batch.fetch_max(paths.len(), Ordering::SeqCst);
        self.queried_paths.fetch_add(paths.len(), Ordering::SeqCst);
        std::future::ready(Ok(paths
            .iter()
            .map(|path| PathStatus::new(path.clone(), CanonicalState::LocalAvailable, None, 1))
            .collect()))
        .await
    }
}

#[test]
fn authenticated_loopback_config_validates() {
    for endpoint in [
        "http://127.0.0.1:5572",
        "http://[::1]:5572",
        "localhost:5572",
    ] {
        let config = RcConfig::new(endpoint, BindMode::AuthenticatedLoopback, true);

        assert!(config.is_loopback(), "endpoint {endpoint} must be loopback");
        assert_eq!(config.bind(), BindMode::AuthenticatedLoopback);
        assert!(config.auth_required());
        assert_eq!(config.validate(), Ok(()));
    }
}

#[test]
fn non_loopback_endpoint_with_authenticated_loopback_policy_is_rejected_before_io() {
    // Authentication does not authorize a non-loopback RC bind. The domain
    // policy check passes on its own, so the adapter must reject the endpoint
    // before parsing it or opening a socket. The address is a documentation
    // range and is never contacted.
    let config = RcConfig::new(
        "http://192.0.2.10:5572",
        BindMode::AuthenticatedLoopback,
        true,
    );

    assert_eq!(config.bind(), BindMode::AuthenticatedLoopback);
    assert!(config.auth_required());
    assert!(!config.is_loopback());
    assert_eq!(config.validate(), Ok(()));

    // Empty credentials: no secret material is created or transmitted.
    let client = HttpRcClient::new(config, "", "", RcContractConfig::Fork);
    let paths = [ManagedPath::new("/mnt/drive/file.txt")];
    let result = block_on(StatusSource::query(&client, &paths));

    match result {
        Err(StatusError::InvalidConfig { detail }) => {
            assert!(
                !detail.contains("192.0.2.10"),
                "endpoint leaked into error detail"
            );
        }
        other => panic!("non-loopback endpoint must be rejected before IO, got {other:?}"),
    }
}

#[test]
fn ten_thousand_paths_are_answered_in_at_most_four_bounded_batches() {
    const PATH_COUNT: usize = 10_000;
    const MOUNT_ROOT: &str = "/mnt/drive";

    let paths: Vec<ManagedPath> = (0..PATH_COUNT)
        .map(|index| ManagedPath::new(format!("{MOUNT_ROOT}/file-{index:05}.txt")))
        .collect();

    let source = CountingSource::default();
    let classifier = PathClassifier::new(vec![(PathBuf::from(MOUNT_ROOT), "drive".to_owned())]);
    let service = StatusService::new(
        &source,
        &classifier,
        BatchCoalescer::default(),
        RetryPolicy::default(),
    );

    let report = block_on(service.query(&paths, 1));

    let calls = source.calls();
    assert!(
        calls <= 4,
        "a cycle may issue at most four queries, got {calls}"
    );
    assert!(calls < PATH_COUNT, "a query per file is forbidden");
    assert!(
        source.largest_batch() <= 50,
        "every batch must hold at most 50 paths, largest was {}",
        source.largest_batch()
    );

    let queried = source.queried_paths();
    assert!(
        queried <= 200,
        "the four bounded batches cover at most 200 paths"
    );
    assert!(queried < PATH_COUNT, "no query sweep across 10.000 paths");
    assert_eq!(
        report.statuses().len(),
        queried,
        "every queried path gets exactly one status"
    );
    assert!(
        report
            .statuses()
            .iter()
            .all(|status| classifier.is_managed(status.path().as_path())),
        "all answers must belong to the single configured mount"
    );
    assert!(
        report.retry_delays_ms().is_empty(),
        "no source failure expected"
    );
}
