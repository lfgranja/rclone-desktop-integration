//! RED integration test for the local lifecycle projection (ciclo 026).
//!
//! Contract under test: `project_lifecycle(config, mount, vfs, now)` is pure and
//! uses only `RemoteConfig`, `PathStatus` and `now` — no RC endpoint, no
//! shell-out, no persisted operational state. Precedence is
//! `Invalid → Connected → Disconnected`: an absent config or a config with an
//! empty name/provider is `Invalid` regardless of the observations; a valid
//! config with a current mount (not stale, `observed_at <= now`) carrying a
//! `mount_id` and at least one current VFS observation with the same
//! `mount_id` is `Connected`; everything else is `Disconnected`.
//!
//! Written before the implementation: until `RemoteLifecycle` and
//! `project_lifecycle` exist in `rclone_domain`, this crate intentionally does
//! not compile. Do not relax these assertions to obtain green.

use std::collections::BTreeMap;
use std::path::PathBuf;

use proptest::prelude::*;
use rclone_domain::{
    project_lifecycle, CanonicalState, ManagedPath, PathStatus, RemoteConfig, RemoteLifecycle,
};

const NOW: u64 = 10_000;
const MOUNT_ID: &str = "remote-1";
const MANAGED_PATH: &str = "/mount/remote-1/file.txt";

fn valid_config() -> RemoteConfig {
    RemoteConfig::new("remote-1", "drive", BTreeMap::new())
}

fn observation_at(path: &str, mount_id: &str, observed_at: u64, is_stale: bool) -> PathStatus {
    PathStatus::with_observation(
        ManagedPath::new(PathBuf::from(path)),
        mount_id,
        CanonicalState::LocalAvailable,
        None,
        observed_at,
        is_stale,
        1,
    )
}

fn observation(mount_id: &str, observed_at: u64, is_stale: bool) -> PathStatus {
    observation_at(MANAGED_PATH, mount_id, observed_at, is_stale)
}

fn variant_name(outcome: RemoteLifecycle) -> &'static str {
    match outcome {
        RemoteLifecycle::Invalid => "Invalid",
        RemoteLifecycle::Connected => "Connected",
        RemoteLifecycle::Disconnected => "Disconnected",
    }
}

fn assert_invalid(outcome: RemoteLifecycle, case: &str) {
    assert!(
        matches!(outcome, RemoteLifecycle::Invalid),
        "{case}: expected Invalid, got {}",
        variant_name(outcome)
    );
}

fn assert_connected(outcome: RemoteLifecycle, case: &str) {
    assert!(
        matches!(outcome, RemoteLifecycle::Connected),
        "{case}: expected Connected, got {}",
        variant_name(outcome)
    );
}

fn assert_disconnected(outcome: RemoteLifecycle, case: &str) {
    assert!(
        matches!(outcome, RemoteLifecycle::Disconnected),
        "{case}: expected Disconnected, got {}",
        variant_name(outcome)
    );
}

#[test]
fn missing_config_is_invalid_even_with_current_observations() {
    let mount = observation(MOUNT_ID, NOW, false);
    let vfs = [observation(MOUNT_ID, NOW, false)];
    assert_invalid(
        project_lifecycle(None, Some(&mount), &vfs, NOW),
        "config = None",
    );
}

#[test]
fn empty_name_is_invalid_even_with_current_observations() {
    let config = RemoteConfig::new("", "drive", BTreeMap::new());
    let mount = observation(MOUNT_ID, NOW, false);
    let vfs = [observation(MOUNT_ID, NOW, false)];
    assert_invalid(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "empty name",
    );
}

#[test]
fn empty_provider_is_invalid_even_with_current_observations() {
    let config = RemoteConfig::new("remote-1", "", BTreeMap::new());
    let mount = observation(MOUNT_ID, NOW, false);
    let vfs = [observation(MOUNT_ID, NOW, false)];
    assert_invalid(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "empty provider",
    );
}

#[test]
fn current_mount_with_matching_current_vfs_is_connected() {
    let config = valid_config();
    let mount = observation(MOUNT_ID, NOW, false);
    let vfs = [observation(MOUNT_ID, NOW, false)];
    assert_connected(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "current mount and current matching VFS",
    );
}

#[test]
fn one_current_matching_vfs_is_enough_among_other_entries() {
    let config = valid_config();
    let mount = observation(MOUNT_ID, NOW, false);
    let vfs = [
        observation_at("/mount/other/file.txt", "other-mount", NOW, false),
        observation(MOUNT_ID, NOW - 1, false),
    ];
    assert_connected(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "one current matching VFS among several entries",
    );
}

#[test]
fn stale_mount_is_disconnected() {
    let config = valid_config();
    let mount = observation(MOUNT_ID, NOW, true);
    let vfs = [observation(MOUNT_ID, NOW, false)];
    assert_disconnected(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "stale mount",
    );
}

#[test]
fn future_mount_is_disconnected() {
    let config = valid_config();
    let mount = observation(MOUNT_ID, NOW + 1, false);
    let vfs = [observation(MOUNT_ID, NOW, false)];
    assert_disconnected(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "mount observed in the future",
    );
}

#[test]
fn missing_mount_is_disconnected() {
    let config = valid_config();
    let vfs = [observation(MOUNT_ID, NOW, false)];
    assert_disconnected(
        project_lifecycle(Some(&config), None, &vfs, NOW),
        "no mount observation",
    );
}

#[test]
fn missing_vfs_is_disconnected() {
    let config = valid_config();
    let mount = observation(MOUNT_ID, NOW, false);
    assert_disconnected(
        project_lifecycle(Some(&config), Some(&mount), &[], NOW),
        "no VFS observations",
    );
}

#[test]
fn vfs_without_matching_mount_id_is_disconnected() {
    let config = valid_config();
    let mount = observation(MOUNT_ID, NOW, false);
    let vfs = [observation_at(
        "/mount/other/file.txt",
        "other-mount",
        NOW,
        false,
    )];
    assert_disconnected(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "no VFS observation for the mount",
    );
}

#[test]
fn stale_matching_vfs_is_disconnected() {
    let config = valid_config();
    let mount = observation(MOUNT_ID, NOW, false);
    let vfs = [observation(MOUNT_ID, NOW, true)];
    assert_disconnected(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "stale matching VFS",
    );
}

#[test]
fn future_matching_vfs_is_disconnected() {
    let config = valid_config();
    let mount = observation(MOUNT_ID, NOW, false);
    let vfs = [observation(MOUNT_ID, NOW + 1, false)];
    assert_disconnected(
        project_lifecycle(Some(&config), Some(&mount), &vfs, NOW),
        "matching VFS observed in the future",
    );
}

fn config_strategy() -> impl Strategy<Value = RemoteConfig> {
    (any::<String>(), any::<String>())
        .prop_map(|(name, provider)| RemoteConfig::new(name, provider, BTreeMap::new()))
}

fn status_strategy() -> impl Strategy<Value = PathStatus> {
    (
        any::<u16>(),
        any::<u16>(),
        prop::sample::select(CanonicalState::ALL.to_vec()),
        prop::option::of(any::<u8>()),
        any::<u64>(),
        any::<bool>(),
        any::<u64>(),
    )
        .prop_map(
            |(path_id, mount_id, state, percentage, observed_at, is_stale, generation)| {
                PathStatus::with_observation(
                    ManagedPath::new(PathBuf::from(format!("mount-{mount_id}/file-{path_id}"))),
                    format!("mount-{mount_id}"),
                    state,
                    percentage,
                    observed_at,
                    is_stale,
                    generation,
                )
            },
        )
}

/// Maps `-1`, `0`, `+1` to a tick before, at, or after `now`.
fn tick_at(now: u64, offset: i64) -> u64 {
    if offset >= 0 {
        now.saturating_add(u64::try_from(offset).expect("non-negative tick offset"))
    } else {
        now.saturating_sub(offset.unsigned_abs())
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Totality: every combination of inputs yields exactly one of the three
    /// variants and never panics, including arbitrary configurations, stale or
    /// future observations and mismatched mount ids.
    #[test]
    fn lifecycle_is_total_for_every_input(
        config in prop::option::of(config_strategy()),
        mount in prop::option::of(status_strategy()),
        vfs in prop::collection::vec(status_strategy(), 0..4),
        now in any::<u64>(),
    ) {
        let outcome = project_lifecycle(config.as_ref(), mount.as_ref(), &vfs, now);
        prop_assert!(
            matches!(
                &outcome,
                RemoteLifecycle::Invalid
                    | RemoteLifecycle::Connected
                    | RemoteLifecycle::Disconnected
            ),
            "unexpected lifecycle variant: {}",
            variant_name(outcome)
        );
    }

    /// Invariant: `Connected` is only ever produced for a valid config, a
    /// current mount and at least one current VFS entry with the same
    /// `mount_id`. The generator mixes valid and invalid configurations,
    /// current/stale/future observations and present/absent matching VFS, so
    /// the implication is exercised in both directions of the consequence.
    #[test]
    fn connected_implies_valid_config_current_mount_and_current_vfs(
        name in prop::sample::select(vec![String::new(), "remote".to_owned()]),
        provider in prop::sample::select(vec![String::new(), "drive".to_owned()]),
        mount_id in prop::sample::select(vec![String::default(), "mount-a".to_owned()]),
        other_mount_id in prop::sample::select(vec!["mount-b".to_owned(), "mount-c".to_owned()]),
        mount_offset in prop::sample::select(vec![-1_i64, 0_i64, 1_i64]),
        vfs_offset in prop::sample::select(vec![-1_i64, 0_i64, 1_i64]),
        mount_stale in any::<bool>(),
        vfs_stale in any::<bool>(),
        include_matching_vfs in any::<bool>(),
        now in 10_u64..1_000_000,
    ) {
        let config = RemoteConfig::new(name.clone(), provider.clone(), BTreeMap::new());
        let mount = PathStatus::with_observation(
            ManagedPath::new(PathBuf::from(MANAGED_PATH)),
            mount_id.clone(),
            CanonicalState::LocalAvailable,
            None,
            tick_at(now, mount_offset),
            mount_stale,
            1,
        );
        let mut vfs = vec![PathStatus::with_observation(
            ManagedPath::new(PathBuf::from("/mount/other/file.txt")),
            other_mount_id,
            CanonicalState::RemoteOnly,
            None,
            now,
            false,
            2,
        )];
        if include_matching_vfs {
            vfs.push(PathStatus::with_observation(
                ManagedPath::new(PathBuf::from(MANAGED_PATH)),
                mount_id.clone(),
                CanonicalState::RemoteOnly,
                None,
                tick_at(now, vfs_offset),
                vfs_stale,
                3,
            ));
        }

        let outcome = project_lifecycle(Some(&config), Some(&mount), &vfs, now);
        if matches!(outcome, RemoteLifecycle::Connected) {
            prop_assert!(
                !name.is_empty() && !provider.is_empty(),
                "Connected requires a valid config: name={name:?} provider={provider:?}"
            );
            prop_assert!(
                !mount.stale() && mount.observed_at() <= now,
                "Connected requires a current mount: observed_at={} stale={} now={now}",
                mount.observed_at(),
                mount.stale()
            );
            prop_assert!(
                vfs.iter().any(|entry| entry.mount_id() == mount.mount_id()
                    && !entry.stale()
                    && entry.observed_at() <= now),
                "Connected requires a current VFS for mount_id={:?}",
                mount.mount_id()
            );
        }
    }
}
