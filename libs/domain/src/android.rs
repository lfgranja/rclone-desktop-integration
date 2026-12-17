//! Android SAF presentation of the canonical status.
//!
//! The system `DocumentsProvider` has no native status column, so the state
//! travels in custom document columns. This module owns the stable keys and
//! the lossless encode/decode contract exercised by T034; it never talks to
//! Android APIs.
//!
//! Design: `.specify/assessments/android-saf-status-mapping/decision.md`.

use crate::model::CanonicalState;

/// The `mdmv_state` column value for a canonical state.
///
/// This is an exhaustive match owned here, not the rclone RC contract
/// vocabulary (which is explicitly not frozen).
#[must_use]
pub const fn state_key(state: CanonicalState) -> &'static str {
    match state {
        CanonicalState::LocalAvailable => "local_available",
        CanonicalState::RemoteOnly => "remote_only",
        CanonicalState::Partial => "partial",
        CanonicalState::PendingUpload => "pending_upload",
        CanonicalState::Uploading => "uploading",
        CanonicalState::Error => "error",
        CanonicalState::Unavailable => "unavailable",
        CanonicalState::Disconnected => "disconnected",
        CanonicalState::CacheRestarting => "cache_restarting",
        CanonicalState::Unmanaged => "unmanaged",
    }
}

/// One document's status as the provider exposes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SafStatus {
    /// Value of the `mdmv_state` column.
    pub state_key: &'static str,
    /// Value of the `mdmv_percentage` column, only for upload states.
    pub percentage: Option<u8>,
}

/// Unknown `mdmv_state` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("unknown SAF state key")]
pub struct UnknownSafState;

/// Encodes a canonical status into SAF columns.
///
/// A percentage is kept only for upload states and inside `0..=100`; any
/// other pair normalizes to `None`, matching `PathStatus::with_observation`.
#[must_use]
pub fn encode_saf(state: CanonicalState, percentage: Option<u8>) -> SafStatus {
    SafStatus {
        state_key: state_key(state),
        percentage: percentage.filter(|value| state.is_upload() && *value <= 100),
    }
}

/// Decodes SAF columns back into a canonical status.
///
/// A known key with an invalid percentage fails closed to `(state, None)`;
/// an unknown key is [`UnknownSafState`].
///
/// # Errors
///
/// Returns [`UnknownSafState`] when `state_key` is not one of the ten keys.
pub fn decode_saf(status: SafStatus) -> Result<(CanonicalState, Option<u8>), UnknownSafState> {
    let state = match status.state_key {
        "local_available" => CanonicalState::LocalAvailable,
        "remote_only" => CanonicalState::RemoteOnly,
        "partial" => CanonicalState::Partial,
        "pending_upload" => CanonicalState::PendingUpload,
        "uploading" => CanonicalState::Uploading,
        "error" => CanonicalState::Error,
        "unavailable" => CanonicalState::Unavailable,
        "disconnected" => CanonicalState::Disconnected,
        "cache_restarting" => CanonicalState::CacheRestarting,
        "unmanaged" => CanonicalState::Unmanaged,
        _ => return Err(UnknownSafState),
    };
    let percentage = status
        .percentage
        .filter(|value| state.is_upload() && *value <= 100);
    Ok((state, percentage))
}
