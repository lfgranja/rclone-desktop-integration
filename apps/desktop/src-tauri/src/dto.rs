use rclone_domain::{
    BandwidthState, CanonicalState, CheckReport, CopyOutcome, DiskState, HashLine, MountIntent,
    MountLiveness, MountOption, MountOptionType, MountOptionsSchema, OverlaySupport, PathMeasure,
    PathStatus, ProviderOptionKind, ProviderSchema, RemoteEntry, RemoteFeatures, RemoteLifecycle,
    RemoteLifecycleEntry, RemoteQuota, TransferHistory, TransferSnapshot, TransferView,
    VfsCacheMode, VfsCacheState, VfsCacheStats, VfsHealth, VfsQueueSnapshot,
};
use rclone_infra::OverlayHostStatus;
use serde::{Deserialize, Serialize};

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

/// One in-flight transfer crossing the IPC boundary (spec 006).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TransferViewDto {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percentage: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_done: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed_bps: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eta_seconds: Option<u64>,
}

impl From<&TransferView> for TransferViewDto {
    fn from(view: &TransferView) -> Self {
        Self {
            name: view.name().to_owned(),
            percentage: view.percentage(),
            bytes_done: view.bytes_done(),
            size: view.size(),
            job_id: view.job_id().map(str::to_owned),
            speed_bps: view.speed_bps(),
            eta_seconds: view.eta_seconds(),
        }
    }
}

/// Jobs/transfers snapshot crossing the IPC boundary (spec 006).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TransferSnapshotDto {
    pub transferring: Vec<TransferViewDto>,
    pub running_jobs: Vec<String>,
    pub finished_jobs: Vec<String>,
    pub failed_jobs: Vec<String>,
}

impl From<&TransferSnapshot> for TransferSnapshotDto {
    fn from(snapshot: &TransferSnapshot) -> Self {
        Self {
            transferring: snapshot
                .transferring()
                .iter()
                .map(TransferViewDto::from)
                .collect(),
            running_jobs: snapshot.running_jobs().to_vec(),
            finished_jobs: snapshot.finished_jobs().to_vec(),
            failed_jobs: snapshot.failed_jobs().to_vec(),
        }
    }
}

/// Remote quota crossing the IPC boundary (spec 006). Each measure is
/// present only when the backend reported it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoteQuotaDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub free: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trashed: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objects: Option<u64>,
}

impl From<&RemoteQuota> for RemoteQuotaDto {
    fn from(quota: &RemoteQuota) -> Self {
        Self {
            total: quota.total(),
            used: quota.used(),
            free: quota.free(),
            trashed: quota.trashed(),
            objects: quota.objects(),
        }
    }
}

/// Copy start outcome crossing the IPC boundary (spec 006).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CopyOutcomeDto {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_id: Option<String>,
}

impl From<&CopyOutcome> for CopyOutcomeDto {
    fn from(outcome: &CopyOutcome) -> Self {
        Self {
            job_id: outcome.job_id().map(str::to_owned),
        }
    }
}

/// One precondition check in the first-run diagnostics payload (spec 009).
/// `id` and `status` are closed vocabularies; no free-form detail crosses
/// the boundary, so no path or secret can leak through this struct.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetupCheckDto {
    pub id: &'static str,
    pub status: &'static str,
}

/// Sanitized first-run diagnostics crossing the IPC boundary (spec 009).
/// `ready` mirrors the startup contract (valid endpoint + valid
/// credential); advisory checks (binary, daemon port) never flip it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetupDiagnosticsDto {
    pub ready: bool,
    pub family: &'static str,
    pub checks: Vec<SetupCheckDto>,
}

/// Outcome of a first-run setup action crossing the IPC boundary (spec
/// 010): a closed `code` vocabulary only — no paths, no secret bytes, no
/// free-form detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SetupActionDto {
    pub ok: bool,
    pub code: &'static str,
}

/// Outcome of an OAuth wizard operation crossing the IPC boundary
/// (spec 010 tranche 2): a closed status/code vocabulary plus, while
/// running, the daemon-exposed loopback authorization URL. No daemon
/// error text, parameter value or session secret crosses here.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct OAuthWizardDto {
    pub status: &'static str,
    pub auth_url: Option<String>,
    pub code: &'static str,
}

impl std::fmt::Debug for OAuthWizardDto {
    /// Manual impl: the authorization URL embeds a session state and
    /// is never rendered into debug output.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OAuthWizardDto")
            .field("status", &self.status)
            .field("auth_url_present", &self.auth_url.is_some())
            .field("code", &self.code)
            .finish()
    }
}

/// Sanitized VFS health payload crossing the IPC boundary (spec 013).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VfsHealthDto {
    pub fs: String,
    pub mount_point: String,
    pub cache: VfsCacheStateDto,
    pub disk: DiskStateDto,
    /// Probe verdict (spec 024); absent only when the mount was not probed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub liveness: Option<LivenessDto>,
}

impl VfsHealthDto {
    /// Builds the payload from one assembled health plus its probe verdict.
    #[must_use]
    pub fn new(health: &VfsHealth, liveness: Option<MountLiveness>) -> Self {
        Self {
            fs: health.fs().to_owned(),
            mount_point: health.mount_point().to_owned(),
            cache: VfsCacheStateDto::from(health.cache()),
            disk: DiskStateDto::from(health.disk()),
            liveness: liveness.map(LivenessDto::from),
        }
    }
}

/// What one probe proved about a mount (spec 024).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LivenessDto {
    Responsive,
    Slow,
    Unresponsive,
    Disconnected,
    StaleAfterResume,
}

impl From<MountLiveness> for LivenessDto {
    fn from(liveness: MountLiveness) -> Self {
        match liveness {
            MountLiveness::Responsive => Self::Responsive,
            MountLiveness::Slow => Self::Slow,
            MountLiveness::Unresponsive => Self::Unresponsive,
            MountLiveness::Disconnected => Self::Disconnected,
            MountLiveness::StaleAfterResume => Self::StaleAfterResume,
        }
    }
}

/// Honest cache verdict for one mount: numbers exist only for `active`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum VfsCacheStateDto {
    Off,
    Active(VfsCacheStatsDto),
    Ambiguous,
    Unavailable,
}

impl From<&VfsCacheState> for VfsCacheStateDto {
    fn from(state: &VfsCacheState) -> Self {
        match state {
            VfsCacheState::Off => Self::Off,
            VfsCacheState::Active(counters) => Self::Active(VfsCacheStatsDto::from(counters)),
            VfsCacheState::Ambiguous => Self::Ambiguous,
            VfsCacheState::Unavailable => Self::Unavailable,
        }
    }
}

/// Cache counters; an absent RC field is omitted, never zero-filled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VfsCacheStatsDto {
    pub cache_mode: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disk_cache_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bytes_used: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errored_files: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploads_queued: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uploads_in_progress: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata_dirs: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata_files: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub out_of_space: Option<bool>,
}

impl From<&VfsCacheStats> for VfsCacheStatsDto {
    fn from(stats: &VfsCacheStats) -> Self {
        Self {
            cache_mode: cache_mode_name(stats.cache_mode()),
            disk_cache_path: stats.disk_cache_path().map(str::to_owned),
            bytes_used: stats.bytes_used(),
            max_size: stats.max_size(),
            files: stats.files(),
            errored_files: stats.errored_files(),
            uploads_queued: stats.uploads_queued(),
            uploads_in_progress: stats.uploads_in_progress(),
            metadata_dirs: stats.metadata_dirs(),
            metadata_files: stats.metadata_files(),
            out_of_space: stats.out_of_space(),
        }
    }
}

/// What the panel may say about the cache directory's disk (spec 013).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DiskStateDto {
    NotCached,
    Measured {
        free: u64,
        available: u64,
        total: u64,
    },
    Unavailable,
}

impl From<DiskState> for DiskStateDto {
    fn from(state: DiskState) -> Self {
        match state {
            DiskState::NotCached => Self::NotCached,
            DiskState::Measured(usage) => Self::Measured {
                free: usage.free(),
                available: usage.available(),
                total: usage.total(),
            },
            DiskState::Unavailable => Self::Unavailable,
        }
    }
}

/// One mount option the dialog may expose (spec 014).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MountOptionDto {
    pub name: String,
    pub field_name: String,
    pub kind: &'static str,
    pub default: String,
    pub help: String,
    pub advanced: bool,
    pub examples: Vec<String>,
}

impl From<&MountOption> for MountOptionDto {
    fn from(option: &MountOption) -> Self {
        Self {
            name: option.name().to_owned(),
            field_name: option.field_name().to_owned(),
            kind: mount_option_kind_name(option.kind()),
            default: option.default_value().to_owned(),
            help: option.help().to_owned(),
            advanced: option.advanced(),
            examples: option.examples().to_vec(),
        }
    }
}

/// The mount option schema crossing the IPC boundary (spec 014).
///
/// Only exposable options are listed: sensitive values, raw passthrough,
/// daemon internals and FUSE debugging never leave the backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MountOptionsSchemaDto {
    pub vfs: Vec<MountOptionDto>,
    pub mount: Vec<MountOptionDto>,
}

impl From<&MountOptionsSchema> for MountOptionsSchemaDto {
    fn from(schema: &MountOptionsSchema) -> Self {
        let exposable = |options: &[MountOption]| {
            options
                .iter()
                .filter(|option| option.is_exposable())
                .map(MountOptionDto::from)
                .collect()
        };
        Self {
            vfs: exposable(schema.vfs()),
            mount: exposable(schema.mount()),
        }
    }
}

/// One chosen option sent by the dialog (spec 014).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MountSelectionDto {
    pub block: String,
    pub field: String,
    pub value: String,
}

fn mount_option_kind_name(kind: MountOptionType) -> &'static str {
    match kind {
        MountOptionType::Bool => "bool",
        MountOptionType::Int => "int",
        MountOptionType::String => "string",
        MountOptionType::Duration => "duration",
        MountOptionType::Size => "size",
        MountOptionType::Enum => "enum",
        MountOptionType::Unknown => "unknown",
    }
}

fn cache_mode_name(mode: VfsCacheMode) -> &'static str {
    match mode {
        VfsCacheMode::Off => "off",
        VfsCacheMode::Minimal => "minimal",
        VfsCacheMode::Writes => "writes",
        VfsCacheMode::Full => "full",
        VfsCacheMode::Unknown => "unknown",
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

/// One pending upload crossing the IPC boundary (spec 015).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnmountQueueItemDto {
    pub id: i64,
    pub name: String,
    pub size: u64,
    pub tries: u32,
    pub uploading: bool,
}

/// Pending uploads of one mount (spec 015).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnmountQueueDto {
    pub fs: String,
    pub mount_point: String,
    pub observable: bool,
    pub item_count: usize,
    pub total_bytes: u64,
    pub items: Vec<UnmountQueueItemDto>,
}

impl UnmountQueueDto {
    /// Builds the payload from one plan entry and its queue snapshot.
    #[must_use]
    pub fn new(fs: &str, mount_point: &str, snapshot: &VfsQueueSnapshot) -> Self {
        Self {
            fs: fs.to_owned(),
            mount_point: mount_point.to_owned(),
            observable: true,
            item_count: snapshot.item_count(),
            total_bytes: snapshot.total_bytes(),
            items: snapshot
                .items()
                .iter()
                .map(|item| UnmountQueueItemDto {
                    id: item.id(),
                    name: item.name().to_owned(),
                    size: item.size(),
                    tries: item.tries(),
                    uploading: item.uploading(),
                })
                .collect(),
        }
    }

    /// Builds the payload for a mount whose queue could not be read.
    #[must_use]
    pub fn unobservable(fs: &str, mount_point: &str) -> Self {
        Self {
            fs: fs.to_owned(),
            mount_point: mount_point.to_owned(),
            observable: false,
            item_count: 0,
            total_bytes: 0,
            items: Vec::new(),
        }
    }
}

/// One completed transfer crossing the IPC boundary (spec 016).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferredItemDto {
    pub name: String,
    pub size: u64,
    pub bytes: u64,
    pub error: String,
    pub what: String,
    pub group: String,
    pub src_fs: Option<String>,
    pub dst_fs: Option<String>,
}

/// Completed transfers crossing the IPC boundary (spec 016).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferHistoryDto {
    pub items: Vec<TransferredItemDto>,
}

impl From<&TransferHistory> for TransferHistoryDto {
    fn from(history: &TransferHistory) -> Self {
        Self {
            items: history
                .items()
                .iter()
                .map(|item| TransferredItemDto {
                    name: item.name().to_owned(),
                    size: item.size(),
                    bytes: item.bytes(),
                    error: item.error().to_owned(),
                    what: item.what().to_owned(),
                    group: item.group().to_owned(),
                    src_fs: item.src_fs().map(str::to_owned),
                    dst_fs: item.dst_fs().map(str::to_owned),
                })
                .collect(),
        }
    }
}

/// One mount intent crossing the IPC boundary (spec 017).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MountIntentDto {
    pub remote: String,
    pub desired: bool,
    pub updated_at: u64,
}

impl From<&MountIntent> for MountIntentDto {
    fn from(intent: &MountIntent) -> Self {
        Self {
            remote: intent.remote().to_owned(),
            desired: intent.desired(),
            updated_at: intent.updated_at(),
        }
    }
}

/// Outcome of one reconciliation attempt (spec 017).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReconcileOutcomeDto {
    pub remote: String,
    pub outcome: String,
}

/// One provider option crossing the IPC boundary (spec 018).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderOptionDto {
    pub name: String,
    pub kind: String,
    pub required: bool,
    pub advanced: bool,
    pub sensitive: bool,
    pub default: String,
    pub help: String,
    pub examples: Vec<String>,
}

/// One provider schema crossing the IPC boundary (spec 018).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSchemaDto {
    pub name: String,
    pub prefix: String,
    pub options: Vec<ProviderOptionDto>,
}

impl From<&ProviderSchema> for ProviderSchemaDto {
    fn from(schema: &ProviderSchema) -> Self {
        Self {
            name: schema.name().to_owned(),
            prefix: schema.prefix().to_owned(),
            options: schema
                .options()
                .iter()
                .map(|option| ProviderOptionDto {
                    name: option.name().to_owned(),
                    kind: provider_kind_name(option.kind()).to_owned(),
                    required: option.required(),
                    advanced: option.advanced(),
                    sensitive: option.sensitive(),
                    // A secret default never crosses the IPC nor renders as a
                    // visible placeholder.
                    default: if option.sensitive() {
                        String::new()
                    } else {
                        option.default_value().to_owned()
                    },
                    help: option.help().to_owned(),
                    examples: option.examples().to_vec(),
                })
                .collect(),
        }
    }
}

fn provider_kind_name(kind: ProviderOptionKind) -> &'static str {
    match kind {
        ProviderOptionKind::Bool => "bool",
        ProviderOptionKind::Int => "int",
        ProviderOptionKind::String => "string",
        ProviderOptionKind::Enum => "enum",
        ProviderOptionKind::Unknown => "unknown",
    }
}

/// The daemon's announced RC methods (spec 019).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapabilitiesDto {
    pub methods: Vec<String>,
}

/// Features and hashes of one fs (spec 019).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteFeaturesDto {
    pub name: String,
    pub features: Vec<String>,
    pub hashes: Vec<String>,
}

impl RemoteFeaturesDto {
    /// Builds the payload from one fs description.
    #[must_use]
    pub fn from_features(features: &RemoteFeatures) -> Self {
        Self {
            name: features.name().to_owned(),
            features: features.features().iter().cloned().collect(),
            hashes: features.hashes().iter().cloned().collect(),
        }
    }
}

/// One remote directory entry crossing the IPC boundary (spec 020).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteEntryDto {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
}

impl From<&RemoteEntry> for RemoteEntryDto {
    fn from(entry: &RemoteEntry) -> Self {
        Self {
            path: entry.path().to_owned(),
            name: entry.name().to_owned(),
            size: entry.size(),
            is_dir: entry.is_dir(),
        }
    }
}

/// Report of a source/destination verification (spec 021).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckReportDto {
    pub hash_type: String,
    pub success: bool,
    pub status: String,
    pub differ: Vec<String>,
    pub missing_on_src: Vec<String>,
    pub missing_on_dst: Vec<String>,
    pub errors: Vec<String>,
}

impl From<&CheckReport> for CheckReportDto {
    fn from(report: &CheckReport) -> Self {
        Self {
            hash_type: report.hash_type().to_owned(),
            success: report.success(),
            status: report.status().to_owned(),
            differ: report.differ().to_vec(),
            missing_on_src: report.missing_on_src().to_vec(),
            missing_on_dst: report.missing_on_dst().to_vec(),
            errors: report.errors().to_vec(),
        }
    }
}

/// One hash line crossing the IPC boundary (spec 021).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HashLineDto {
    pub hash: String,
    pub path: String,
}

impl From<&HashLine> for HashLineDto {
    fn from(line: &HashLine) -> Self {
        Self {
            hash: line.hash().to_owned(),
            path: line.path().to_owned(),
        }
    }
}

/// Totals of one path crossing the IPC boundary (spec 021).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PathMeasureDto {
    pub count: u64,
    pub bytes: u64,
    pub sizeless: u64,
}

impl From<PathMeasure> for PathMeasureDto {
    fn from(measure: PathMeasure) -> Self {
        Self {
            count: measure.count(),
            bytes: measure.bytes(),
            sizeless: measure.sizeless(),
        }
    }
}

/// Bandwidth limit crossing the IPC boundary (spec 022).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BandwidthStateDto {
    pub rate: String,
    pub bytes_per_second: i64,
    pub tx: i64,
    pub rx: i64,
}

impl From<&BandwidthState> for BandwidthStateDto {
    fn from(state: &BandwidthState) -> Self {
        Self {
            rate: state.rate().to_owned(),
            bytes_per_second: state.bytes_per_second(),
            tx: state.tx(),
            rx: state.rx(),
        }
    }
}
