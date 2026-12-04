//! Deterministic tests for the `overlay_support` IPC command.
//!
//! Capabilities are injected as plain values; no adapter, filesystem or
//! network resource participates.

#![forbid(unsafe_code)]

use rclone_desktop::commands::overlay::{overlay_support, overlay_support_impl};
use rclone_desktop::dto::OverlaySupportDto;
use rclone_domain::OverlayCapabilities;

fn capabilities(badge: bool, percentage: bool) -> OverlayCapabilities {
    OverlayCapabilities { badge, percentage }
}

fn unsupported() -> OverlaySupportDto {
    OverlaySupportDto {
        available: false,
        badge: false,
        percentage: false,
    }
}

#[test]
fn empty_registry_reports_no_support() {
    assert_eq!(overlay_support_impl(&[]), unsupported());
}

#[test]
fn badge_only_adapter_reports_badge_support() {
    let support = overlay_support_impl(&[capabilities(true, false)]);

    assert!(support.available);
    assert!(support.badge);
    assert!(!support.percentage);
}

#[test]
fn percentage_only_adapter_reports_percentage_support() {
    let support = overlay_support_impl(&[capabilities(false, true)]);

    assert!(support.available);
    assert!(!support.badge);
    assert!(support.percentage);
}

#[test]
fn capabilities_are_unioned_across_adapters() {
    let support = overlay_support_impl(&[capabilities(true, false), capabilities(false, true)]);

    assert!(support.available);
    assert!(support.badge);
    assert!(support.percentage);
}

#[test]
fn command_without_compiled_adapters_reports_unavailable() {
    assert_eq!(overlay_support(), unsupported());
}
