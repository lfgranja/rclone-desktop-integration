//! Pure local projection of a remote's lifecycle.
//!
//! The outcome is derived exclusively from configuration and observations
//! supplied by the caller at tick `now`: no RC endpoint, shell-out, clock or
//! persisted operational state is consulted. Precedence is
//! `Invalid → Connected → Disconnected`.

use crate::model::{MountEntry, PathStatus, RemoteConfig};

/// Lifecycle of one remote, projected from domain data alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteLifecycle {
    /// No usable configuration: config absent, or empty name or provider.
    Invalid,
    /// Valid config with a current mount and a current VFS entry for that mount.
    Connected,
    /// Valid config whose mount or VFS observations do not establish a link.
    Disconnected,
}

/// Projects a remote's lifecycle from its config, mount and VFS observations.
///
/// `Invalid` wins over every observation; otherwise `Connected` requires a
/// current mount with a non-empty mount id and at least one current VFS
/// observation carrying that same mount id. Every other input yields
/// `Disconnected`. "Current" means not stale and observed at or before `now`.
#[must_use]
pub fn project_lifecycle(
    config: Option<&RemoteConfig>,
    mount: Option<&PathStatus>,
    vfs: &[PathStatus],
    now: u64,
) -> RemoteLifecycle {
    let Some(config) = config else {
        return RemoteLifecycle::Invalid;
    };
    if config.name().is_empty() || config.provider().is_empty() {
        return RemoteLifecycle::Invalid;
    }

    let Some(mount) = mount else {
        return RemoteLifecycle::Disconnected;
    };
    if !mount.is_current_as_of(now) || mount.mount_id().is_empty() {
        return RemoteLifecycle::Disconnected;
    }

    let has_current_vfs = vfs
        .iter()
        .any(|entry| entry.mount_id() == mount.mount_id() && entry.is_current_as_of(now));

    if has_current_vfs {
        RemoteLifecycle::Connected
    } else {
        RemoteLifecycle::Disconnected
    }
}

/// One remote paired with its locally projected lifecycle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteLifecycleEntry {
    name: String,
    lifecycle: RemoteLifecycle,
}

impl RemoteLifecycleEntry {
    /// Pairs a remote name with its projected lifecycle.
    #[must_use]
    pub fn new(name: impl Into<String>, lifecycle: RemoteLifecycle) -> Self {
        Self {
            name: name.into(),
            lifecycle,
        }
    }

    /// Borrows the remote name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Copies the projected lifecycle.
    #[must_use]
    pub fn lifecycle(&self) -> RemoteLifecycle {
        self.lifecycle
    }
}

/// Projects one lifecycle entry per supplied remote.
///
/// Order and duplicates are preserved. An empty remote name is always
/// [`RemoteLifecycle::Invalid`]. A non-empty name is
/// [`RemoteLifecycle::Connected`] when some mount's
/// [`MountEntry::remote_name`] equals it and is non-empty, and
/// [`RemoteLifecycle::Disconnected`] otherwise. The comparison is
/// case-sensitive; no IO is performed.
#[must_use]
pub fn project_remote_lifecycles(
    remotes: &[String],
    mounts: &[MountEntry],
) -> Vec<RemoteLifecycleEntry> {
    remotes
        .iter()
        .map(|name| {
            let lifecycle = if name.is_empty() {
                RemoteLifecycle::Invalid
            } else if mounts.iter().any(|mount| {
                let mount_remote = mount.remote_name();
                !mount_remote.is_empty() && mount_remote == name
            }) {
                RemoteLifecycle::Connected
            } else {
                RemoteLifecycle::Disconnected
            };
            RemoteLifecycleEntry::new(name.clone(), lifecycle)
        })
        .collect()
}
