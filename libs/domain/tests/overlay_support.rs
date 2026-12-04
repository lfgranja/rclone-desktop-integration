//! FR-007: overlay support is aggregated from the compiled adapters; an empty
//! registry means no overlay mechanism is available.

use rclone_domain::{OverlayCapabilities, OverlaySupport};

fn capabilities(badge: bool, percentage: bool) -> OverlayCapabilities {
    OverlayCapabilities { badge, percentage }
}

#[test]
fn no_adapters_means_no_overlay_support() {
    let support = OverlaySupport::from_capabilities(&[]);
    assert!(!support.available());
    assert!(!support.badge());
    assert!(!support.percentage());
}

#[test]
fn a_badge_capable_adapter_makes_overlays_available() {
    let support = OverlaySupport::from_capabilities(&[capabilities(true, false)]);
    assert!(support.available());
    assert!(support.badge());
    assert!(!support.percentage());
}

#[test]
fn percentage_only_support_still_counts_as_available() {
    let support = OverlaySupport::from_capabilities(&[capabilities(false, true)]);
    assert!(support.available());
    assert!(!support.badge());
    assert!(support.percentage());
}

#[test]
fn capabilities_are_aggregated_with_or_across_adapters() {
    let support =
        OverlaySupport::from_capabilities(&[capabilities(true, false), capabilities(false, true)]);
    assert!(support.available());
    assert!(support.badge());
    assert!(support.percentage());
}
