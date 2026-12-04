use std::path::PathBuf;
use std::sync::Arc;

use rclone_desktop::{query_status_impl, AppState};
use rclone_domain::{CanonicalState, ManagedPath};
use rclone_infra::FakeStatusSource;

#[tokio::test]
async fn query_status_returns_sanitized_current_statuses() {
    let source = FakeStatusSource::new(
        [(
            ManagedPath::new("/mnt/photos/IMG_0001.jpg"),
            CanonicalState::Uploading,
            Some(40),
        )],
        7,
    )
    .with_mount_id("unit-mount")
    .with_observed_at(1);
    let state = AppState::new(
        Arc::new(source),
        vec![(PathBuf::from("/mnt/photos"), "unit-mount".to_owned())],
    );

    let statuses = query_status_impl(&state, vec!["/mnt/photos/IMG_0001.jpg".to_owned()])
        .await
        .expect("status query must succeed");

    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].path, "/mnt/photos/IMG_0001.jpg");
    assert_eq!(statuses[0].state, "Uploading");
    assert_eq!(statuses[0].percentage, Some(40));
    assert_eq!(statuses[0].generation, 7);
    // The DTO carries the query wall-clock, not the adapter tick (1).
    // The fake observes at a pinned epoch (> 2001); the adapter tick (1) must not leak.
    assert!(statuses[0].observed_at > 1_000_000_000_000);
    assert!(!statuses[0].stale);
}

#[tokio::test]
async fn query_status_reports_unmanaged_without_querying_the_source() {
    let source = FakeStatusSource::new(
        [(ManagedPath::new("/etc/passwd"), CanonicalState::Error, None)],
        1,
    );
    let state = AppState::new(
        Arc::new(source),
        vec![(PathBuf::from("/mnt/photos"), "unit-mount".to_owned())],
    );

    let statuses = query_status_impl(&state, vec!["/etc/passwd".to_owned()])
        .await
        .expect("unmanaged paths are not an IPC error");

    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].state, "Unmanaged");
    assert_eq!(statuses[0].percentage, None);
    // Unmanaged statuses are synthesized at query time, so their observation
    // timestamp is the current clock rather than the fake source's value.
    // The fake observes at a pinned epoch (> 2001); the adapter tick (1) must not leak.
    assert!(statuses[0].observed_at > 1_000_000_000_000);
}
