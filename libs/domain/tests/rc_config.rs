//! Behavioural tests for the RC endpoint configuration policy.
//!
//! RED (A46) was captured with `validate` stubbed to `Ok(())`; the two hostile-host
//! tests were added afterwards as post-implementation regression guards, with no
//! RED of their own. All eight tests are green in A47.

use rclone_domain::{BindMode, RcConfig, StatusError};

#[test]
fn rc_config_accepts_localhost_endpoint() {
    let config = RcConfig::new("localhost:5572", BindMode::Loopback, false);
    assert!(matches!(config.validate(), Ok(())));
}

#[test]
fn rc_config_accepts_http_ipv4_loopback_endpoint() {
    let config = RcConfig::new("http://127.0.0.1:5572", BindMode::Loopback, false);
    assert!(matches!(config.validate(), Ok(())));
}

#[test]
fn rc_config_accepts_ipv6_loopback_endpoint() {
    let config = RcConfig::new("http://[::1]:5572", BindMode::Loopback, false);
    assert!(matches!(config.validate(), Ok(())));

    let bare = RcConfig::new("::1", BindMode::Loopback, false);
    assert!(matches!(bare.validate(), Ok(())));
}

#[test]
fn rc_config_rejects_empty_endpoint() {
    let config = RcConfig::new("", BindMode::Loopback, false);
    assert!(matches!(
        config.validate(),
        Err(StatusError::InvalidConfig { .. })
    ));
}

#[test]
fn rc_config_rejects_non_loopback_endpoint_without_auth() {
    let config = RcConfig::new("192.0.2.10:5572", BindMode::Loopback, false);
    assert!(matches!(
        config.validate(),
        Err(StatusError::InvalidConfig { .. })
    ));
}

#[test]
fn rc_config_accepts_non_loopback_endpoint_with_auth() {
    let config = RcConfig::new("192.0.2.10:5572", BindMode::AuthenticatedLoopback, true);
    assert!(matches!(config.validate(), Ok(())));
}

#[test]
fn rc_config_rejects_host_containing_localhost() {
    let config = RcConfig::new(
        "http://evil-localhost.example.com:5572",
        BindMode::Loopback,
        false,
    );
    assert!(matches!(
        config.validate(),
        Err(StatusError::InvalidConfig { .. })
    ));
}

#[test]
fn rc_config_rejects_host_starting_with_loopback_ip() {
    let config = RcConfig::new("http://127.0.0.1.evil.test:5572", BindMode::Loopback, false);
    assert!(matches!(
        config.validate(),
        Err(StatusError::InvalidConfig { .. })
    ));
}
