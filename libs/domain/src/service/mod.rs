#![allow(clippy::module_name_repetitions)]
//! Pure domain services shared by the status panel and the overlay adapters.
//!
//! Every item in this module is IO-free: paths are compared lexically, retry
//! delays are computed numerically, and observations are filtered by mount
//! scope and staleness. No filesystem, clock or network access takes place,
//! and no panicking retrieval of optional values is used.

pub mod batch_coalescer;
pub mod degradation;
pub mod mount_options;
pub mod mount_profile;
pub mod overlay_decision;
pub mod path_classifier;
pub mod remote_browser;
pub mod remote_form;
pub mod remote_lifecycle;
pub mod remote_service;
pub mod status_service;
pub mod unmount_queue;
pub mod vfs_health;

pub use batch_coalescer::{BatchCoalescer, BatchPlan};
pub use degradation::{RetryPolicy, RetryState};
pub use mount_options::set_option;
pub use mount_profile::plan_reconcile;
pub use overlay_decision::OverlayDecisionService;
pub use path_classifier::{MountScope, PathClassifier};
pub use remote_browser::normalize_relative_path;
pub use remote_form::parameter_map;
pub use remote_lifecycle::{
    project_lifecycle, project_remote_lifecycles, RemoteLifecycle, RemoteLifecycleEntry,
};
pub use remote_service::RemoteService;
pub use status_service::{present_current, QueryReport, StatusService};
pub use unmount_queue::{prompt_for, DrainSession, DrainTick, UnmountPrompt, DRAIN_TIMEOUT_MS};
pub use vfs_health::{assemble, plan_mounts, VfsPlanEntry};
