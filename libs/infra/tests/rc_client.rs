//! Behavioural tests for the in-memory [`RcClient`] adapter.
//!
//! RED (A49) was captured with `query_status` stubbed to `Unavailable`; the
//! implementation now returns configured answers whose paths are requested.
//! The unrequested-path test below is a post-RED regression guard without its
//! own RED. No async runtime dependency exists, so `block_on` is local.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use rclone_domain::{
    BindMode, CanonicalState, ManagedPath, PathStatus, RcClient, RcConfig, StatusError,
};
use rclone_infra::InMemoryRcClient;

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

#[test]
fn rc_client_config_returns_configured_endpoint_and_policy() {
    let config = RcConfig::new(
        "http://127.0.0.1:5572",
        BindMode::AuthenticatedLoopback,
        true,
    );
    let client = InMemoryRcClient::new(config, Vec::new());

    assert_eq!(client.config().endpoint(), "http://127.0.0.1:5572");
    assert_eq!(client.config().bind(), BindMode::AuthenticatedLoopback);
    assert!(client.config().auth_required());
}

#[test]
fn rc_client_validate_rejects_non_loopback_without_auth() {
    let config = RcConfig::new("192.0.2.10:5572", BindMode::Loopback, false);
    let client = InMemoryRcClient::new(config, Vec::new());

    assert!(matches!(
        client.validate(),
        Err(StatusError::InvalidConfig { .. })
    ));
}

#[test]
fn rc_client_validate_accepts_valid_config() {
    let config = RcConfig::new("localhost:5572", BindMode::AuthenticatedLoopback, true);
    let client = InMemoryRcClient::new(config, Vec::new());

    assert!(matches!(client.validate(), Ok(())));
}

#[test]
fn rc_client_query_status_returns_configured_statuses() {
    let paths = vec![
        ManagedPath::new("/mnt/remote/a.txt"),
        ManagedPath::new("/mnt/remote/b.txt"),
    ];
    let expected = vec![
        PathStatus::new(paths[0].clone(), CanonicalState::LocalAvailable, None, 1),
        PathStatus::new(paths[1].clone(), CanonicalState::Uploading, Some(40), 2),
    ];
    let config = RcConfig::new("localhost:5572", BindMode::Loopback, false);
    let mut client = InMemoryRcClient::new(config, Vec::new());
    client.set_statuses(expected.clone());

    let actual = block_on(RcClient::query_status(&client, &paths));
    assert_eq!(actual, Ok(expected));
}

#[test]
fn rc_client_query_status_with_empty_input_returns_empty() {
    let config = RcConfig::new("localhost:5572", BindMode::Loopback, false);
    let client = InMemoryRcClient::new(config, Vec::new());
    let paths: [ManagedPath; 0] = [];

    let actual = block_on(RcClient::query_status(&client, &paths));
    assert_eq!(actual, Ok::<Vec<PathStatus>, StatusError>(Vec::new()));
}

#[test]
fn rc_client_query_status_omits_unrequested_paths() {
    let requested = ManagedPath::new("/mnt/remote/a.txt");
    let other = ManagedPath::new("/mnt/remote/b.txt");
    let config = RcConfig::new("localhost:5572", BindMode::Loopback, false);
    let statuses = vec![
        PathStatus::new(requested.clone(), CanonicalState::LocalAvailable, None, 1),
        PathStatus::new(other.clone(), CanonicalState::Uploading, Some(40), 2),
    ];
    let client = InMemoryRcClient::new(config, statuses);

    let actual = block_on(RcClient::query_status(
        &client,
        std::slice::from_ref(&requested),
    ));
    assert_eq!(
        actual,
        Ok(vec![PathStatus::new(
            requested,
            CanonicalState::LocalAvailable,
            None,
            1
        )])
    );
}
