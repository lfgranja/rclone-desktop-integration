#![forbid(unsafe_code)]
//! Pure domain core for the rclone desktop integration.
//!
//! This crate performs no IO and imports no rclone, RC, operating-system,
//! persistence or SDK code. Keep it deterministic and platform independent.

pub mod android;
pub mod error;
pub mod liveness;
pub mod model;
pub mod ports;
pub mod service;

pub use error::{
    AuthError, DaemonError, MountOptionError, OAuthError, OverlayActionError, OverlayError,
    ProvisionError, StatusError, StoreError,
};
pub use liveness::{classify_liveness, MountLiveness, MountObservation};
pub use model::{
    parse_bandwidth_rate, verify_credentials, AuthSession, BadgeKind, BandwidthState, BindMode,
    CanonicalState, CapabilityMap, CheckReport, CopyOutcome, CredentialRef, DiskState, DiskUsage,
    HashLine, ManagedPath, MenuActionItem, MenuVerb, MountBlock, MountEntry, MountGuards,
    MountIntent, MountOption, MountOptionType, MountOptionsDraft, MountOptionsSchema, MountProfile,
    OverlayCapabilities, OverlayDecision, OverlaySupport, PathCandidate, PathMeasure, PathStatus,
    Preference, ProviderOption, ProviderOptionKind, ProviderSchema, RcConfig, ReconcilePlan,
    RemoteConfig, RemoteEntry, RemoteFeatures, RemoteOperation, RemoteQuota, TransferHistory,
    TransferSnapshot, TransferView, TransferredItem, VfsCacheMode, VfsCacheState, VfsCacheStats,
    VfsHealth, VfsQueueItem, VfsQueueSnapshot, WizardStatus,
};
pub use ports::{
    AuthProvider, BinaryProvisioner, DaemonSupervisor, OAuthWizard, OverlayActionBroker,
    OverlayAdapter, RcClient, StateStore, StatusSource,
};
pub use service::{
    assemble, normalize_relative_path, parameter_map, plan_mounts, plan_reconcile,
    project_lifecycle, project_remote_lifecycles, prompt_for, set_option, DrainSession, DrainTick,
    OverlayDecisionService, PathClassifier, RemoteLifecycle, RemoteLifecycleEntry, RemoteService,
    UnmountPrompt, VfsPlanEntry, DRAIN_TIMEOUT_MS,
};
