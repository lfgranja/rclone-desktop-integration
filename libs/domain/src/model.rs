//! Canonical, IO-free state model shared by adapters and presentation.

use crate::error::StatusError;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use subtle::ConstantTimeEq;

/// A path managed by the application; wrapping it never touches the filesystem.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ManagedPath(PathBuf);

impl ManagedPath {
    /// Wraps a path without inspecting the filesystem.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    /// Borrows the wrapped path.
    #[must_use]
    pub fn as_path(&self) -> &Path {
        &self.0
    }

    /// Gives back the owned `PathBuf`.
    #[must_use]
    pub fn into_path_buf(self) -> PathBuf {
        self.0
    }
}

impl From<PathBuf> for ManagedPath {
    fn from(path: PathBuf) -> Self {
        Self(path)
    }
}

impl From<&Path> for ManagedPath {
    fn from(path: &Path) -> Self {
        Self(path.to_path_buf())
    }
}

/// A visible path plus the raw textual target of a symlink, when known.
///
/// The adapter reads the filesystem and passes the text verbatim; the domain
/// only compares normalised paths, so this type performs no IO.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathCandidate {
    path: ManagedPath,
    symlink_target: Option<PathBuf>,
}

impl PathCandidate {
    /// Wraps a path with no symlink information.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: ManagedPath::new(path),
            symlink_target: None,
        }
    }

    /// Copies a managed path without symlink information.
    #[must_use]
    pub fn from_managed(path: &ManagedPath) -> Self {
        Self {
            path: path.clone(),
            symlink_target: None,
        }
    }

    /// Wraps a path with the raw text produced by a link read.
    #[must_use]
    pub fn with_symlink_target(path: impl Into<PathBuf>, target: impl Into<PathBuf>) -> Self {
        Self {
            path: ManagedPath::new(path),
            symlink_target: Some(target.into()),
        }
    }

    /// Borrows the visible path.
    #[must_use]
    pub fn path(&self) -> &ManagedPath {
        &self.path
    }

    /// Borrows the raw target text, when the adapter supplied one.
    #[must_use]
    pub fn symlink_target(&self) -> Option<&Path> {
        self.symlink_target.as_deref()
    }
}

/// Status of one managed path, normalized across every upstream contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CanonicalState {
    /// The file is present locally and fully available.
    LocalAvailable,
    /// The file only exists in the remote.
    RemoteOnly,
    /// Only part of the file is cached locally.
    Partial,
    /// The file is queued for upload.
    PendingUpload,
    /// The file is currently being uploaded.
    Uploading,
    /// A transfer or status query failed; no progress is reported.
    Error,
    /// The status source could not be queried.
    Unavailable,
    /// The remote connection is down.
    Disconnected,
    /// The VFS cache restarted; state is being rebuilt.
    CacheRestarting,
    /// The path is outside the managed set.
    Unmanaged,
}

impl CanonicalState {
    /// Every canonical state, in stable declaration order (FR-002).
    pub const ALL: [Self; 10] = [
        Self::LocalAvailable,
        Self::RemoteOnly,
        Self::Partial,
        Self::PendingUpload,
        Self::Uploading,
        Self::Error,
        Self::Unavailable,
        Self::Disconnected,
        Self::CacheRestarting,
        Self::Unmanaged,
    ];

    /// Whether this state carries upload progress.
    #[must_use]
    pub const fn is_upload(self) -> bool {
        matches!(self, Self::PendingUpload | Self::Uploading)
    }
}

/// Canonical observation for a single managed path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathStatus {
    path: ManagedPath,
    mount_id: String,
    state: CanonicalState,
    percentage: Option<u8>,
    /// Adapter-defined observation tick; larger means newer. Never reads a clock.
    observed_at: u64,
    /// When true, this observation must never be presented as current.
    stale: bool,
    generation: u64,
}

impl PathStatus {
    /// Builds a status with no mount id, tick `0` and not stale.
    ///
    /// Kept for callers that do not track observation metadata; use
    /// [`Self::with_observation`] when a mount, tick or staleness is known.
    #[must_use]
    pub fn new(
        path: ManagedPath,
        state: CanonicalState,
        percentage: Option<u8>,
        generation: u64,
    ) -> Self {
        Self::with_observation(path, "", state, percentage, 0, false, generation)
    }

    /// Builds a status carrying the full observation metadata from an adapter.
    #[must_use]
    pub fn with_observation(
        path: ManagedPath,
        mount_id: impl Into<String>,
        state: CanonicalState,
        percentage: Option<u8>,
        observed_at: u64,
        is_stale: bool,
        generation: u64,
    ) -> Self {
        let percentage = if state.is_upload() {
            percentage.filter(|value| *value <= 100)
        } else {
            None
        };
        Self {
            path,
            mount_id: mount_id.into(),
            state,
            percentage,
            observed_at,
            stale: is_stale,
            generation,
        }
    }

    /// Borrows the managed path.
    #[must_use]
    pub fn path(&self) -> &ManagedPath {
        &self.path
    }

    /// Identifier of the mount the path belongs to; empty when unknown.
    #[must_use]
    pub fn mount_id(&self) -> &str {
        &self.mount_id
    }

    /// Raw canonical state of this observation; present with `current_state_as_of`.
    #[must_use]
    pub const fn state(&self) -> CanonicalState {
        self.state
    }

    /// Returns progress, if any; always within `0..=100`.
    #[must_use]
    pub const fn percentage(&self) -> Option<u8> {
        self.percentage
    }

    /// Returns the adapter-defined tick at which this state was observed.
    #[must_use]
    pub const fn observed_at(&self) -> u64 {
        self.observed_at
    }

    /// Whether this observation is explicitly marked stale.
    #[must_use]
    pub const fn stale(&self) -> bool {
        self.stale
    }

    /// Whether this observation is explicitly marked stale.
    #[must_use]
    pub const fn is_stale(&self) -> bool {
        self.stale
    }

    /// Returns the generation that produced this observation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Invariant: a present percentage is always within `0..=100`.
    #[must_use]
    pub const fn has_valid_percentage(&self) -> bool {
        match self.percentage {
            Some(value) => value <= 100,
            None => true,
        }
    }

    /// Whether this observation may be presented as current at tick `now`.
    #[must_use]
    pub const fn is_current_as_of(&self, now: u64) -> bool {
        !self.stale && self.observed_at <= now
    }

    /// State safe to present at tick `now`; `None` for stale or future observations.
    #[must_use]
    pub const fn current_state_as_of(&self, now: u64) -> Option<CanonicalState> {
        if self.is_current_as_of(now) {
            Some(self.state)
        } else {
            None
        }
    }

    /// Progress safe to present at tick `now`; `None` for stale or future observations.
    #[must_use]
    pub const fn current_percentage_as_of(&self, now: u64) -> Option<u8> {
        if self.is_current_as_of(now) {
            self.percentage
        } else {
            None
        }
    }

    /// Replaces the mount id.
    #[must_use]
    pub fn with_mount_id(mut self, mount_id: impl Into<String>) -> Self {
        self.mount_id = mount_id.into();
        self
    }

    /// Replaces the observation tick.
    #[must_use]
    pub const fn with_observed_at(mut self, observed_at: u64) -> Self {
        self.observed_at = observed_at;
        self
    }

    /// Marks this observation stale (`true`) or current (`false`).
    #[must_use]
    pub const fn with_stale(mut self, stale: bool) -> Self {
        self.stale = stale;
        self
    }
}

/// Persisted user preference: pure data, with no IO, credentials or operational state.
///
/// `theme`, `rclone_config_path`, `overlay_enabled` and `last_remote_id` describe user
/// choice; `contract` names the status-contract adapter. `credential_ref` is an opaque
/// reference to externally held credential material, never the secret itself. Cache and
/// upload state belong to rclone and are deliberately absent here.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Preference {
    pub theme: String,
    pub rclone_config_path: PathBuf,
    pub overlay_enabled: bool,
    pub last_remote_id: Option<String>,
    pub contract: String,
    pub credential_ref: Option<String>,
}

/// How the RC endpoint is exposed to the local machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindMode {
    /// Bound to loopback without authentication.
    Loopback,
    /// Bound to loopback and requiring credentials.
    AuthenticatedLoopback,
}

/// Observable state of an OAuth configuration wizard flow (spec 010
/// tranche 2). `Running` may carry the loopback authorization URL the
/// daemon exposed for the browser; it is a session value, valid only
/// for the running flow.
#[derive(Clone, PartialEq, Eq)]
pub enum WizardStatus {
    /// No flow is active on this client.
    Idle,
    /// A flow is waiting for the browser authorization to complete.
    Running {
        /// Loopback authorization URL, when the daemon has exposed it.
        auth_url: Option<String>,
    },
    /// The flow completed and the remote was created.
    Done,
    /// The flow ended in failure (cancelled, refused by the provider
    /// or abandoned); no payload detail crosses this boundary.
    Failed,
}

impl std::fmt::Debug for WizardStatus {
    /// Manual impl (house convention for session-bearing values): the
    /// authorization URL embeds a session state and is never printed.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Idle => formatter.write_str("WizardStatus::Idle"),
            Self::Running { auth_url } => formatter
                .debug_struct("WizardStatus::Running")
                .field("auth_url_present", &auth_url.is_some())
                .finish(),
            Self::Done => formatter.write_str("WizardStatus::Done"),
            Self::Failed => formatter.write_str("WizardStatus::Failed"),
        }
    }
}

/// Configuration of the rclone RC endpoint and its local exposure policy.
///
/// The endpoint is kept verbatim; the domain never connects to it. `bind` and
/// `auth_required` describe the policy [`Self::validate`] enforces before any
/// adapter uses the endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RcConfig {
    endpoint: String,
    bind: BindMode,
    auth_required: bool,
}

impl RcConfig {
    /// Creates a configuration from an endpoint string and an exposure policy.
    pub fn new(endpoint: impl Into<String>, bind: BindMode, auth_required: bool) -> Self {
        Self {
            endpoint: endpoint.into(),
            bind,
            auth_required,
        }
    }

    /// The configured endpoint string, verbatim.
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// How the endpoint is exposed to the local machine.
    #[must_use]
    pub fn bind(&self) -> BindMode {
        self.bind
    }

    /// Whether credentials are required to reach the endpoint.
    #[must_use]
    pub fn auth_required(&self) -> bool {
        self.auth_required
    }

    /// Reports whether the endpoint names a loopback host.
    ///
    /// Only the authority is inspected: schemes, userinfo, ports and paths are
    /// ignored, and no name resolution or network access is performed.
    #[must_use]
    pub fn is_loopback(&self) -> bool {
        let authority = self
            .endpoint
            .strip_prefix("http://")
            .or_else(|| self.endpoint.strip_prefix("https://"))
            .unwrap_or(&self.endpoint)
            .split('/')
            .next()
            .unwrap_or("");
        let authority = authority
            .rsplit_once('@')
            .map_or(authority, |(_, host)| host);

        if let Some(inner) = authority.strip_prefix('[') {
            return inner.split_once(']').is_some_and(|(host, _)| host == "::1");
        }
        if authority == "::1" {
            return true;
        }
        let host = authority
            .split_once(':')
            .map_or(authority, |(host, _)| host);
        matches!(host, "localhost" | "127.0.0.1")
    }

    /// Validates the endpoint against the exposure policy without any IO.
    ///
    /// An empty endpoint is always invalid. A non-loopback bind must require
    /// authentication; error details contain only policy text, never the
    /// endpoint or any credential material.
    ///
    /// # Errors
    ///
    /// Returns [`StatusError::InvalidConfig`] when the endpoint is empty, or
    /// when a non-loopback bind is configured without `auth_required`.
    pub fn validate(&self) -> Result<(), StatusError> {
        if self.endpoint.trim().is_empty() {
            return Err(StatusError::InvalidConfig {
                detail: "RC endpoint must not be empty".to_owned(),
            });
        }
        if !self.auth_required && !self.is_loopback() {
            return Err(StatusError::InvalidConfig {
                detail: "non-loopback RC bind requires authentication".to_owned(),
            });
        }
        Ok(())
    }
}

/// Configuration of one rclone remote managed through the RC endpoint.
///
/// Parameter values can carry credentials, so [`fmt::Debug`] renders only the
/// parameter keys and never the values. The domain holds this data verbatim
/// and performs no IO on it.
#[derive(Clone, PartialEq, Eq)]
pub struct RemoteConfig {
    name: String,
    provider: String,
    parameters: BTreeMap<String, String>,
}

impl RemoteConfig {
    /// Builds a remote configuration from caller-supplied values.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        provider: impl Into<String>,
        parameters: BTreeMap<String, String>,
    ) -> Self {
        Self {
            name: name.into(),
            provider: provider.into(),
            parameters,
        }
    }

    /// Borrows the remote name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Borrows the provider identifier.
    #[must_use]
    pub fn provider(&self) -> &str {
        &self.provider
    }

    /// Borrows the parameter map; values are opaque to the domain.
    #[must_use]
    pub fn parameters(&self) -> &BTreeMap<String, String> {
        &self.parameters
    }
}

impl fmt::Debug for RemoteConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RemoteConfig")
            .field("name", &self.name)
            .field("provider", &self.provider)
            .field("parameters", &self.parameters.keys().collect::<Vec<_>>())
            .finish()
    }
}

/// A configured rclone mount, as reported by the RC endpoint.
///
/// Both strings are stored verbatim; the domain performs no IO and does not
/// validate that the mount point exists or that the remote is configured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    fs: String,
    mount_point: String,
}

impl MountEntry {
    /// Builds a mount entry from caller-supplied values.
    #[must_use]
    pub fn new(fs: impl Into<String>, mount_point: impl Into<String>) -> Self {
        Self {
            fs: fs.into(),
            mount_point: mount_point.into(),
        }
    }

    /// Borrows the raw filesystem target, for example `gdrive:photos`.
    #[must_use]
    pub fn fs(&self) -> &str {
        &self.fs
    }

    /// Borrows the mount point as reported by the endpoint.
    #[must_use]
    pub fn mount_point(&self) -> &str {
        &self.mount_point
    }

    /// Borrows the remote name, i.e. the text before the first `':'`.
    ///
    /// Returns an empty string when `fs` carries no `':'`, so an unqualified
    /// path never matches a configured remote name.
    #[must_use]
    pub fn remote_name(&self) -> &str {
        self.fs.split_once(':').map_or("", |(name, _)| name)
    }
}

/// Quota and usage snapshot for one remote (spec 006).
///
/// Each measure is present only when the backend reports it; an absent
/// measure is never derived from another field. A remote whose backend has
/// no quota feature is represented by the absence of this snapshot at the
/// port level, not by an all-`None` value presented as a measurement.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RemoteQuota {
    total: Option<u64>,
    used: Option<u64>,
    free: Option<u64>,
    trashed: Option<u64>,
    objects: Option<u64>,
}

impl RemoteQuota {
    /// Builds a quota snapshot from backend-reported measures.
    #[must_use]
    pub const fn new(
        total: Option<u64>,
        used: Option<u64>,
        free: Option<u64>,
        trashed: Option<u64>,
        objects: Option<u64>,
    ) -> Self {
        Self {
            total,
            used,
            free,
            trashed,
            objects,
        }
    }

    /// Total capacity in bytes, when the backend reports it.
    #[must_use]
    pub const fn total(&self) -> Option<u64> {
        self.total
    }

    /// Used bytes, when the backend reports it.
    #[must_use]
    pub const fn used(&self) -> Option<u64> {
        self.used
    }

    /// Free bytes, when the backend reports it.
    #[must_use]
    pub const fn free(&self) -> Option<u64> {
        self.free
    }

    /// Bytes inside the backend trash, when reported.
    #[must_use]
    pub const fn trashed(&self) -> Option<u64> {
        self.trashed
    }

    /// Object count, when the backend reports it.
    #[must_use]
    pub const fn objects(&self) -> Option<u64> {
        self.objects
    }
}

/// One in-flight transfer as reported by the endpoint (spec 006).
///
/// This is job-scoped progress from endpoint statistics, not per-path VFS
/// status: `percentage` is `Some` only when the endpoint supplied a value
/// within `0..=100`. `job_id` is the opaque daemon identifier of the job
/// this transfer belongs to (the spec's `TransferJobView` identifier), when
/// the endpoint linked one; it is what the inline Parar gesture stops.
/// `speed_bps`/`eta_seconds` are endpoint-reported rate measures when
/// supplied as valid values; absence is never guessed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferView {
    name: String,
    percentage: Option<u8>,
    bytes_done: Option<u64>,
    size: Option<u64>,
    job_id: Option<String>,
    speed_bps: Option<u64>,
    eta_seconds: Option<u64>,
}

impl TransferView {
    /// Builds one transfer view without a job link; out-of-range percentages
    /// are dropped.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        percentage: Option<u8>,
        bytes_done: Option<u64>,
        size: Option<u64>,
    ) -> Self {
        Self::new_with_job_id(name, percentage, bytes_done, size, None)
    }

    /// Builds one transfer view linked to its daemon job, when the endpoint
    /// supplied a canonical one; out-of-range percentages are dropped.
    #[must_use]
    pub fn new_with_job_id(
        name: impl Into<String>,
        percentage: Option<u8>,
        bytes_done: Option<u64>,
        size: Option<u64>,
        job_id: Option<String>,
    ) -> Self {
        Self {
            name: name.into(),
            percentage: percentage.filter(|value| *value <= 100),
            bytes_done,
            size,
            job_id,
            speed_bps: None,
            eta_seconds: None,
        }
    }

    /// Attaches endpoint-reported rate measures (whole bytes/second and
    /// seconds remaining) exactly as supplied; `None` stays `None`.
    #[must_use]
    pub fn with_speed_and_eta(mut self, speed_bps: Option<u64>, eta_seconds: Option<u64>) -> Self {
        self.speed_bps = speed_bps;
        self.eta_seconds = eta_seconds;
        self
    }

    /// Borrows the transfer name as reported by the endpoint.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Percentage complete, only within `0..=100` and only when reported.
    #[must_use]
    pub fn percentage(&self) -> Option<u8> {
        self.percentage
    }

    /// Bytes transferred so far, when reported.
    #[must_use]
    pub fn bytes_done(&self) -> Option<u64> {
        self.bytes_done
    }

    /// Total bytes, when reported.
    #[must_use]
    pub fn size(&self) -> Option<u64> {
        self.size
    }

    /// The opaque daemon job this transfer belongs to, when linked.
    #[must_use]
    pub fn job_id(&self) -> Option<&str> {
        self.job_id.as_deref()
    }

    /// Endpoint-reported transfer rate in whole bytes/second, when supplied
    /// as a valid value.
    #[must_use]
    pub fn speed_bps(&self) -> Option<u64> {
        self.speed_bps
    }

    /// Endpoint-reported seconds remaining, when supplied as a valid value.
    #[must_use]
    pub fn eta_seconds(&self) -> Option<u64> {
        self.eta_seconds
    }
}

/// Point-in-time snapshot of endpoint jobs and transfers (spec 006).
///
/// Stopping a job is a final action; this snapshot never implies a paused
/// or resumable transfer, because the endpoint exposes no such primitive.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TransferSnapshot {
    transferring: Vec<TransferView>,
    running_jobs: Vec<String>,
    finished_jobs: Vec<String>,
    failed_jobs: Vec<String>,
}

impl TransferSnapshot {
    /// Builds a snapshot from its parts; failed jobs default to empty.
    #[must_use]
    pub fn new(
        transferring: Vec<TransferView>,
        running_jobs: Vec<String>,
        finished_jobs: Vec<String>,
    ) -> Self {
        Self {
            transferring,
            running_jobs,
            finished_jobs,
            failed_jobs: Vec::new(),
        }
    }

    /// Attaches the session-retained identifiers of copies that terminated
    /// with error (never the daemon's error text); absence stays absence.
    #[must_use]
    pub fn with_failed_jobs(mut self, failed_jobs: Vec<String>) -> Self {
        self.failed_jobs = failed_jobs;
        self
    }

    /// Borrows the in-flight transfers.
    #[must_use]
    pub fn transferring(&self) -> &[TransferView] {
        &self.transferring
    }

    /// Borrows the running job identifiers.
    #[must_use]
    pub fn running_jobs(&self) -> &[String] {
        &self.running_jobs
    }

    /// Borrows the finished job identifiers.
    #[must_use]
    pub fn finished_jobs(&self) -> &[String] {
        &self.finished_jobs
    }

    /// Borrows the failed job identifiers (terminated with error, excluding
    /// jobs this client stopped itself); never carries daemon error text.
    #[must_use]
    pub fn failed_jobs(&self) -> &[String] {
        &self.failed_jobs
    }
}

/// Outcome of starting an asynchronous file copy (spec 006).
///
/// The job identifier is present only when the endpoint supplied one; its
/// absence never means the copy finished — only the transfer snapshot can
/// prove completion.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CopyOutcome {
    job_id: Option<String>,
}

impl CopyOutcome {
    /// Builds an outcome from the endpoint-supplied job identifier.
    #[must_use]
    pub fn new(job_id: Option<String>) -> Self {
        Self { job_id }
    }

    /// Borrows the job identifier, when the endpoint supplied one.
    #[must_use]
    pub fn job_id(&self) -> Option<&str> {
        self.job_id.as_deref()
    }
}

/// Opaque reference to credential material stored outside the domain.
///
/// Only the location is held here; the secret itself never enters the domain.
/// [`fmt::Debug`] deliberately redacts the path so it cannot leak into logs.
#[derive(Clone, PartialEq, Eq)]
pub struct CredentialRef(PathBuf);

impl CredentialRef {
    /// Wraps a credential path without touching the filesystem.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    /// Borrows the referenced path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl fmt::Debug for CredentialRef {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("<credential-ref>")
    }
}

/// An authenticated RC session holding only a reference to its credentials.
///
/// The credential reference is never rendered by [`fmt::Debug`], and this type has
/// no `Display` implementation, so the secret location cannot reach a log or
/// an error message through formatting.
pub struct AuthSession {
    endpoint: String,
    user: String,
    credential_ref: CredentialRef,
    established_at: u64,
    expires_at: Option<u64>,
    bind: BindMode,
}

impl AuthSession {
    /// Builds a session from values supplied by the auth adapter.
    #[must_use]
    pub fn new(
        endpoint: impl Into<String>,
        user: impl Into<String>,
        credential_ref: CredentialRef,
        established_at: u64,
        expires_at: Option<u64>,
        bind: BindMode,
    ) -> Self {
        Self {
            endpoint: endpoint.into(),
            user: user.into(),
            credential_ref,
            established_at,
            expires_at,
            bind,
        }
    }

    /// Borrows the RC endpoint (host and port).
    #[must_use]
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    /// Borrows the authenticated user name.
    #[must_use]
    pub fn user(&self) -> &str {
        &self.user
    }

    /// Borrows the opaque credential reference.
    #[must_use]
    pub fn credential_ref(&self) -> &CredentialRef {
        &self.credential_ref
    }

    /// Tick at which the session was established.
    #[must_use]
    pub const fn established_at(&self) -> u64 {
        self.established_at
    }

    /// Tick at which the session expires, when bounded.
    #[must_use]
    pub const fn expires_at(&self) -> Option<u64> {
        self.expires_at
    }

    /// How the RC endpoint is bound.
    #[must_use]
    pub const fn bind(&self) -> BindMode {
        self.bind
    }

    /// Whether the session is expired at tick `now`.
    ///
    /// A session with no expiry never expires. A bounded session is expired as
    /// soon as `now` reaches its expiry tick.
    #[must_use]
    pub const fn is_expired(&self, now: u64) -> bool {
        match self.expires_at {
            Some(expires_at) => now >= expires_at,
            None => false,
        }
    }
}

impl fmt::Debug for AuthSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AuthSession")
            .field("endpoint", &self.endpoint)
            .field("user", &self.user)
            .field("established_at", &self.established_at)
            .field("expires_at", &self.expires_at)
            .field("bind", &self.bind)
            .finish_non_exhaustive()
    }
}

/// Compares candidate credential bytes with the expected ones.
///
/// The comparison is constant-time with respect to the byte contents so it
/// cannot leak the expected credential through timing.
#[must_use]
pub fn verify_credentials(candidate: &[u8], expected: &[u8]) -> bool {
    bool::from(candidate.ct_eq(expected))
}

/// Rendered overlay emblem for a managed path.
///
/// Mirrors every [`CanonicalState`] except `Unmanaged`, which has no emblem and
/// is suppressed before a decision is produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BadgeKind {
    /// The file is present locally and fully available.
    LocalAvailable,
    /// The file only exists in the remote.
    RemoteOnly,
    /// Only part of the file is cached locally.
    Partial,
    /// The file is queued for upload.
    PendingUpload,
    /// The file is currently being uploaded.
    Uploading,
    /// A transfer or status query failed.
    Error,
    /// The status source could not be queried.
    Unavailable,
    /// The remote connection is down.
    Disconnected,
    /// The VFS cache restarted; state is being rebuilt.
    CacheRestarting,
}

/// Which overlay signals an adapter can actually render.
///
/// Presentation consults these flags before promising an emblem or a progress
/// label; support is a property of the adapter, not of any single path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OverlayCapabilities {
    /// Whether the adapter can draw a per-file emblem.
    pub badge: bool,
    /// Whether the adapter can show a textual progress label.
    pub percentage: bool,
}

/// Overlay support aggregated across the compiled adapters.
///
/// A capability is available when any adapter offers it. An empty adapter
/// registry yields `available == false`, which is what the panel reports as
/// the FR-007 limitation; no adapter is invented to change that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlaySupport {
    badge: bool,
    percentage: bool,
}

impl OverlaySupport {
    /// Aggregates the capabilities of every compiled adapter.
    #[must_use]
    pub fn from_capabilities(adapters: &[OverlayCapabilities]) -> Self {
        Self {
            badge: adapters.iter().any(|adapter| adapter.badge),
            percentage: adapters.iter().any(|adapter| adapter.percentage),
        }
    }

    /// Whether any overlay mechanism is available at all.
    #[must_use]
    pub fn available(&self) -> bool {
        self.badge || self.percentage
    }

    /// Whether a per-file emblem can be drawn.
    #[must_use]
    pub fn badge(&self) -> bool {
        self.badge
    }

    /// Whether a textual progress label can be drawn.
    #[must_use]
    pub fn percentage(&self) -> bool {
        self.percentage
    }
}

/// Immutable, presentation-ready overlay instruction for one [`PathStatus`].
///
/// A decision is keyed by `source_generation`: an unchanged generation means
/// the overlay needs no refresh. Producing one performs no IO, clock read or
/// adapter call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayDecision {
    path: ManagedPath,
    mount_id: String,
    badge: BadgeKind,
    percentage_label: Option<String>,
    source_generation: u64,
    decided_at: u64,
}

impl OverlayDecision {
    /// Derives a decision from a status observation made at tick `now`.
    ///
    /// Returns `None` when the observation cannot be presented: a stale or
    /// future observation, or a state with no emblem (`Unmanaged`). On success
    /// `decided_at` is the supplied tick and `source_generation` is copied from
    /// the status.
    #[must_use]
    pub fn new(status: &PathStatus, now: u64) -> Option<Self> {
        let state = status.current_state_as_of(now)?;
        let badge = match state {
            CanonicalState::LocalAvailable => BadgeKind::LocalAvailable,
            CanonicalState::RemoteOnly => BadgeKind::RemoteOnly,
            CanonicalState::Partial => BadgeKind::Partial,
            CanonicalState::PendingUpload => BadgeKind::PendingUpload,
            CanonicalState::Uploading => BadgeKind::Uploading,
            CanonicalState::Error => BadgeKind::Error,
            CanonicalState::Unavailable => BadgeKind::Unavailable,
            CanonicalState::Disconnected => BadgeKind::Disconnected,
            CanonicalState::CacheRestarting => BadgeKind::CacheRestarting,
            CanonicalState::Unmanaged => return None,
        };
        let percentage_label = if state.is_upload() {
            status
                .current_percentage_as_of(now)
                .map(|percentage| format!("{percentage}%"))
        } else {
            None
        };
        Some(Self {
            path: status.path().clone(),
            mount_id: status.mount_id().to_owned(),
            badge,
            percentage_label,
            source_generation: status.generation(),
            decided_at: now,
        })
    }

    /// Borrows the managed path this decision applies to.
    #[must_use]
    pub fn path(&self) -> &ManagedPath {
        &self.path
    }

    /// Identifier of the mount the path belongs to; empty when unknown.
    #[must_use]
    pub fn mount_id(&self) -> &str {
        &self.mount_id
    }

    /// Emblem to render for this path.
    #[must_use]
    pub const fn badge(&self) -> BadgeKind {
        self.badge
    }

    /// Human-readable progress label (for example `"40%"`), when applicable.
    #[must_use]
    pub fn percentage_label(&self) -> Option<&str> {
        self.percentage_label.as_deref()
    }

    /// Generation of the source observation that produced this decision.
    #[must_use]
    pub const fn source_generation(&self) -> u64 {
        self.source_generation
    }

    /// Tick at which this decision was made.
    #[must_use]
    pub const fn decided_at(&self) -> u64 {
        self.decided_at
    }

    /// Whether this decision differs from `previous` for refresh purposes.
    ///
    /// Only the source generation matters: a new generation requires a refresh,
    /// and the absence of a previous decision always does.
    #[must_use]
    pub const fn has_change_from(&self, previous: Option<&Self>) -> bool {
        match previous {
            None => true,
            Some(previous) => previous.source_generation != self.source_generation,
        }
    }
}

/// User-initiated file-manager actions over a mounted remote (spec 005).
///
/// Only verbs with a real backend primitive exist; pinning, per-file eviction
/// and per-person sharing are deliberately absent because the RC surface
/// cannot honour their semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MenuVerb {
    /// Re-read the containing directory listing from the remote.
    Refresh,
    /// Obtain a public link for the selected path from the backend.
    PublicLink,
    /// Copy the selected file to a destination chosen inside the app
    /// (spec 006); the destination never travels through the shell plugin.
    DownloadCopy,
}

impl MenuVerb {
    /// Stable protocol token sent to the local broker.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Refresh => "REFRESH",
            Self::PublicLink => "PUBLICLINK",
            Self::DownloadCopy => "DOWNLOAD_COPY",
        }
    }
}

/// One menu entry offered for a selection, as gated by the app-side broker.
///
/// Labels are a shell concern and intentionally absent here; the broker only
/// states which verbs apply and whether each is currently enabled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuActionItem {
    verb: MenuVerb,
    enabled: bool,
}

impl MenuActionItem {
    /// Builds one menu item for `verb`.
    #[must_use]
    pub const fn new(verb: MenuVerb, enabled: bool) -> Self {
        Self { verb, enabled }
    }

    /// Verb this item activates.
    #[must_use]
    pub const fn verb(&self) -> MenuVerb {
        self.verb
    }

    /// Whether the backend currently supports the verb for the selection.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }
}

/// Disk-cache level of a mounted VFS, as reported by rclone (spec 013).
///
/// Unknown numeric values stay [`VfsCacheMode::Unknown`]: the domain never
/// guesses a known mode from a value it does not understand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VfsCacheMode {
    Off,
    Minimal,
    Writes,
    Full,
    /// A mode this domain does not recognise.
    #[default]
    Unknown,
}

impl VfsCacheMode {
    /// Maps rclone's numeric `CacheMode` option; out-of-range values stay unknown.
    #[must_use]
    pub const fn from_rc(value: Option<u64>) -> Self {
        match value {
            Some(0) => Self::Off,
            Some(1) => Self::Minimal,
            Some(2) => Self::Writes,
            Some(3) => Self::Full,
            _ => Self::Unknown,
        }
    }

    /// Whether this mode can use a disk cache at all.
    #[must_use]
    pub const fn may_use_disk(self) -> bool {
        matches!(self, Self::Writes | Self::Full)
    }
}

/// Raw VFS cache counters for one filesystem (spec 013).
///
/// Every measure is optional: an absent RC field stays absent and is never
/// derived from another field. `bytes_used` is the cleaner's estimate, not
/// an exact accounting, and is labelled as such by the presentation layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VfsCacheStats {
    cache_mode: VfsCacheMode,
    disk_cache_path: Option<String>,
    bytes_used: Option<u64>,
    max_size: Option<u64>,
    files: Option<u64>,
    errored_files: Option<u64>,
    uploads_queued: Option<u64>,
    uploads_in_progress: Option<u64>,
    metadata_dirs: Option<u64>,
    metadata_files: Option<u64>,
    out_of_space: Option<bool>,
}

impl VfsCacheStats {
    /// Starts a snapshot with the cache mode and the reported disk path.
    #[must_use]
    pub fn new(cache_mode: VfsCacheMode, disk_cache_path: Option<String>) -> Self {
        Self {
            cache_mode,
            disk_cache_path,
            bytes_used: None,
            max_size: None,
            files: None,
            errored_files: None,
            uploads_queued: None,
            uploads_in_progress: None,
            metadata_dirs: None,
            metadata_files: None,
            out_of_space: None,
        }
    }

    /// Records the cache usage counters.
    #[must_use]
    pub fn usage(mut self, bytes_used: Option<u64>, max_size: Option<u64>) -> Self {
        self.bytes_used = bytes_used;
        self.max_size = max_size;
        self
    }

    /// Records the cached-file counters.
    #[must_use]
    pub fn with_files(mut self, files: Option<u64>, errored_files: Option<u64>) -> Self {
        self.files = files;
        self.errored_files = errored_files;
        self
    }

    /// Records the upload queue counters.
    #[must_use]
    pub fn uploads(mut self, queued: Option<u64>, in_progress: Option<u64>) -> Self {
        self.uploads_queued = queued;
        self.uploads_in_progress = in_progress;
        self
    }

    /// Records the metadata cache counters.
    #[must_use]
    pub fn metadata(mut self, dirs: Option<u64>, files: Option<u64>) -> Self {
        self.metadata_dirs = dirs;
        self.metadata_files = files;
        self
    }

    /// Records the out-of-space flag reported by the cache.
    #[must_use]
    pub fn with_out_of_space(mut self, value: Option<bool>) -> Self {
        self.out_of_space = value;
        self
    }

    /// The cache mode read from the endpoint.
    #[must_use]
    pub const fn cache_mode(&self) -> VfsCacheMode {
        self.cache_mode
    }

    /// The disk cache directory, when the endpoint reports one.
    #[must_use]
    pub fn disk_cache_path(&self) -> Option<&str> {
        self.disk_cache_path.as_deref()
    }

    /// Cleaner-estimated bytes in the cache.
    #[must_use]
    pub const fn bytes_used(&self) -> Option<u64> {
        self.bytes_used
    }

    /// Configured cache size limit.
    #[must_use]
    pub const fn max_size(&self) -> Option<u64> {
        self.max_size
    }

    /// Files currently in the cache.
    #[must_use]
    pub const fn files(&self) -> Option<u64> {
        self.files
    }

    /// Files whose cache entry errored.
    #[must_use]
    pub const fn errored_files(&self) -> Option<u64> {
        self.errored_files
    }

    /// Uploads waiting in the queue.
    #[must_use]
    pub const fn uploads_queued(&self) -> Option<u64> {
        self.uploads_queued
    }

    /// Uploads currently in progress.
    #[must_use]
    pub const fn uploads_in_progress(&self) -> Option<u64> {
        self.uploads_in_progress
    }

    /// Metadata-cache directory entries.
    #[must_use]
    pub const fn metadata_dirs(&self) -> Option<u64> {
        self.metadata_dirs
    }

    /// Metadata-cache file entries.
    #[must_use]
    pub const fn metadata_files(&self) -> Option<u64> {
        self.metadata_files
    }

    /// The endpoint's out-of-space flag for the cache, when reported.
    ///
    /// This is a cache condition, never a claim that the system disk is full.
    #[must_use]
    pub const fn out_of_space(&self) -> Option<bool> {
        self.out_of_space
    }

    /// The disk path worth querying for this snapshot, if any.
    ///
    /// Never returns a path for a disabled cache (SC-002), and never an
    /// empty one: the caller can only ask `core/du` when this is `Some`.
    #[must_use]
    pub fn disk_query_path(&self) -> Option<&str> {
        if self.cache_mode == VfsCacheMode::Off {
            return None;
        }
        self.disk_cache_path
            .as_deref()
            .filter(|path| !path.is_empty())
    }
}

/// Disk usage of one directory, as reported by `core/du` (spec 013).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskUsage {
    free: u64,
    available: u64,
    total: u64,
}

impl DiskUsage {
    /// Builds a disk-usage snapshot from endpoint-reported values.
    #[must_use]
    pub const fn new(free: u64, available: u64, total: u64) -> Self {
        Self {
            free,
            available,
            total,
        }
    }

    /// Free bytes on the filesystem.
    #[must_use]
    pub const fn free(&self) -> u64 {
        self.free
    }

    /// Bytes available to unprivileged users.
    #[must_use]
    pub const fn available(&self) -> u64 {
        self.available
    }

    /// Total bytes on the filesystem.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.total
    }
}

/// What the panel may say about one mount's cache (spec 013).
///
/// The variants carry the honesty rules by construction: an ambiguous or
/// unavailable mount never carries numbers, and `Off` is distinct from an
/// active cache that happens to be empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VfsCacheState {
    /// The cache is disabled: there is no disk cache to report.
    Off,
    /// A cache is active with its counters (possibly partially absent).
    Active(VfsCacheStats),
    /// Several VFS instances share this fs: the RC cannot attribute numbers.
    Ambiguous,
    /// The endpoint failed or its payload was invalid: nothing is known.
    Unavailable,
}

/// What the panel may say about the cache directory's disk (spec 013).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskState {
    /// No disk cache exists, so no disk measurement applies.
    NotCached,
    /// Measured usage of the cache directory.
    Measured(DiskUsage),
    /// The disk usage could not be read; no number is shown.
    Unavailable,
}

/// Read-only health snapshot of one mount (spec 013).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VfsHealth {
    fs: String,
    mount_point: String,
    cache: VfsCacheState,
    disk: DiskState,
}

impl VfsHealth {
    /// Classifies one mount observation into an honest snapshot.
    ///
    /// `vfs_count` is how many VFS instances the endpoint reports for the
    /// same fs; `stats` is `None` when the stats call failed or its payload
    /// was invalid; `disk` is `None` when no disk measurement was taken.
    ///
    /// Rules: more than one VFS is [`VfsCacheState::Ambiguous`] regardless of
    /// the numbers offered; an absent stats payload is
    /// [`VfsCacheState::Unavailable`]; a disabled cache is
    /// [`VfsCacheState::Off`] with [`DiskState::NotCached`]; a disk
    /// measurement is attached only to an active cache with a disk path.
    #[must_use]
    pub fn classify(
        fs: impl Into<String>,
        mount_point: impl Into<String>,
        vfs_count: usize,
        stats: Option<VfsCacheStats>,
        disk: Option<DiskUsage>,
    ) -> Self {
        let (cache, disk) = if vfs_count > 1 {
            (VfsCacheState::Ambiguous, DiskState::Unavailable)
        } else {
            match stats {
                None => (VfsCacheState::Unavailable, DiskState::Unavailable),
                Some(stats) if stats.cache_mode() == VfsCacheMode::Off => {
                    (VfsCacheState::Off, DiskState::NotCached)
                }
                Some(stats) => {
                    let disk = match (stats.disk_cache_path(), disk) {
                        (Some(_), Some(usage)) => DiskState::Measured(usage),
                        (Some(_), None) => DiskState::Unavailable,
                        // No reported path: a mode that can use a disk cache
                        // (or an unknown one) must not claim there is none.
                        (None, _) => {
                            if stats.cache_mode() == VfsCacheMode::Unknown
                                || stats.cache_mode().may_use_disk()
                            {
                                DiskState::Unavailable
                            } else {
                                DiskState::NotCached
                            }
                        }
                    };
                    (VfsCacheState::Active(stats), disk)
                }
            }
        };
        Self {
            fs: fs.into(),
            mount_point: mount_point.into(),
            cache,
            disk,
        }
    }

    /// The filesystem this snapshot describes.
    #[must_use]
    pub fn fs(&self) -> &str {
        &self.fs
    }

    /// The mount point as reported by the endpoint.
    #[must_use]
    pub fn mount_point(&self) -> &str {
        &self.mount_point
    }

    /// What may be said about the cache.
    #[must_use]
    pub const fn cache(&self) -> &VfsCacheState {
        &self.cache
    }

    /// What may be said about the cache directory's disk.
    #[must_use]
    pub const fn disk(&self) -> DiskState {
        self.disk
    }
}

/// One pending upload in the VFS writeback queue (spec 015).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VfsQueueItem {
    id: i64,
    name: String,
    size: u64,
    tries: u32,
    uploading: bool,
}

impl VfsQueueItem {
    /// Builds one queue item from the daemon fields.
    #[must_use]
    pub fn new(id: i64, name: impl Into<String>, size: u64, tries: u32, uploading: bool) -> Self {
        Self {
            id,
            name: name.into(),
            size,
            tries,
            uploading,
        }
    }

    /// The daemon's queue id (used to bring its expiry forward).
    #[must_use]
    pub const fn id(&self) -> i64 {
        self.id
    }

    /// The file name as the daemon reports it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Pending bytes for this item.
    #[must_use]
    pub const fn size(&self) -> u64 {
        self.size
    }

    /// How many upload attempts the daemon already made.
    #[must_use]
    pub const fn tries(&self) -> u32 {
        self.tries
    }

    /// Whether the daemon is uploading this item right now.
    #[must_use]
    pub const fn uploading(&self) -> bool {
        self.uploading
    }
}

/// Snapshot of the VFS writeback queue (spec 015).
///
/// The queue only sees files already closed by the writer: it is advisory,
/// never a guarantee that every write reached the remote.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VfsQueueSnapshot {
    items: Vec<VfsQueueItem>,
}

impl VfsQueueSnapshot {
    /// Builds a snapshot from the items the daemon reported.
    #[must_use]
    pub fn new(items: Vec<VfsQueueItem>) -> Self {
        Self { items }
    }

    /// The pending items.
    #[must_use]
    pub fn items(&self) -> &[VfsQueueItem] {
        &self.items
    }

    /// How many uploads are pending.
    #[must_use]
    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    /// Pending bytes, saturating on overflow.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.items
            .iter()
            .fold(0, |total, item| total.saturating_add(item.size))
    }

    /// Whether nothing is pending.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// One completed transfer reported by the daemon (spec 016).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferredItem {
    name: String,
    size: u64,
    bytes: u64,
    error: String,
    what: String,
    group: String,
    src_fs: Option<String>,
    dst_fs: Option<String>,
}

impl TransferredItem {
    /// Builds one history item from the daemon fields.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        size: u64,
        bytes: u64,
        error: impl Into<String>,
        what: impl Into<String>,
        group: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            size,
            bytes,
            error: error.into(),
            what: what.into(),
            group: group.into(),
            src_fs: None,
            dst_fs: None,
        }
    }

    /// Attaches the source and destination filesystems when announced.
    #[must_use]
    pub fn with_fs(mut self, src_fs: Option<String>, dst_fs: Option<String>) -> Self {
        self.src_fs = src_fs;
        self.dst_fs = dst_fs;
        self
    }

    /// The transferred name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The declared size.
    #[must_use]
    pub const fn size(&self) -> u64 {
        self.size
    }

    /// The bytes actually moved.
    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    /// The daemon's error text (empty on success).
    #[must_use]
    pub fn error(&self) -> &str {
        &self.error
    }

    /// What the daemon was doing (`transferring`, `checking`, …).
    #[must_use]
    pub fn what(&self) -> &str {
        &self.what
    }

    /// The job group (`job/N`) that produced this item.
    #[must_use]
    pub fn group(&self) -> &str {
        &self.group
    }

    /// The source filesystem, when announced.
    #[must_use]
    pub fn src_fs(&self) -> Option<&str> {
        self.src_fs.as_deref()
    }

    /// The destination filesystem, when announced.
    #[must_use]
    pub fn dst_fs(&self) -> Option<&str> {
        self.dst_fs.as_deref()
    }

    /// Whether the daemon reported an error for this transfer.
    #[must_use]
    pub fn is_failure(&self) -> bool {
        !self.error.is_empty()
    }
}

/// Completed transfers reported by the daemon (spec 016).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TransferHistory {
    items: Vec<TransferredItem>,
}

impl TransferHistory {
    /// Builds the history from the items the daemon reported.
    #[must_use]
    pub fn new(items: Vec<TransferredItem>) -> Self {
        Self { items }
    }

    /// The completed items.
    #[must_use]
    pub fn items(&self) -> &[TransferredItem] {
        &self.items
    }

    /// How many transfers completed.
    #[must_use]
    pub fn item_count(&self) -> usize {
        self.items.len()
    }

    /// How many of them failed.
    #[must_use]
    pub fn failure_count(&self) -> usize {
        self.items.iter().filter(|item| item.is_failure()).count()
    }

    /// Whether the daemon reported nothing completed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// Intent to keep one remote mounted (spec 017).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountIntent {
    remote: String,
    desired: bool,
    updated_at: u64,
}

impl MountIntent {
    /// Builds one intent entry.
    #[must_use]
    pub fn new(remote: impl Into<String>, desired: bool, updated_at: u64) -> Self {
        Self {
            remote: remote.into(),
            desired,
            updated_at,
        }
    }

    /// The remote this intent refers to.
    #[must_use]
    pub fn remote(&self) -> &str {
        &self.remote
    }

    /// Whether the remote should be mounted.
    #[must_use]
    pub const fn desired(&self) -> bool {
        self.desired
    }

    /// Wall-clock milliseconds of the last update.
    #[must_use]
    pub const fn updated_at(&self) -> u64 {
        self.updated_at
    }
}

/// App-local intent profile; rclone remains the operational truth (spec 017).
///
/// Entries are unique per remote and keep the newest `updated_at`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MountProfile {
    entries: Vec<MountIntent>,
}

impl MountProfile {
    /// Builds a profile, deduplicating by remote and keeping the newest.
    #[must_use]
    pub fn new(entries: Vec<MountIntent>) -> Self {
        let mut profile = Self::default();
        for entry in entries {
            profile.set(entry.remote(), entry.desired(), entry.updated_at());
        }
        profile
    }

    /// The intent entries, sorted by remote.
    #[must_use]
    pub fn entries(&self) -> &[MountIntent] {
        &self.entries
    }

    /// The intent for one remote, if any.
    #[must_use]
    pub fn get(&self, remote: &str) -> Option<&MountIntent> {
        self.entries.iter().find(|entry| entry.remote() == remote)
    }

    /// Records the intent for one remote; an older update never wins.
    pub fn set(&mut self, remote: &str, desired: bool, updated_at: u64) {
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| entry.remote() == remote)
        {
            if updated_at >= entry.updated_at {
                entry.desired = desired;
                entry.updated_at = updated_at;
            }
        } else {
            self.entries
                .push(MountIntent::new(remote.to_owned(), desired, updated_at));
            self.entries
                .sort_by(|left, right| left.remote.cmp(&right.remote));
        }
    }

    /// Forgets one remote (the user removed it).
    pub fn remove(&mut self, remote: &str) {
        self.entries.retain(|entry| entry.remote() != remote);
    }

    /// Whether the profile holds no intent.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// What startup reconciliation should mount (spec 017).
///
/// The type has no unmount field: reconciliation cannot unmount by design.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReconcilePlan {
    to_mount: Vec<String>,
    orphans: Vec<String>,
}

impl ReconcilePlan {
    /// Builds the plan from the reconciliation decision.
    #[must_use]
    pub fn new(to_mount: Vec<String>, orphans: Vec<String>) -> Self {
        Self { to_mount, orphans }
    }

    /// Remotes to mount now (desired, configured and absent).
    #[must_use]
    pub fn to_mount(&self) -> &[String] {
        &self.to_mount
    }

    /// Desired remotes that no longer exist in rclone.
    #[must_use]
    pub fn orphans(&self) -> &[String] {
        &self.orphans
    }

    /// Whether there is nothing to do.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.to_mount.is_empty() && self.orphans.is_empty()
    }
}

/// How the create form may render one provider option (spec 018).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProviderOptionKind {
    Bool,
    Int,
    String,
    /// A value list announced as examples.
    Enum,
    /// A type this client does not render; the field stays text with a warning.
    #[default]
    Unknown,
}

impl ProviderOptionKind {
    /// Maps the daemon's option type; announced examples make it an enum.
    #[must_use]
    pub fn from_rc(option_type: &str, has_examples: bool) -> Self {
        if has_examples {
            return Self::Enum;
        }
        match option_type.to_ascii_lowercase().as_str() {
            "bool" => Self::Bool,
            "int" | "integer" | "int64" | "uint" => Self::Int,
            "string" => Self::String,
            _ => Self::Unknown,
        }
    }
}

/// One option a provider announces (spec 018).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderOption {
    name: String,
    kind: ProviderOptionKind,
    required: bool,
    advanced: bool,
    sensitive: bool,
    default: String,
    help: String,
    examples: Vec<String>,
}

impl ProviderOption {
    /// Builds one option from the daemon fields.
    #[must_use]
    pub fn new(name: impl Into<String>, kind: ProviderOptionKind) -> Self {
        Self {
            name: name.into(),
            kind,
            required: false,
            advanced: false,
            sensitive: false,
            default: String::new(),
            help: String::new(),
            examples: Vec::new(),
        }
    }

    /// Marks the option flags.
    #[must_use]
    pub fn with_flags(mut self, required: bool, advanced: bool, sensitive: bool) -> Self {
        self.required = required;
        self.advanced = advanced;
        self.sensitive = sensitive;
        self
    }

    /// Attaches the default, help and announced examples.
    #[must_use]
    pub fn with_details(
        mut self,
        default: impl Into<String>,
        help: impl Into<String>,
        examples: Vec<String>,
    ) -> Self {
        self.default = default.into();
        self.help = help.into();
        self.examples = examples;
        self
    }

    /// The parameter key (`Name` in the config schema).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// How the form may render it.
    #[must_use]
    pub const fn kind(&self) -> ProviderOptionKind {
        self.kind
    }

    /// Whether the daemon requires it.
    #[must_use]
    pub const fn required(&self) -> bool {
        self.required
    }

    /// Whether it is an advanced option.
    #[must_use]
    pub const fn advanced(&self) -> bool {
        self.advanced
    }

    /// Whether it carries secret material (masked, never logged).
    #[must_use]
    pub const fn sensitive(&self) -> bool {
        self.sensitive
    }

    /// The daemon default, as text.
    #[must_use]
    pub fn default_value(&self) -> &str {
        &self.default
    }

    /// The daemon help line.
    #[must_use]
    pub fn help(&self) -> &str {
        &self.help
    }

    /// The announced values.
    #[must_use]
    pub fn examples(&self) -> &[String] {
        &self.examples
    }
}

/// The options one provider announces (spec 018).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProviderSchema {
    name: String,
    prefix: String,
    options: Vec<ProviderOption>,
}

impl ProviderSchema {
    /// Builds one provider schema.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        prefix: impl Into<String>,
        options: Vec<ProviderOption>,
    ) -> Self {
        Self {
            name: name.into(),
            prefix: prefix.into(),
            options,
        }
    }

    /// The provider name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The provider prefix used in remote configuration.
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Every announced option.
    #[must_use]
    pub fn options(&self) -> &[ProviderOption] {
        &self.options
    }

    /// One announced option by name.
    #[must_use]
    pub fn option(&self, name: &str) -> Option<&ProviderOption> {
        self.options.iter().find(|option| option.name == name)
    }
}

/// What the daemon announced it can do (spec 019).
///
/// Fail-open by design: an unknown map (empty) answers `supports == true`,
/// so a failed discovery never hides an action.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CapabilityMap {
    methods: BTreeSet<String>,
}

impl CapabilityMap {
    /// Builds the map from the announced method paths.
    #[must_use]
    pub fn new(methods: impl IntoIterator<Item = String>) -> Self {
        Self {
            methods: methods.into_iter().collect(),
        }
    }

    /// A map that knows nothing (every action stays available).
    #[must_use]
    pub fn unknown() -> Self {
        Self::default()
    }

    /// Whether the daemon actually answered.
    #[must_use]
    pub fn is_known(&self) -> bool {
        !self.methods.is_empty()
    }

    /// The announced method paths.
    #[must_use]
    pub fn methods(&self) -> &BTreeSet<String> {
        &self.methods
    }

    /// Whether `method` is available; unknown maps answer true.
    #[must_use]
    pub fn supports(&self, method: &str) -> bool {
        self.methods.is_empty() || self.methods.contains(method)
    }
}

/// Features and hashes announced for one fs (spec 019).
///
/// Fail-open like [`CapabilityMap`]: no announced features means unknown.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RemoteFeatures {
    name: String,
    features: BTreeSet<String>,
    hashes: BTreeSet<String>,
}

impl RemoteFeatures {
    /// Builds one fs description from the daemon fields.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        features: impl IntoIterator<Item = String>,
        hashes: impl IntoIterator<Item = String>,
    ) -> Self {
        Self {
            name: name.into(),
            features: features.into_iter().collect(),
            hashes: hashes.into_iter().collect(),
        }
    }

    /// The backend name reported by the daemon.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The enabled feature flags.
    #[must_use]
    pub fn features(&self) -> &BTreeSet<String> {
        &self.features
    }

    /// The supported hash names.
    #[must_use]
    pub fn hashes(&self) -> &BTreeSet<String> {
        &self.hashes
    }

    /// Whether `feature` is enabled; unknown descriptions answer true.
    #[must_use]
    pub fn has_feature(&self, feature: &str) -> bool {
        self.features.is_empty() || self.features.contains(feature)
    }
}

/// One entry of a remote directory (spec 020).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteEntry {
    path: String,
    name: String,
    size: u64,
    is_dir: bool,
}

impl RemoteEntry {
    /// Builds one directory entry.
    #[must_use]
    pub fn new(path: impl Into<String>, name: impl Into<String>, size: u64, is_dir: bool) -> Self {
        Self {
            path: path.into(),
            name: name.into(),
            size,
            is_dir,
        }
    }

    /// The full path reported by the daemon.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// The entry name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The announced size in bytes.
    #[must_use]
    pub const fn size(&self) -> u64 {
        self.size
    }

    /// Whether the entry is a directory.
    #[must_use]
    pub const fn is_dir(&self) -> bool {
        self.is_dir
    }
}

/// A remote operation the browser can offer (spec 020).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteOperation {
    List,
    Stat,
    Mkdir,
    Move,
    Delete,
    Copy,
}

impl RemoteOperation {
    /// Whether the backend features allow the action.
    ///
    /// Unknown features answer true (spec 019: fail-open), so an old daemon
    /// keeps the action visible and the daemon decides.
    #[must_use]
    pub fn enabled_by(self, has_feature: impl Fn(&str) -> bool) -> bool {
        match self {
            Self::List | Self::Stat | Self::Delete => true,
            Self::Mkdir => has_feature("CanHaveEmptyDirectories"),
            Self::Move => has_feature("Move"),
            Self::Copy => has_feature("Copy") || has_feature("ServerSideCopy"),
        }
    }

    /// Whether the action needs an explicit two-step confirmation.
    #[must_use]
    pub const fn destructive(self) -> bool {
        matches!(self, Self::Move | Self::Delete)
    }
}

/// Report of a source/destination verification (spec 021).
///
/// Every list is exactly what the daemon returned: an absent field stays
/// empty and is never filled with an invented name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckReport {
    hash_type: String,
    success: bool,
    status: String,
    differ: Vec<String>,
    missing_on_src: Vec<String>,
    missing_on_dst: Vec<String>,
    errors: Vec<String>,
}

impl CheckReport {
    /// Builds the report header from the daemon fields.
    #[must_use]
    pub fn new(hash_type: impl Into<String>, success: bool, status: impl Into<String>) -> Self {
        Self {
            hash_type: hash_type.into(),
            success,
            status: status.into(),
            differ: Vec::new(),
            missing_on_src: Vec::new(),
            missing_on_dst: Vec::new(),
            errors: Vec::new(),
        }
    }

    /// Attaches the reported lists.
    #[must_use]
    pub fn with_lists(
        mut self,
        differ: Vec<String>,
        missing_on_src: Vec<String>,
        missing_on_dst: Vec<String>,
        errors: Vec<String>,
    ) -> Self {
        self.differ = differ;
        self.missing_on_src = missing_on_src;
        self.missing_on_dst = missing_on_dst;
        self.errors = errors;
        self
    }

    /// The hash used for the comparison.
    #[must_use]
    pub fn hash_type(&self) -> &str {
        &self.hash_type
    }

    /// Whether the daemon reported success.
    #[must_use]
    pub const fn success(&self) -> bool {
        self.success
    }

    /// The daemon's one-line status.
    #[must_use]
    pub fn status(&self) -> &str {
        &self.status
    }

    /// Files that differ.
    #[must_use]
    pub fn differ(&self) -> &[String] {
        &self.differ
    }

    /// Files missing on the source side.
    #[must_use]
    pub fn missing_on_src(&self) -> &[String] {
        &self.missing_on_src
    }

    /// Files missing on the destination side.
    #[must_use]
    pub fn missing_on_dst(&self) -> &[String] {
        &self.missing_on_dst
    }

    /// Errors the daemon reported.
    #[must_use]
    pub fn errors(&self) -> &[String] {
        &self.errors
    }

    /// Whether nothing was reported.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.success
            && self.differ.is_empty()
            && self.missing_on_src.is_empty()
            && self.missing_on_dst.is_empty()
            && self.errors.is_empty()
    }
}

/// Totals of one path (spec 021).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PathMeasure {
    count: u64,
    bytes: u64,
    sizeless: u64,
}

impl PathMeasure {
    /// Builds the measure from the daemon fields.
    #[must_use]
    pub const fn new(count: u64, bytes: u64, sizeless: u64) -> Self {
        Self {
            count,
            bytes,
            sizeless,
        }
    }

    /// How many objects were counted.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// Total bytes.
    #[must_use]
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Objects whose size the backend does not know.
    #[must_use]
    pub const fn sizeless(&self) -> u64 {
        self.sizeless
    }
}

/// One hash line reported by the daemon (spec 021).
///
/// The daemon returns `"<hex>  <relpath>"`; the line is kept as a pair and
/// never re-split into invented fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HashLine {
    hash: String,
    path: String,
}

impl HashLine {
    /// Parses one `"<hex>  <relpath>"` line; malformed lines are rejected.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let (hash, path) = raw.split_once("  ")?;
        if hash.is_empty() || path.is_empty() {
            return None;
        }
        Some(Self {
            hash: hash.to_owned(),
            path: path.to_owned(),
        })
    }

    /// The hex digest.
    #[must_use]
    pub fn hash(&self) -> &str {
        &self.hash
    }

    /// The relative path.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }
}

/// Bandwidth limit state of the daemon (spec 022).
///
/// `-1` in the byte fields means "no limit" on that direction, exactly as the
/// daemon reports it; the state is global to the daemon and lives in memory.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BandwidthState {
    rate: String,
    bytes_per_second: i64,
    tx: i64,
    rx: i64,
}

impl BandwidthState {
    /// Builds the state from the daemon fields.
    #[must_use]
    pub fn new(rate: impl Into<String>, bytes_per_second: i64, tx: i64, rx: i64) -> Self {
        Self {
            rate: rate.into(),
            bytes_per_second,
            tx,
            rx,
        }
    }

    /// The canonical textual rate (`off`, `1Mi`, `1Mi:2Mi`).
    #[must_use]
    pub fn rate(&self) -> &str {
        &self.rate
    }

    /// The overall bytes/s (`-1` when unlimited).
    #[must_use]
    pub const fn bytes_per_second(&self) -> i64 {
        self.bytes_per_second
    }

    /// Upload bytes/s (`-1` when unlimited).
    #[must_use]
    pub const fn tx(&self) -> i64 {
        self.tx
    }

    /// Download bytes/s (`-1` when unlimited).
    #[must_use]
    pub const fn rx(&self) -> i64 {
        self.rx
    }

    /// Whether no limit is applied.
    #[must_use]
    pub const fn is_unlimited(&self) -> bool {
        self.bytes_per_second < 0
    }
}

/// Validates and normalizes one `core/bwlimit` rate (spec 022).
///
/// Grammar (rclone): `off` or `N[.N][suffix]`, one or two sides separated by
/// `:` (`UP:DOWN`). Suffixes are binary (`B|K|M|G|T|P`, optional `i`/`iB`/`B`).
/// Returns `None` for anything this spec rejects: the daemon's `E` suffix is
/// outside the spec's `B|K|M|G|T|P` set and a bare `B` tail after a unit is
/// refused (the daemon rejects `1KB`/`1MB`/`1Bi` too).
#[must_use]
pub fn parse_bandwidth_rate(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut sides = trimmed.split(':');
    let up = parse_bandwidth_side(sides.next()?)?;
    let down = match sides.next() {
        Some(side) => Some(parse_bandwidth_side(side)?),
        None => None,
    };
    if sides.next().is_some() {
        return None;
    }
    Some(match down {
        Some(down) => format!("{up}:{down}"),
        None => up,
    })
}

fn parse_bandwidth_side(raw: &str) -> Option<String> {
    let side = raw.trim();
    if side.eq_ignore_ascii_case("off") {
        return Some("off".to_owned());
    }
    let mut number = String::new();
    let mut rest = "";
    for (index, ch) in side.char_indices() {
        if ch.is_ascii_digit() || ch == '.' {
            number.push(ch);
        } else {
            rest = &side[index..];
            break;
        }
    }
    let well_formed = number
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_digit())
        && number.matches('.').count() <= 1
        && !number.ends_with('.');
    if !well_formed || number.parse::<f64>().is_err() {
        return None;
    }
    if rest.is_empty() {
        return Some(number);
    }
    let mut chars = rest.chars();
    let unit = chars.next()?.to_ascii_uppercase();
    if !"BKMGTP".contains(unit) {
        return None;
    }
    let tail: String = chars.collect();
    if !matches!(tail.to_ascii_lowercase().as_str(), "" | "i" | "ib") {
        return None;
    }
    Some(format!("{number}{unit}"))
}

/// A mount option type as announced by the daemon (spec 014).
///
/// Only types this client can validate are known; anything else is
/// [`MountOptionType::Unknown`] and is never turned into a free-text field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MountOptionType {
    Bool,
    Int,
    String,
    Duration,
    Size,
    /// A daemon enum whose allowed string values are announced as examples.
    Enum,
    /// A type this client does not validate.
    #[default]
    Unknown,
}

impl MountOptionType {
    /// Maps the daemon's `Type` string; unknown names stay unknown.
    #[must_use]
    pub fn from_rc(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "bool" => Self::Bool,
            "int" | "int64" | "uint" => Self::Int,
            "string" => Self::String,
            "duration" => Self::Duration,
            "sizesuffix" => Self::Size,
            _ => Self::Unknown,
        }
    }
}

/// One option the daemon announces for a mount block (spec 014).
///
/// `name` is the CLI name (flat channel) and `field_name` the Go field name
/// (nested `vfsOpt`/`mountOpt` channel); the two are never interchangeable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountOption {
    name: String,
    field_name: String,
    kind: MountOptionType,
    default: String,
    help: String,
    advanced: bool,
    sensitive: bool,
    examples: Vec<String>,
}

impl MountOption {
    /// Builds an option from the daemon's announcement.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        field_name: impl Into<String>,
        kind: MountOptionType,
        default: impl Into<String>,
        help: impl Into<String>,
        advanced: bool,
        sensitive: bool,
    ) -> Self {
        Self {
            name: name.into(),
            field_name: field_name.into(),
            kind,
            default: default.into(),
            help: help.into(),
            advanced,
            sensitive,
            examples: Vec::new(),
        }
    }

    /// Attaches the allowed values of an enum option.
    #[must_use]
    pub fn with_examples(mut self, examples: Vec<String>) -> Self {
        self.examples = examples;
        self
    }

    /// The allowed values announced for an enum option.
    #[must_use]
    pub fn examples(&self) -> &[String] {
        &self.examples
    }

    /// The CLI name of the option.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The Go field name used in the nested `vfsOpt`/`mountOpt` blocks.
    #[must_use]
    pub fn field_name(&self) -> &str {
        &self.field_name
    }

    /// The announced type.
    #[must_use]
    pub const fn kind(&self) -> MountOptionType {
        self.kind
    }

    /// The daemon's default, rendered as text.
    #[must_use]
    pub fn default_value(&self) -> &str {
        &self.default
    }

    /// The daemon's one-line help.
    #[must_use]
    pub fn help(&self) -> &str {
        &self.help
    }

    /// Whether the option is advanced (hidden by default in the dialog).
    #[must_use]
    pub const fn advanced(&self) -> bool {
        self.advanced
    }

    /// Whether the option carries secret material (never shown).
    #[must_use]
    pub const fn sensitive(&self) -> bool {
        self.sensitive
    }

    /// Whether the dialog may expose this option at all.
    ///
    /// Refused: sensitive options, raw passthrough, daemon internals and FUSE
    /// debugging. This is the single allowlist predicate of the feature.
    #[must_use]
    pub fn is_exposable(&self) -> bool {
        if self.sensitive {
            return false;
        }
        let forbidden = |text: &str| {
            let lower = text.to_ascii_lowercase();
            lower.starts_with("daemon")
                || matches!(
                    lower.as_str(),
                    "option"
                        | "debugfuse"
                        | "debug-fuse"
                        | "debug_fuse"
                        | "fuse-flag"
                        | "fuseflag"
                        | "fuse_flag"
                )
        };
        !forbidden(&self.name) && !forbidden(&self.field_name)
    }
}

/// The mount option schema announced by the daemon (spec 014).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MountOptionsSchema {
    vfs: Vec<MountOption>,
    mount: Vec<MountOption>,
}

impl MountOptionsSchema {
    /// Builds the schema from both blocks.
    #[must_use]
    pub fn new(vfs: Vec<MountOption>, mount: Vec<MountOption>) -> Self {
        Self { vfs, mount }
    }

    /// Options of the `vfs` block.
    #[must_use]
    pub fn vfs(&self) -> &[MountOption] {
        &self.vfs
    }

    /// Options of the `mount` block.
    #[must_use]
    pub fn mount(&self) -> &[MountOption] {
        &self.mount
    }
}

/// Which nested block an option belongs to (spec 014).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MountBlock {
    Vfs,
    Mount,
}

impl MountBlock {
    /// The block name as the daemon spells it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vfs => "vfs",
            Self::Mount => "mount",
        }
    }
}

/// System facts the pure validation cannot read itself (spec 014).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MountGuards {
    user_allow_other: bool,
}

impl MountGuards {
    /// Records whether the system's fuse.conf enables `user_allow_other`.
    #[must_use]
    pub const fn new(user_allow_other: bool) -> Self {
        Self { user_allow_other }
    }

    /// Whether `allow-other` may be enabled.
    #[must_use]
    pub const fn user_allow_other(&self) -> bool {
        self.user_allow_other
    }
}

/// The options the user changed for one mount (spec 014).
///
/// Only changed options are stored: an untouched field keeps the daemon's
/// default and is never sent.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MountOptionsDraft {
    vfs: BTreeMap<String, String>,
    mount: BTreeMap<String, String>,
}

impl MountOptionsDraft {
    /// An empty draft (every option at its default).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Selected values of the `vfs` block, keyed by Go field name.
    #[must_use]
    pub fn vfs(&self) -> &BTreeMap<String, String> {
        &self.vfs
    }

    /// Selected values of the `mount` block, keyed by Go field name.
    #[must_use]
    pub fn mount(&self) -> &BTreeMap<String, String> {
        &self.mount
    }

    /// Whether nothing was changed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.vfs.is_empty() && self.mount.is_empty()
    }

    /// Values of one block, keyed by Go field name.
    #[must_use]
    pub fn values(&self, block: MountBlock) -> &BTreeMap<String, String> {
        match block {
            MountBlock::Vfs => &self.vfs,
            MountBlock::Mount => &self.mount,
        }
    }

    /// Mutable values of one block (used by the validation service).
    pub(crate) fn values_mut(&mut self, block: MountBlock) -> &mut BTreeMap<String, String> {
        match block {
            MountBlock::Vfs => &mut self.vfs,
            MountBlock::Mount => &mut self.mount,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_path() -> ManagedPath {
        ManagedPath::new("/mnt/rclone/sample.txt")
    }

    #[test]
    fn managed_path_is_a_pure_newtype() {
        let path = ManagedPath::from(Path::new("/mnt/rclone/sample.txt"));
        assert_eq!(path.as_path(), Path::new("/mnt/rclone/sample.txt"));
        assert_eq!(path, sample_path());
        assert_eq!(
            path.into_path_buf(),
            PathBuf::from("/mnt/rclone/sample.txt")
        );
    }

    #[test]
    fn out_of_range_progress_is_dropped() {
        let status = PathStatus::new(sample_path(), CanonicalState::Uploading, Some(101), 3);
        assert_eq!(status.percentage(), None);
        assert!(status.has_valid_percentage());
    }

    #[test]
    fn progress_is_only_meaningful_for_upload_states() {
        let status = PathStatus::new(sample_path(), CanonicalState::LocalAvailable, Some(50), 3);
        assert_eq!(status.percentage(), None);
        assert_eq!(status.state(), CanonicalState::LocalAvailable);
        assert_eq!(status.generation(), 3);
    }

    /// Proptest-style invariant sweep using `std` only: every byte x every state.
    #[test]
    fn percentage_invariant_holds_for_every_state_and_byte() {
        for state in CanonicalState::ALL {
            for raw in 0u8..=u8::MAX {
                let status = PathStatus::new(sample_path(), state, Some(raw), 7);
                let expected = if state.is_upload() && raw <= 100 {
                    Some(raw)
                } else {
                    None
                };
                assert_eq!(status.percentage(), expected, "state={state:?} raw={raw}");
                assert!(status.has_valid_percentage());
            }
            let absent = PathStatus::new(sample_path(), state, None, 0);
            assert_eq!(absent.percentage(), None);
            assert_eq!(absent.state(), state);
        }
    }

    #[test]
    fn all_ten_fr_002_states_are_canonical() {
        const FR_002: [CanonicalState; 10] = [
            CanonicalState::LocalAvailable,
            CanonicalState::RemoteOnly,
            CanonicalState::Partial,
            CanonicalState::PendingUpload,
            CanonicalState::Uploading,
            CanonicalState::Error,
            CanonicalState::Unavailable,
            CanonicalState::Disconnected,
            CanonicalState::CacheRestarting,
            CanonicalState::Unmanaged,
        ];
        assert_eq!(CanonicalState::ALL.len(), 10);
        assert_eq!(CanonicalState::ALL, FR_002);
        for (index, state) in CanonicalState::ALL.into_iter().enumerate() {
            assert_eq!(state as usize, index, "ALL must match declaration order");
            let uploads = matches!(
                state,
                CanonicalState::PendingUpload | CanonicalState::Uploading
            );
            assert_eq!(state.is_upload(), uploads, "state={state:?}");
        }
        for state in [CanonicalState::Partial, CanonicalState::Error] {
            let status = PathStatus::new(sample_path(), state, Some(50), 1);
            assert!(!state.is_upload());
            assert_eq!(status.percentage(), None);
        }
    }

    #[test]
    fn stale_observation_is_never_presented_as_current() {
        let stale = PathStatus::with_observation(
            sample_path(),
            "fake-mount",
            CanonicalState::Uploading,
            Some(40),
            7,
            true,
            3,
        );
        assert!(stale.stale());
        assert!(stale.is_stale());
        assert_eq!(stale.state(), CanonicalState::Uploading);
        assert_eq!(stale.percentage(), Some(40));
        assert_eq!(stale.mount_id(), "fake-mount");
        assert_eq!(stale.observed_at(), 7);
        assert!(!stale.is_current_as_of(7));
        assert!(!stale.is_current_as_of(u64::MAX));
        assert_eq!(stale.current_state_as_of(7), None);
        assert_eq!(stale.current_state_as_of(u64::MAX), None);
        assert_eq!(stale.current_percentage_as_of(u64::MAX), None);

        let fresh = PathStatus::new(sample_path(), CanonicalState::Uploading, Some(40), 3)
            .with_mount_id("fake-mount")
            .with_observed_at(7)
            .with_stale(false);
        assert!(fresh.is_current_as_of(7));
        assert_eq!(
            fresh.current_state_as_of(7),
            Some(CanonicalState::Uploading)
        );
        assert_eq!(fresh.current_percentage_as_of(7), Some(40));
        assert!(!fresh.is_current_as_of(6), "future tick is not current");
    }

    #[test]
    fn preference_default_carries_no_remote_cache_upload_or_secret() {
        let default = Preference::default();
        assert_eq!(default.theme, "");
        assert_eq!(default.rclone_config_path, PathBuf::new());
        assert!(!default.overlay_enabled);
        assert_eq!(
            default.last_remote_id, None,
            "no remote is selected by default"
        );
        assert_eq!(default.contract, "");
        assert_eq!(
            default.credential_ref, None,
            "no credential reference by default"
        );

        // Cache/upload/status state belongs to rclone, never to Preference.
        let rendered = format!("{default:?}").to_ascii_lowercase();
        for banned in ["cache", "upload", "secret", "token", "password"] {
            assert!(
                !rendered.contains(banned),
                "default must not carry {banned}"
            );
        }
    }

    #[test]
    fn preference_round_trips_every_field() {
        let preference = Preference {
            theme: "dark".to_string(),
            rclone_config_path: PathBuf::from("/home/user/.config/rclone/rclone.conf"),
            overlay_enabled: true,
            last_remote_id: Some("gdrive".to_string()),
            contract: "upstream".to_string(),
            credential_ref: Some("credential:gdrive".to_string()),
        };
        assert_eq!(preference.theme, "dark");
        assert_eq!(
            preference.rclone_config_path,
            PathBuf::from("/home/user/.config/rclone/rclone.conf")
        );
        assert!(preference.overlay_enabled);
        assert_eq!(preference.last_remote_id.as_deref(), Some("gdrive"));
        assert_eq!(preference.contract, "upstream");
        assert_eq!(
            preference.credential_ref.as_deref(),
            Some("credential:gdrive")
        );
        assert_eq!(preference.clone(), preference);
    }

    #[test]
    fn overlay_decision_from_upload_status() {
        let status = PathStatus::with_observation(
            sample_path(),
            "fake-mount",
            CanonicalState::Uploading,
            Some(40),
            7,
            false,
            42,
        );
        let decision = OverlayDecision::new(&status, 9)
            .expect("a current upload status must produce an overlay decision");
        assert_eq!(decision.path(), &sample_path());
        assert_eq!(decision.mount_id(), "fake-mount");
        assert_eq!(decision.badge(), BadgeKind::Uploading);
        assert_eq!(decision.percentage_label(), Some("40%"));
        assert_eq!(decision.source_generation(), 42);
        assert_eq!(decision.decided_at(), 9);
    }

    #[test]
    fn overlay_decision_suppresses_unmanaged_and_stale() {
        let unmanaged = PathStatus::with_observation(
            sample_path(),
            "fake-mount",
            CanonicalState::Unmanaged,
            None,
            7,
            false,
            1,
        );
        assert_eq!(OverlayDecision::new(&unmanaged, 7), None);

        let stale = PathStatus::with_observation(
            sample_path(),
            "fake-mount",
            CanonicalState::Uploading,
            Some(40),
            7,
            true,
            2,
        );
        assert_eq!(OverlayDecision::new(&stale, 7), None);

        let future = PathStatus::with_observation(
            sample_path(),
            "fake-mount",
            CanonicalState::Uploading,
            Some(40),
            8,
            false,
            3,
        );
        assert_eq!(OverlayDecision::new(&future, 7), None);
    }

    #[test]
    fn overlay_decision_change_is_generation_only() {
        let decide = |generation: u64, now: u64| {
            OverlayDecision::new(
                &PathStatus::new(
                    sample_path(),
                    CanonicalState::Uploading,
                    Some(40),
                    generation,
                ),
                now,
            )
            .expect("a current upload status must produce an overlay decision")
        };
        let first = decide(5, 7);
        let same_generation = decide(5, 11);
        let next_generation = decide(6, 7);

        assert!(!same_generation.has_change_from(Some(&first)));
        assert!(next_generation.has_change_from(Some(&first)));
        assert!(first.has_change_from(None));
    }
}

#[cfg(test)]
mod provider_kind_tests {
    use super::ProviderOptionKind;

    #[test]
    fn from_rc_maps_known_types_and_announced_examples() {
        assert_eq!(
            ProviderOptionKind::from_rc("bool", false),
            ProviderOptionKind::Bool
        );
        assert_eq!(
            ProviderOptionKind::from_rc("int", false),
            ProviderOptionKind::Int
        );
        assert_eq!(
            ProviderOptionKind::from_rc("string", false),
            ProviderOptionKind::String
        );
        assert_eq!(
            ProviderOptionKind::from_rc("CommaSepList", true),
            ProviderOptionKind::Enum
        );
        assert_eq!(
            ProviderOptionKind::from_rc("CommaSepList", false),
            ProviderOptionKind::Unknown
        );
    }
}

#[cfg(test)]
mod remote_operation_tests {
    use super::RemoteOperation;

    fn features(announced: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |feature| announced.contains(&feature)
    }

    #[test]
    fn enablement_follows_the_announced_features() {
        assert!(RemoteOperation::List.enabled_by(features(&[])));
        assert!(RemoteOperation::Delete.enabled_by(features(&[])));
        assert!(RemoteOperation::Mkdir.enabled_by(features(&["CanHaveEmptyDirectories"])));
        assert!(!RemoteOperation::Mkdir.enabled_by(features(&[])));
        assert!(RemoteOperation::Move.enabled_by(features(&["Move"])));
        assert!(!RemoteOperation::Move.enabled_by(features(&[])));
        assert!(RemoteOperation::Copy.enabled_by(features(&["Copy"])));
        assert!(!RemoteOperation::Copy.enabled_by(features(&[])));
    }

    #[test]
    fn only_move_and_delete_are_destructive() {
        for operation in [
            RemoteOperation::List,
            RemoteOperation::Stat,
            RemoteOperation::Mkdir,
            RemoteOperation::Move,
            RemoteOperation::Delete,
            RemoteOperation::Copy,
        ] {
            assert_eq!(
                operation.destructive(),
                matches!(operation, RemoteOperation::Move | RemoteOperation::Delete),
                "{operation:?}"
            );
        }
    }
}

#[cfg(test)]
mod file_tools_tests {
    use super::{CheckReport, HashLine};

    #[test]
    fn hash_lines_reject_malformed_input() {
        assert!(HashLine::parse("not a line").is_none());
        assert!(HashLine::parse("  only-path").is_none());
        assert!(HashLine::parse("hash  ").is_none());
        let line = HashLine::parse("abc123  dir/a.txt").expect("a valid line");
        assert_eq!(line.hash(), "abc123");
        assert_eq!(line.path(), "dir/a.txt");
    }

    #[test]
    fn a_report_is_clean_only_without_findings() {
        assert!(CheckReport::new("md5", true, "0 differences found").is_clean());
        assert!(!CheckReport::new("md5", false, "1 differences found").is_clean());
        assert!(!CheckReport::new("md5", true, "ok")
            .with_lists(vec!["a".to_owned()], vec![], vec![], vec![])
            .is_clean());
        assert!(!CheckReport::new("md5", true, "ok")
            .with_lists(vec![], vec![], vec![], vec!["boom".to_owned()])
            .is_clean());
    }
}
