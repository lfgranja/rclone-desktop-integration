use rclone_domain::{
    CanonicalState, OverlaySupport, PathStatus, RemoteLifecycle, RemoteLifecycleEntry,
};
use serde::Serialize;

/// Sanitized status payload crossing the IPC boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusDto {
    pub path: String,
    pub state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<u8>,
    pub stale: bool,
    pub generation: u64,
    /// Last observation timestamp in milliseconds since the Unix epoch.
    pub observed_at: u64,
}

impl From<PathStatus> for StatusDto {
    fn from(status: PathStatus) -> Self {
        Self {
            path: status.path().as_path().to_string_lossy().into_owned(),
            state: state_name(status.state()),
            percentage: status.percentage(),
            stale: status.stale(),
            generation: status.generation(),
            observed_at: status.observed_at(),
        }
    }
}

/// Sanitized remote lifecycle payload crossing the IPC boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteLifecycleDto {
    pub name: String,
    pub lifecycle: &'static str,
}

impl From<&RemoteLifecycleEntry> for RemoteLifecycleDto {
    fn from(entry: &RemoteLifecycleEntry) -> Self {
        Self {
            name: entry.name().to_owned(),
            lifecycle: lifecycle_name(entry.lifecycle()),
        }
    }
}

/// Overlay signals the panel may promise, aggregated across compiled adapters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OverlaySupportDto {
    pub available: bool,
    pub badge: bool,
    pub percentage: bool,
}

impl From<OverlaySupport> for OverlaySupportDto {
    fn from(support: OverlaySupport) -> Self {
        Self {
            available: support.available(),
            badge: support.badge(),
            percentage: support.percentage(),
        }
    }
}

fn lifecycle_name(lifecycle: RemoteLifecycle) -> &'static str {
    match lifecycle {
        RemoteLifecycle::Invalid => "Invalid",
        RemoteLifecycle::Connected => "Connected",
        RemoteLifecycle::Disconnected => "Disconnected",
    }
}

fn state_name(state: CanonicalState) -> &'static str {
    match state {
        CanonicalState::LocalAvailable => "LocalAvailable",
        CanonicalState::RemoteOnly => "RemoteOnly",
        CanonicalState::Partial => "Partial",
        CanonicalState::PendingUpload => "PendingUpload",
        CanonicalState::Uploading => "Uploading",
        CanonicalState::Error => "Error",
        CanonicalState::Unavailable => "Unavailable",
        CanonicalState::Disconnected => "Disconnected",
        CanonicalState::CacheRestarting => "CacheRestarting",
        CanonicalState::Unmanaged => "Unmanaged",
    }
}
