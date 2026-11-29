//! Behavioural tests for the authentication session model.
//!
//! Landing 1 deliberately stubs `verify_credentials` to `false`, so the equal
//! credentials case is expected to fail (RED) until the real comparison lands.

use rclone_domain::{verify_credentials, AuthSession, BindMode, CredentialRef};

#[test]
fn equal_credentials_are_accepted() {
    assert!(verify_credentials(b"secret", b"secret"));
}

#[test]
fn different_credentials_are_rejected() {
    assert!(!verify_credentials(b"secret", b"wrong"));
}

#[test]
fn empty_credentials_match() {
    assert!(verify_credentials(b"", b""));
}

#[test]
fn session_debug_redacts_the_credential_reference() {
    let session = AuthSession::new(
        "127.0.0.1:5572",
        "rclone",
        CredentialRef::new(".tokens/secret"),
        100,
        None,
        BindMode::AuthenticatedLoopback,
    );

    let rendered = format!("{session:?}");
    assert!(!rendered.contains("secret"), "{rendered}");
}

#[test]
fn session_expiry_boundary_is_expired() {
    let session = AuthSession::new(
        "127.0.0.1:5572",
        "rclone",
        CredentialRef::new(".tokens/tokens"),
        100,
        Some(200),
        BindMode::AuthenticatedLoopback,
    );

    assert!(!session.is_expired(0));
    assert!(!session.is_expired(199));
    assert!(session.is_expired(200));
    assert!(session.is_expired(201));
}
