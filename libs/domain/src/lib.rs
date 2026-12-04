#![forbid(unsafe_code)]
//! Pure domain core for the rclone desktop integration.
//!
//! This crate performs no IO and imports no rclone, RC, operating-system,
//! persistence or SDK code. Keep it deterministic and platform independent.

pub mod error;
pub mod model;
pub mod ports;
pub mod service;

pub use error::{AuthError, OverlayError, StatusError, StoreError};
pub use model::{
    verify_credentials, AuthSession, BadgeKind, BindMode, CanonicalState, CredentialRef,
    ManagedPath, MountEntry, OverlayCapabilities, OverlayDecision, OverlaySupport, PathCandidate,
    PathStatus, Preference, RcConfig, RemoteConfig,
};
pub use ports::{AuthProvider, OverlayAdapter, RcClient, StateStore, StatusSource};
pub use service::{
    project_lifecycle, project_remote_lifecycles, OverlayDecisionService, PathClassifier,
    RemoteLifecycle, RemoteLifecycleEntry, RemoteService,
};
