use rclone_domain::{CanonicalState, PathStatus};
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
}

impl From<PathStatus> for StatusDto {
    fn from(status: PathStatus) -> Self {
        Self {
            path: status.path().as_path().to_string_lossy().into_owned(),
            state: state_name(status.state()),
            percentage: status.percentage(),
            stale: status.stale(),
            generation: status.generation(),
        }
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
