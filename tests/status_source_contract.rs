//! Contract suite: every adapter answers through the domain port with canonical states.

use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use rclone_domain::{CanonicalState, ManagedPath, StatusSource};
use rclone_infra::FakeStatusSource;

/// Minimal executor: the fake source is always ready, so no runtime is needed.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    let mut future: Pin<Box<F>> = Box::pin(future);
    match future.as_mut().poll(&mut context) {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("fake status source must answer without pending"),
    }
}

#[test]
fn fake_source_reports_every_canonical_state_with_bounded_percentage() {
    const GENERATION: u64 = 9;

    let paths: Vec<ManagedPath> = CanonicalState::ALL
        .iter()
        .enumerate()
        .map(|(index, _)| ManagedPath::new(format!("/mnt/rclone/status-{index}.txt")))
        .collect();

    let entries: Vec<_> = CanonicalState::ALL
        .iter()
        .zip(&paths)
        .map(|(state, path)| {
            // Out-of-range values exercise normalization for non-upload states.
            let raw = if state.is_upload() {
                Some(100)
            } else {
                Some(u8::MAX)
            };
            (path.clone(), *state, raw)
        })
        .collect();

    let source = FakeStatusSource::new(entries, GENERATION);
    let statuses = match block_on(source.query(&paths)) {
        Ok(statuses) => statuses,
        Err(error) => panic!("fake source is infallible: {error}"),
    };

    assert_eq!(statuses.len(), paths.len());
    for (status, (path, state)) in statuses.iter().zip(paths.iter().zip(CanonicalState::ALL)) {
        assert_eq!(status.path(), path);
        assert_eq!(status.state(), state);
        assert_eq!(status.generation(), GENERATION);
        assert!(status.has_valid_percentage());
        assert!(status.percentage().is_none_or(|value| value <= 100));
    }

    // Progress survives only for upload states; other states report none.
    assert_eq!(
        statuses[CanonicalState::PendingUpload as usize].percentage(),
        Some(100)
    );
    assert_eq!(
        statuses[CanonicalState::Uploading as usize].percentage(),
        Some(100)
    );
    assert_eq!(
        statuses[CanonicalState::LocalAvailable as usize].percentage(),
        None
    );
    assert_eq!(
        statuses[CanonicalState::Unmanaged as usize].percentage(),
        None
    );
}

#[test]
fn unknown_paths_are_unmanaged_and_generation_is_configurable() {
    let known = ManagedPath::new(Path::new("/mnt/rclone/known.txt"));
    let source = FakeStatusSource::new([(known.clone(), CanonicalState::RemoteOnly, None)], 0)
        .with_generation(11);
    let unknown = ManagedPath::new(Path::new("/mnt/rclone/unknown.txt"));

    let statuses = match block_on(source.query(&[known.clone(), unknown.clone()])) {
        Ok(statuses) => statuses,
        Err(error) => panic!("fake source is infallible: {error}"),
    };

    assert_eq!(statuses[0].state(), CanonicalState::RemoteOnly);
    assert_eq!(statuses[1].state(), CanonicalState::Unmanaged);
    assert!(statuses.iter().all(|status| status.generation() == 11));
}

#[test]
fn empty_query_returns_empty_result() {
    let source = FakeStatusSource::new(Vec::new(), 0);
    let statuses = match block_on(source.query(&[])) {
        Ok(statuses) => statuses,
        Err(error) => panic!("fake source is infallible: {error}"),
    };
    assert_eq!(statuses, vec![]);
}
