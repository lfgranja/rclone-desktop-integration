//! Property invariants of the mount reconciliation (spec 017).
//!
//! Reconciliation is conservative by construction: it only ever mounts a
//! desired, configured and absent remote, and the plan has no unmount field.

use proptest::prelude::*;
use rclone_domain::{plan_reconcile, MountIntent, MountProfile};

fn profile_and_state() -> impl Strategy<Value = (MountProfile, Vec<String>, Vec<String>)> {
    (
        prop::collection::vec(("[a-z]{1,6}", any::<bool>()), 0..5),
        prop::collection::vec("[a-z]{1,6}", 0..5),
        prop::collection::vec("[a-z]{1,6}:/mnt", 0..5),
    )
        .prop_map(|(intents, configured, mounted)| {
            let profile = MountProfile::new(
                intents
                    .into_iter()
                    .enumerate()
                    .map(|(index, (remote, desired))| {
                        MountIntent::new(remote, desired, u64::try_from(index).unwrap_or(0))
                    })
                    .collect(),
            );
            (profile, configured, mounted)
        })
}

proptest! {
    #[test]
    fn the_plan_only_mounts_desired_configured_absent_remotes(
        (profile, configured, mounted) in profile_and_state(),
    ) {
        let plan = plan_reconcile(&profile, &configured, &mounted);
        for remote in plan.to_mount() {
            let intent = profile.get(remote).expect("only profile entries");
            prop_assert!(intent.desired());
            prop_assert!(configured.contains(remote));
            let prefix = format!("{remote}:");
            prop_assert!(!mounted.iter().any(|fs| fs.starts_with(&prefix)));
        }
    }

    #[test]
    fn orphans_and_to_mount_are_disjoint(
        (profile, configured, mounted) in profile_and_state(),
    ) {
        let plan = plan_reconcile(&profile, &configured, &mounted);
        prop_assert!(!plan.orphans().iter().any(|remote| plan.to_mount().contains(remote)));
    }
}
