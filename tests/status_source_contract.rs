//! Deterministic contract suite for the in-memory fake `StatusSource`; it does
//! not exercise every possible adapter.

use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use rclone_domain::{CanonicalState, ManagedPath, StatusSource};
use rclone_infra::FakeStatusSource;

/// The ten FR-002 states, in declaration order.
const FR_002_STATES: [CanonicalState; 10] = [
    CanonicalState::LocalAvailable,
    CanonicalState::RemoteOnly,
    CanonicalState::Partial,
    CanonicalState::PendingUpload,
    CanonicalState::Uploading,
    CanonicalState::Error,
    CanonicalState::Unavailable,
    CanonicalState::Disconnected,
    CanonicalState::CacheRestarting,
    CanonicalState::Unmanaged,
];
const MOUNT_ID: &str = "fake-mount";
const OBSERVED_AT: u64 = 42;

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
fn fake_source_reports_every_fr_002_state_with_bounded_percentage() {
    const GENERATION: u64 = 9;

    assert_eq!(CanonicalState::ALL.len(), 10);
    assert_eq!(CanonicalState::ALL, FR_002_STATES);
    for (index, state) in FR_002_STATES.iter().enumerate() {
        assert_eq!(*state as usize, index, "ALL must match discriminant order");
        let uploads = matches!(
            *state,
            CanonicalState::PendingUpload | CanonicalState::Uploading
        );
        assert_eq!(state.is_upload(), uploads, "state={state:?}");
    }

    let paths: Vec<ManagedPath> = FR_002_STATES
        .iter()
        .enumerate()
        .map(|(index, _)| ManagedPath::new(format!("/mnt/rclone/status-{index}.txt")))
        .collect();

    let entries: Vec<_> = FR_002_STATES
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

    let source = FakeStatusSource::new(entries, GENERATION)
        .with_mount_id(MOUNT_ID)
        .with_observed_at(OBSERVED_AT);
    let statuses = match block_on(source.query(&paths)) {
        Ok(statuses) => statuses,
        Err(error) => panic!("fake source is infallible: {error}"),
    };

    assert_eq!(statuses.len(), paths.len());
    for (status, (path, state)) in statuses.iter().zip(paths.iter().zip(FR_002_STATES)) {
        assert_eq!(status.path(), path);
        assert_eq!(status.state(), state);
        assert_eq!(status.generation(), GENERATION);
        assert_eq!(status.mount_id(), MOUNT_ID);
        assert_eq!(status.observed_at(), OBSERVED_AT);
        assert!(!status.stale());
        assert!(!status.is_stale());
        assert!(status.is_current_as_of(OBSERVED_AT));
        assert_eq!(status.current_state_as_of(OBSERVED_AT), Some(state));
        assert_eq!(
            status.current_percentage_as_of(OBSERVED_AT),
            status.percentage()
        );
        assert!(status.has_valid_percentage());
        assert!(status.percentage().is_none_or(|value| value <= 100));
        let expected = if state.is_upload() { Some(100) } else { None };
        assert_eq!(status.percentage(), expected, "state={state:?}");
    }

    // Partial and Error are canonical states but never carry upload progress.
    assert_eq!(
        statuses[CanonicalState::Partial as usize].percentage(),
        None
    );
    assert_eq!(statuses[CanonicalState::Error as usize].percentage(), None);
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
fn stale_observations_are_never_presented_as_current() {
    let path = ManagedPath::new(Path::new("/mnt/rclone/stale.txt"));
    let entry = [(path.clone(), CanonicalState::Uploading, Some(40))];
    let fresh_source = FakeStatusSource::new(entry.clone(), 1)
        .with_mount_id(MOUNT_ID)
        .with_observed_at(OBSERVED_AT);
    let stale_source = FakeStatusSource::new(entry, 1)
        .with_mount_id(MOUNT_ID)
        .with_observed_at(OBSERVED_AT)
        .with_stale(true);

    let fresh = match block_on(fresh_source.query(std::slice::from_ref(&path))) {
        Ok(statuses) => statuses,
        Err(error) => panic!("fake source is infallible: {error}"),
    };
    let stale = match block_on(stale_source.query(&[path])) {
        Ok(statuses) => statuses,
        Err(error) => panic!("fake source is infallible: {error}"),
    };
    assert_eq!(fresh.len(), 1);
    assert_eq!(stale.len(), 1);
    let fresh = &fresh[0];
    let stale = &stale[0];

    assert!(fresh.is_current_as_of(OBSERVED_AT));
    assert_eq!(
        fresh.current_state_as_of(OBSERVED_AT),
        Some(CanonicalState::Uploading)
    );
    assert_eq!(fresh.current_percentage_as_of(OBSERVED_AT), Some(40));

    // Raw metadata stays available for diagnostics but is never presented as current.
    assert_eq!(stale.state(), CanonicalState::Uploading);
    assert_eq!(stale.percentage(), Some(40));
    assert_eq!(stale.mount_id(), MOUNT_ID);
    assert_eq!(stale.observed_at(), OBSERVED_AT);
    assert!(stale.stale());
    assert!(stale.is_stale());
    assert!(!stale.is_current_as_of(OBSERVED_AT));
    assert!(!stale.is_current_as_of(u64::MAX));
    assert_eq!(stale.current_state_as_of(OBSERVED_AT), None);
    assert_eq!(stale.current_state_as_of(u64::MAX), None);
    assert_eq!(stale.current_percentage_as_of(u64::MAX), None);
}

#[test]
fn unknown_paths_are_unmanaged_and_generation_is_configurable() {
    let known = ManagedPath::new(Path::new("/mnt/rclone/known.txt"));
    let source = FakeStatusSource::new([(known.clone(), CanonicalState::RemoteOnly, None)], 0)
        .with_generation(11)
        .with_mount_id(MOUNT_ID)
        .with_observed_at(OBSERVED_AT);
    let unknown = ManagedPath::new(Path::new("/mnt/rclone/unknown.txt"));

    let statuses = match block_on(source.query(&[known.clone(), unknown.clone()])) {
        Ok(statuses) => statuses,
        Err(error) => panic!("fake source is infallible: {error}"),
    };

    assert_eq!(statuses[0].state(), CanonicalState::RemoteOnly);
    assert_eq!(statuses[1].state(), CanonicalState::Unmanaged);
    assert!(statuses.iter().all(|status| status.generation() == 11));
    assert!(statuses
        .iter()
        .all(|status| status.mount_id() == MOUNT_ID && status.observed_at() == OBSERVED_AT));
    assert!(statuses
        .iter()
        .all(|status| !status.stale() && status.is_current_as_of(OBSERVED_AT)));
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
