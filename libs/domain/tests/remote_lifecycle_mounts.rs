//! Behavioural tests for the mount-based remote lifecycle projection.
//!
//! Contract under test: `project_remote_lifecycles(remotes, mounts)` emits one
//! entry per supplied remote, in the same order and preserving duplicates. An
//! empty name is `Invalid`; a non-empty name is `Connected` when some mount's
//! `remote_name()` (the text before the first `':'`, empty when there is none)
//! equals it, and `Disconnected` otherwise. No IO is performed.

use rclone_domain::{project_remote_lifecycles, MountEntry, RemoteLifecycle, RemoteLifecycleEntry};

fn names(remotes: &[&str]) -> Vec<String> {
    remotes.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn mount_of_one_remote_marks_it_connected() {
    let mounts = [MountEntry::new("gdrive:photos", "/mnt/gdrive")];

    let projected = project_remote_lifecycles(&names(&["gdrive", "s3"]), &mounts);

    assert_eq!(
        projected,
        vec![
            RemoteLifecycleEntry::new("gdrive", RemoteLifecycle::Connected),
            RemoteLifecycleEntry::new("s3", RemoteLifecycle::Disconnected),
        ]
    );
}

#[test]
fn order_and_duplicates_are_preserved() {
    let mounts = [MountEntry::new("s3:bucket", "/mnt/s3")];

    let projected = project_remote_lifecycles(&names(&["s3", "gdrive", "s3"]), &mounts);

    assert_eq!(
        projected,
        vec![
            RemoteLifecycleEntry::new("s3", RemoteLifecycle::Connected),
            RemoteLifecycleEntry::new("gdrive", RemoteLifecycle::Disconnected),
            RemoteLifecycleEntry::new("s3", RemoteLifecycle::Connected),
        ]
    );
    assert_eq!(
        projected
            .iter()
            .map(RemoteLifecycleEntry::name)
            .collect::<Vec<_>>(),
        vec!["s3", "gdrive", "s3"]
    );
}

#[test]
fn empty_name_is_always_invalid() {
    let mounts = [MountEntry::new("gdrive:photos", "/mnt/gdrive")];

    let projected = project_remote_lifecycles(&names(&["", "gdrive"]), &mounts);

    assert_eq!(
        projected,
        vec![
            RemoteLifecycleEntry::new("", RemoteLifecycle::Invalid),
            RemoteLifecycleEntry::new("gdrive", RemoteLifecycle::Connected),
        ]
    );
}

#[test]
fn fs_without_colon_never_connects_a_remote() {
    let mounts = [MountEntry::new("/local/path", "/mnt/local")];

    let projected = project_remote_lifecycles(&names(&["gdrive"]), &mounts);

    assert_eq!(
        projected,
        vec![RemoteLifecycleEntry::new(
            "gdrive",
            RemoteLifecycle::Disconnected
        )]
    );
}

#[test]
fn no_mounts_means_every_remote_is_disconnected() {
    let projected = project_remote_lifecycles(&names(&["gdrive", "s3"]), &[]);

    assert_eq!(
        projected,
        vec![
            RemoteLifecycleEntry::new("gdrive", RemoteLifecycle::Disconnected),
            RemoteLifecycleEntry::new("s3", RemoteLifecycle::Disconnected),
        ]
    );
}

#[test]
fn empty_remote_name_before_colon_yields_no_name() {
    let mount = MountEntry::new(":backend:/x", "/mnt/backend");

    assert_eq!(mount.remote_name(), "");
    assert_eq!(mount.fs(), ":backend:/x");
    assert_eq!(mount.mount_point(), "/mnt/backend");

    let projected = project_remote_lifecycles(&names(&["backend"]), &[mount]);

    assert_eq!(
        projected,
        vec![RemoteLifecycleEntry::new(
            "backend",
            RemoteLifecycle::Disconnected
        )]
    );
}
