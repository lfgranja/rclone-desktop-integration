#![allow(clippy::module_name_repetitions)]
//! Pure reconciliation of the mount profile (spec 017).
//!
//! The service never performs IO and never unmounts: it answers only which
//! desired remotes are missing and which intents lost their remote.

use crate::model::{MountProfile, ReconcilePlan};

/// Plans the mounts to restore at startup (spec 017).
///
/// Rules: only desired remotes with an existing rclone configuration are
/// mounted; a remote already mounted (an active fs starting with
/// `"<remote>:"`) is never mounted twice; a desired remote that no longer
/// exists becomes an orphan. Mounts without intent are left untouched.
#[must_use]
pub fn plan_reconcile(
    profile: &MountProfile,
    configured: &[String],
    mounted_fs: &[String],
) -> ReconcilePlan {
    let mut to_mount = Vec::new();
    let mut orphans = Vec::new();
    for intent in profile.entries() {
        if !intent.desired() {
            continue;
        }
        if !configured.iter().any(|name| name == intent.remote()) {
            orphans.push(intent.remote().to_owned());
            continue;
        }
        let prefix = format!("{}:", intent.remote());
        if mounted_fs.iter().any(|fs| fs.starts_with(&prefix)) {
            continue;
        }
        to_mount.push(intent.remote().to_owned());
    }
    ReconcilePlan::new(to_mount, orphans)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::MountIntent;

    fn profile(entries: &[(&str, bool)]) -> MountProfile {
        MountProfile::new(
            entries
                .iter()
                .enumerate()
                .map(|(index, (remote, desired))| {
                    MountIntent::new(*remote, *desired, u64::try_from(index).unwrap_or_default())
                })
                .collect(),
        )
    }

    fn names(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn mounts_only_desired_configured_absent_remotes() {
        let profile = profile(&[("a", true), ("b", true), ("c", false)]);
        let configured = names(&["a", "b", "c"]);
        let mounted_fs = names(&["b:/mnt/b"]);
        let plan = plan_reconcile(&profile, &configured, &mounted_fs);
        assert_eq!(plan.to_mount(), ["a".to_owned()]);
        assert_eq!(plan.orphans(), &[] as &[String]);
    }

    #[test]
    fn desired_remote_without_configuration_is_an_orphan() {
        let profile = profile(&[("gone", true)]);
        let plan = plan_reconcile(&profile, &names(&["other"]), &[]);
        assert_eq!(plan.to_mount(), &[] as &[String]);
        assert_eq!(plan.orphans(), ["gone".to_owned()]);
    }

    #[test]
    fn mounted_remote_without_intent_is_left_alone() {
        let profile = profile(&[]);
        let plan = plan_reconcile(&profile, &names(&["x"]), &names(&["x:/mnt/x"]));
        assert_eq!(plan, ReconcilePlan::default());
    }

    #[test]
    fn a_longer_remote_name_never_counts_as_mounted() {
        let profile = profile(&[("demo", true)]);
        let plan = plan_reconcile(&profile, &names(&["demo"]), &names(&["demo2:/mnt/demo2"]));
        assert_eq!(plan.to_mount(), ["demo".to_owned()]);
    }
}
