use rclone_domain::{
    CanonicalState, OverlaySupport, PathStatus, RemoteLifecycle, RemoteLifecycleEntry,
};
use rclone_infra::OverlayHostStatus;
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
    /// Wall-clock time of this query in milliseconds since the Unix epoch;
    /// 0 only when the system clock is unavailable.
    pub observed_at: u64,
}

impl StatusDto {
    /// Builds a sanitized status payload stamped with the wall-clock time of
    /// the query that produced it.
    ///
    /// The domain's `PathStatus::observed_at` is an adapter tick (fixtures use
    /// small counters), not a Unix timestamp, so it is deliberately not shown
    /// as a date. The panel needs to know *when the observation was made*, and
    /// the query time is the truthful answer. `observed_at` is 0 only when the
    /// system clock is unavailable.
    #[must_use]
    pub fn observed(status: &PathStatus, observed_at: u64) -> Self {
        Self {
            path: status.path().as_path().to_string_lossy().into_owned(),
            state: state_name(status.state()),
            percentage: status.percentage(),
            stale: status.stale(),
            generation: status.generation(),
            observed_at,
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

/// One file manager with its overlay availability crossing the IPC boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OverlayHostAvailabilityDto {
    /// Stable host identifier (for example `dolphin`).
    pub host: &'static str,
    /// Human-readable manager name.
    pub name: &'static str,
    /// Stable availability identifier (for example `needs-configuration`).
    pub availability: &'static str,
    /// Fixed explanation when an action is needed; never a path or secret.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
}

impl From<OverlayHostStatus> for OverlayHostAvailabilityDto {
    fn from(status: OverlayHostStatus) -> Self {
        Self {
            host: status.host().id(),
            name: status.host().name(),
            availability: status.availability().id(),
            reason: status.reason(),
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
