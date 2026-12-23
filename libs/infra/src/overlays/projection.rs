//! Ephemeral overlay projection published by the app process (ADR 0005).
//!
//! The publisher consumes canonical [`PathStatus`] values that already flowed
//! through the single [`rclone_domain::StatusSource`] port and writes a
//! derived, TTL-bound snapshot that thin shell extensions may read in O(1).
//! It never queries rclone, never sees credentials and never persists beyond
//! the runtime directory: the full retained snapshot is rewritten on every
//! successful publish cycle, and paths absent from the current cycle are
//! evicted instead of surviving by inertia.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rclone_domain::{
    BadgeKind, CanonicalState, ManagedPath, OverlayDecision, OverlayDecisionService, OverlayError,
    PathStatus,
};

use crate::storage::SecureFileCreator;

/// Schema version of the published snapshot.
pub const PROJECTION_SCHEMA_VERSION: u64 = 1;

/// Default time-to-live of a published snapshot, in milliseconds.
pub const DEFAULT_TTL_MS: u64 = 5_000;

/// Compact visual vocabulary mapped from the nine domain [`BadgeKind`]s.
///
/// The domain keeps its exact badges; this infra-level mapping is the only
/// place that knows icon families, so shells never learn canonical states.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BadgeVisual {
    /// Fully available locally.
    Available,
    /// Only present in the remote.
    Remote,
    /// Partially cached locally.
    Partial,
    /// Queued or currently uploading (progress stays in the panel).
    Syncing,
    /// A transfer or status query failed.
    Error,
    /// Observed unavailable, disconnected or cache-restarting.
    Unavailable,
}

impl BadgeVisual {
    /// Every visual family, in increasing precedence order.
    pub const ALL: [Self; 6] = [
        Self::Available,
        Self::Remote,
        Self::Partial,
        Self::Unavailable,
        Self::Syncing,
        Self::Error,
    ];

    /// Maps every domain badge onto its visual family (total over `BadgeKind`).
    #[must_use]
    pub const fn from_badge(badge: BadgeKind) -> Self {
        match badge {
            BadgeKind::LocalAvailable => Self::Available,
            BadgeKind::RemoteOnly => Self::Remote,
            BadgeKind::Partial => Self::Partial,
            BadgeKind::PendingUpload | BadgeKind::Uploading => Self::Syncing,
            BadgeKind::Error => Self::Error,
            BadgeKind::Unavailable | BadgeKind::Disconnected | BadgeKind::CacheRestarting => {
                Self::Unavailable
            }
        }
    }

    /// Stable serialized name used in the snapshot and by shell themes.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Available => "ok",
            Self::Remote => "remote",
            Self::Partial => "partial",
            Self::Syncing => "syncing",
            Self::Error => "error",
            Self::Unavailable => "unavailable",
        }
    }

    /// Parses a serialized name back; `None` for unknown values.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "ok" => Some(Self::Available),
            "remote" => Some(Self::Remote),
            "partial" => Some(Self::Partial),
            "syncing" => Some(Self::Syncing),
            "error" => Some(Self::Error),
            "unavailable" => Some(Self::Unavailable),
            _ => None,
        }
    }

    /// Folder-aggregation precedence; higher wins.
    #[must_use]
    pub const fn precedence(self) -> u8 {
        match self {
            Self::Available => 0,
            Self::Remote => 1,
            Self::Partial => 2,
            Self::Unavailable => 3,
            Self::Syncing => 4,
            Self::Error => 5,
        }
    }
}

/// One presentable path in the projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionEntry {
    /// Absolute managed path (already classified inside a mount).
    pub path: PathBuf,
    /// Visual family derived in infra from the domain badge.
    pub badge: BadgeVisual,
    /// Canonical state behind the badge (diagnostics; shells may ignore it).
    pub state: CanonicalState,
    /// Generation of the observation that produced this entry.
    pub generation: u64,
}

/// Immutable snapshot written to the runtime directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionSnapshot {
    /// Wire schema version.
    pub schema_version: u64,
    /// Wall-clock publication time (ms since epoch at the Tauri boundary).
    pub generated_at_ms: u64,
    /// Wall-clock expiry; readers treat `now > expires_at_ms` as no badge.
    pub expires_at_ms: u64,
    /// Monotonic high-water mark of generations ever published (0 when
    /// none). Never regresses across eviction or app restart, so readers can
    /// safely treat a smaller value as an outdated snapshot.
    pub generation: u64,
    /// Managed roots the entries belong to (lexical short-circuit for shells).
    pub roots: Vec<PathBuf>,
    /// Presentable entries, sorted by path.
    pub entries: Vec<ProjectionEntry>,
}

impl ProjectionSnapshot {
    /// Whether this snapshot may be presented as current at `now_ms`.
    #[must_use]
    pub const fn is_fresh(&self, now_ms: u64) -> bool {
        self.generated_at_ms <= now_ms && now_ms <= self.expires_at_ms
    }

    /// O(1)-style lookup: exact path match, only while fresh.
    #[must_use]
    pub fn badge_at(&self, path: &Path, now_ms: u64) -> Option<BadgeVisual> {
        if !self.is_fresh(now_ms) {
            return None;
        }
        self.entries
            .binary_search_by(|entry| entry.path.as_path().cmp(path))
            .ok()
            .map(|index| self.entries[index].badge)
    }

    fn to_json(&self) -> Result<String, OverlayError> {
        let entries: Vec<serde_json::Value> = self
            .entries
            .iter()
            .map(|entry| {
                serde_json::json!({
                    "path": entry.path.to_string_lossy(),
                    "badge": entry.badge.as_str(),
                    "state": canonical_name(entry.state),
                    "generation": entry.generation,
                })
            })
            .collect();
        let roots: Vec<serde_json::Value> = self
            .roots
            .iter()
            .map(|root| serde_json::json!(root.to_string_lossy()))
            .collect();
        let value = serde_json::json!({
            "schemaVersion": self.schema_version,
            "generatedAtMs": self.generated_at_ms,
            "expiresAtMs": self.expires_at_ms,
            "generation": self.generation,
            "roots": roots,
            "entries": entries,
        });
        serde_json::to_string(&value).map_err(|_| OverlayError::Failed {
            detail: "overlay projection serialization failed".to_owned(),
        })
    }
}

/// Publishes ephemeral snapshots derived from canonical statuses.
///
/// Constructed by the desktop bridge when a runtime directory is available;
/// without one the app simply publishes nothing and the panel keeps working
/// under the FR-007 limitation.
#[derive(Debug)]
pub struct OverlayProjectionPublisher {
    destination: PathBuf,
    roots: Vec<PathBuf>,
    ttl_ms: u64,
    retained: Mutex<Retained>,
}

#[derive(Debug, Default)]
struct Retained {
    decisions: Vec<OverlayDecision>,
    snapshot: Option<ProjectionSnapshot>,
    /// Highest snapshot generation ever published by this publisher; the
    /// snapshot `generation` never regresses even when the entry carrying
    /// the maximum is evicted.
    last_generation: u64,
}

impl OverlayProjectionPublisher {
    /// Builds a publisher writing to `destination` with the default TTL.
    ///
    /// The generation high-water mark is seeded from an existing snapshot at
    /// `destination` (best effort), so a restarted app never publishes a
    /// smaller generation than the previous process left on disk.
    #[must_use]
    pub fn new(destination: impl Into<PathBuf>, roots: Vec<PathBuf>) -> Self {
        let destination = destination.into();
        let last_generation = existing_generation(&destination);
        Self {
            destination,
            roots,
            ttl_ms: DEFAULT_TTL_MS,
            retained: Mutex::new(Retained {
                last_generation,
                ..Retained::default()
            }),
        }
    }

    /// Overrides the snapshot TTL in milliseconds (0 disables freshness).
    #[must_use]
    pub fn with_ttl(mut self, ttl_ms: u64) -> Self {
        self.ttl_ms = ttl_ms;
        self
    }

    /// Destination file of the published snapshot.
    #[must_use]
    pub fn destination(&self) -> &Path {
        &self.destination
    }

    /// Publishes the full retained snapshot for one poll cycle.
    ///
    /// `now_ms` is the same tick handed to the status query (wall-clock ms at
    /// the Tauri boundary). Paths absent from this cycle — or present only as
    /// unmanaged/stale/future — are evicted from the retained map.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::Failed`] when the snapshot cannot be written
    /// atomically; the detail never contains a secret or file content.
    pub fn publish(
        &self,
        statuses: &[PathStatus],
        now_ms: u64,
    ) -> Result<ProjectionSnapshot, OverlayError> {
        let decisions = current_decisions(statuses, now_ms);
        let entries = entries_with_folder_aggregation(&decisions);
        let entries_generation = entries
            .iter()
            .map(|entry| entry.generation)
            .max()
            .unwrap_or(0);
        // One lock scope for the whole publish: concurrent publishes (the
        // Tauri status and remotes commands share this publisher) must
        // serialize, so the on-disk order matches the in-memory high-water
        // mark. The atomic write happens under the lock on purpose.
        let mut retained = self.retained.lock().map_err(|_| OverlayError::Failed {
            detail: "overlay projection state lock poisoned".to_owned(),
        })?;
        let generation = retained.last_generation.max(entries_generation);
        let snapshot = ProjectionSnapshot {
            schema_version: PROJECTION_SCHEMA_VERSION,
            generated_at_ms: now_ms,
            expires_at_ms: now_ms.saturating_add(self.ttl_ms),
            generation,
            roots: self.roots.clone(),
            entries,
        };
        let bytes = snapshot.to_json()?;
        SecureFileCreator::write_atomic(&self.destination, bytes.as_bytes()).map_err(|err| {
            OverlayError::Failed {
                detail: format!("overlay projection write failed: {err}"),
            }
        })?;
        retained.last_generation = generation;
        retained.decisions = decisions;
        retained.snapshot = Some(snapshot.clone());
        Ok(snapshot)
    }

    /// Publishes refreshed statuses merged into the retained decisions
    /// (spec 005): paths not being refreshed keep their badges, refreshed
    /// paths whose fresh observation yields no decision are evicted, and
    /// the generation never regresses. This is the post-`REFRESH` path —
    /// plain [`Self::publish`] would truncate the snapshot to the single
    /// refreshed path.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::Failed`] when the retained-state lock is
    /// poisoned or the atomic snapshot write fails.
    pub fn publish_refreshed(
        &self,
        statuses: &[PathStatus],
        now_ms: u64,
    ) -> Result<ProjectionSnapshot, OverlayError> {
        let fresh = current_decisions(statuses, now_ms);
        let refreshed_paths: Vec<ManagedPath> = statuses
            .iter()
            .map(|status| status.path().clone())
            .collect();
        let mut retained = self.retained.lock().map_err(|_| OverlayError::Failed {
            detail: "overlay projection state lock poisoned".to_owned(),
        })?;
        retained
            .decisions
            .retain(|decision| !refreshed_paths.contains(decision.path()));
        retained.decisions.extend(fresh);
        let entries = entries_with_folder_aggregation(&retained.decisions);
        let entries_generation = entries
            .iter()
            .map(|entry| entry.generation)
            .max()
            .unwrap_or(0);
        let generation = retained.last_generation.max(entries_generation);
        let snapshot = ProjectionSnapshot {
            schema_version: PROJECTION_SCHEMA_VERSION,
            generated_at_ms: now_ms,
            expires_at_ms: now_ms.saturating_add(self.ttl_ms),
            generation,
            roots: self.roots.clone(),
            entries,
        };
        let bytes = snapshot.to_json()?;
        SecureFileCreator::write_atomic(&self.destination, bytes.as_bytes()).map_err(|err| {
            OverlayError::Failed {
                detail: format!("overlay projection write failed: {err}"),
            }
        })?;
        retained.last_generation = generation;
        retained.snapshot = Some(snapshot.clone());
        Ok(snapshot)
    }

    /// Badge for an exact path from the last retained snapshot, while fresh.
    #[must_use]
    pub fn badge_at(&self, path: &Path, now_ms: u64) -> Option<BadgeVisual> {
        let retained = self.retained.lock().ok()?;
        retained
            .snapshot
            .as_ref()
            .and_then(|snapshot| snapshot.badge_at(path, now_ms))
    }

    /// Decisions retained from the last publish (changed-only diff source).
    #[must_use]
    pub fn retained_decisions(&self) -> Vec<OverlayDecision> {
        match self.retained.lock() {
            Ok(retained) => retained.decisions.clone(),
            Err(_) => Vec::new(),
        }
    }

    /// Diagnostic oracle: badge for `path` read back from a snapshot file.
    ///
    /// A missing file is not an error — it means no projection is current.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::Failed`] when the file exists but cannot be
    /// read or parsed as a projection snapshot.
    pub fn read_badge_at(
        destination: &Path,
        path: &Path,
        now_ms: u64,
    ) -> Result<Option<BadgeVisual>, OverlayError> {
        let bytes = match std::fs::read(destination) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(err) => {
                return Err(OverlayError::Failed {
                    detail: format!("overlay projection read failed: {err}"),
                });
            }
        };
        let text = String::from_utf8(bytes).map_err(|_| OverlayError::Failed {
            detail: "overlay projection is not valid UTF-8".to_owned(),
        })?;
        let value: serde_json::Value =
            serde_json::from_str(&text).map_err(|_| OverlayError::Failed {
                detail: "overlay projection is not valid JSON".to_owned(),
            })?;
        let expires_at_ms = value
            .get("expiresAtMs")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        let generated_at_ms = value
            .get("generatedAtMs")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(u64::MAX);
        if !(generated_at_ms <= now_ms && now_ms <= expires_at_ms) {
            return Ok(None);
        }
        if value
            .get("schemaVersion")
            .and_then(serde_json::Value::as_u64)
            != Some(PROJECTION_SCHEMA_VERSION)
        {
            return Err(OverlayError::Failed {
                detail: "overlay projection schema version unsupported".to_owned(),
            });
        }
        let target = path.to_string_lossy();
        let roots = value
            .get("roots")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| OverlayError::Failed {
                detail: "overlay projection has no roots array".to_owned(),
            })?;
        let inside_roots = roots.iter().any(|root| {
            root.as_str().is_some_and(|root| {
                let root = root.trim_end_matches('/');
                target.as_ref() == root || target.as_ref().starts_with(&format!("{root}/"))
            })
        });
        if !inside_roots {
            return Ok(None);
        }
        let entries = value
            .get("entries")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| OverlayError::Failed {
                detail: "overlay projection has no entries array".to_owned(),
            })?;
        for entry in entries {
            if entry.get("path").and_then(serde_json::Value::as_str) == Some(target.as_ref()) {
                let Some(name) = entry.get("badge").and_then(serde_json::Value::as_str) else {
                    return Ok(None);
                };
                return Ok(BadgeVisual::from_name(name));
            }
        }
        Ok(None)
    }
}

/// Best-effort generation of an existing snapshot at `destination`.
///
/// A missing, unreadable or foreign file yields 0: seeding must never make
/// the publisher fail to start.
fn existing_generation(destination: &Path) -> u64 {
    let Ok(bytes) = std::fs::read(destination) else {
        return 0;
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return 0;
    };
    value
        .get("generation")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0)
}

fn canonical_name(state: CanonicalState) -> &'static str {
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

fn state_from_decision_badge(badge: BadgeKind) -> CanonicalState {
    match badge {
        BadgeKind::LocalAvailable => CanonicalState::LocalAvailable,
        BadgeKind::RemoteOnly => CanonicalState::RemoteOnly,
        BadgeKind::Partial => CanonicalState::Partial,
        BadgeKind::PendingUpload => CanonicalState::PendingUpload,
        BadgeKind::Uploading => CanonicalState::Uploading,
        BadgeKind::Error => CanonicalState::Error,
        BadgeKind::Unavailable => CanonicalState::Unavailable,
        BadgeKind::Disconnected => CanonicalState::Disconnected,
        BadgeKind::CacheRestarting => CanonicalState::CacheRestarting,
    }
}

/// Best current decision per path (mirrors the domain dedup rule).
fn current_decisions(statuses: &[PathStatus], now_ms: u64) -> Vec<OverlayDecision> {
    let service = OverlayDecisionService;
    let mut best: BTreeMap<&ManagedPath, &PathStatus> = BTreeMap::new();
    for status in statuses {
        // Filter unpresentable observations *before* dedup (domain plan
        // rule): a stale/future/unmanaged duplicate with a higher
        // generation must never shadow a current managed observation.
        let Some(state) = status.current_state_as_of(now_ms) else {
            continue;
        };
        if state == CanonicalState::Unmanaged {
            continue;
        }
        let is_newer = match best.get(status.path()) {
            Some(existing) => {
                (status.generation(), status.observed_at())
                    > (existing.generation(), existing.observed_at())
            }
            None => true,
        };
        if is_newer {
            best.insert(status.path(), status);
        }
    }
    best.values()
        .filter_map(|status| service.decide(status, now_ms))
        .collect()
}

fn entries_with_folder_aggregation(decisions: &[OverlayDecision]) -> Vec<ProjectionEntry> {
    let mut entries: Vec<ProjectionEntry> = decisions
        .iter()
        .map(|decision| ProjectionEntry {
            path: decision.path().as_path().to_path_buf(),
            badge: BadgeVisual::from_badge(decision.badge()),
            state: state_from_decision_badge(decision.badge()),
            generation: decision.source_generation(),
        })
        .collect();
    let own_paths: Vec<PathBuf> = entries.iter().map(|entry| entry.path.clone()).collect();
    let mut by_parent: BTreeMap<PathBuf, Vec<ProjectionEntry>> = BTreeMap::new();
    for entry in &entries {
        if let Some(parent) = entry.path.parent() {
            by_parent
                .entry(parent.to_path_buf())
                .or_default()
                .push(entry.clone());
        }
    }
    for (parent, children) in by_parent {
        if own_paths.contains(&parent) {
            continue;
        }
        if let Some(aggregate) = aggregate_entries(&children) {
            entries.push(aggregate);
        }
    }
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    entries
}

fn aggregate_entries(children: &[ProjectionEntry]) -> Option<ProjectionEntry> {
    let parent = children.first()?.path.parent()?.to_path_buf();
    let badge = aggregate_visuals(children.iter().map(|child| child.badge))?;
    let representative = children
        .iter()
        .filter(|child| child.badge == badge)
        .max_by(|left, right| {
            left.generation
                .cmp(&right.generation)
                .then_with(|| left.path.cmp(&right.path))
        })?;
    Some(ProjectionEntry {
        path: parent,
        badge,
        state: representative.state,
        generation: children
            .iter()
            .map(|child| child.generation)
            .max()
            .unwrap_or(0),
    })
}

fn aggregate_visuals(visuals: impl IntoIterator<Item = BadgeVisual>) -> Option<BadgeVisual> {
    visuals.into_iter().max_by_key(|visual| visual.precedence())
}

// The projection writes into a Unix runtime directory through secure file
// modes; most tests exercise that Unix-only surface, and the pure mapping
// tests ride along in the same module (also skipped on non-Unix).
#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use rclone_domain::{CanonicalState, ManagedPath, PathStatus};
    use std::sync::Arc;

    fn status(path: &str, state: CanonicalState, generation: u64) -> PathStatus {
        PathStatus::with_observation(
            ManagedPath::new(path),
            "mnt",
            state,
            None,
            1,
            false,
            generation,
        )
    }

    fn publisher(dir: &Path) -> OverlayProjectionPublisher {
        OverlayProjectionPublisher::new(
            dir.join("overlay-projection.json"),
            vec![PathBuf::from("/mnt/rclone")],
        )
    }

    #[test]
    fn badge_mapping_is_total_over_every_domain_badge() {
        for badge in [
            BadgeKind::LocalAvailable,
            BadgeKind::RemoteOnly,
            BadgeKind::Partial,
            BadgeKind::PendingUpload,
            BadgeKind::Uploading,
            BadgeKind::Error,
            BadgeKind::Unavailable,
            BadgeKind::Disconnected,
            BadgeKind::CacheRestarting,
        ] {
            let visual = BadgeVisual::from_badge(badge);
            assert_eq!(BadgeVisual::from_name(visual.as_str()), Some(visual));
        }
        assert_eq!(
            BadgeVisual::from_badge(BadgeKind::PendingUpload),
            BadgeVisual::Syncing
        );
        assert_eq!(
            BadgeVisual::from_badge(BadgeKind::Uploading),
            BadgeVisual::Syncing
        );
        assert_eq!(
            BadgeVisual::from_badge(BadgeKind::CacheRestarting),
            BadgeVisual::Unavailable
        );
    }

    #[test]
    fn publish_writes_fresh_snapshot_and_evicts_absent_paths() {
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = publisher(dir.path());
        let snapshot = publisher
            .publish(
                &[
                    status("/mnt/rclone/a.txt", CanonicalState::LocalAvailable, 3),
                    status("/mnt/rclone/b.txt", CanonicalState::Uploading, 4),
                ],
                10,
            )
            .expect("publish");
        assert_eq!(snapshot.generation, 4);
        assert_eq!(snapshot.expires_at_ms, 10 + DEFAULT_TTL_MS);
        assert_eq!(
            publisher.badge_at(Path::new("/mnt/rclone/a.txt"), 11),
            Some(BadgeVisual::Available)
        );
        assert_eq!(
            publisher.badge_at(Path::new("/mnt/rclone/b.txt"), 11),
            Some(BadgeVisual::Syncing)
        );
        assert_eq!(
            publisher.badge_at(Path::new("/mnt/rclone/a.txt"), 99_999),
            None
        );

        // Next cycle without a.txt: evicted already at this publication.
        let snapshot = publisher
            .publish(
                &[status(
                    "/mnt/rclone/b.txt",
                    CanonicalState::LocalAvailable,
                    5,
                )],
                20,
            )
            .expect("republish");
        assert!(!snapshot
            .entries
            .iter()
            .any(|entry| entry.path == Path::new("/mnt/rclone/a.txt")));
        assert_eq!(
            publisher.badge_at(Path::new("/mnt/rclone/b.txt"), 21),
            Some(BadgeVisual::Available)
        );
    }

    #[test]
    fn publish_refreshed_keeps_other_paths_badges() {
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = publisher(dir.path());
        publisher
            .publish(
                &[
                    status("/mnt/rclone/a.txt", CanonicalState::LocalAvailable, 3),
                    status("/mnt/rclone/b.txt", CanonicalState::Uploading, 4),
                ],
                10,
            )
            .expect("publish");
        let snapshot = publisher
            .publish_refreshed(
                &[status("/mnt/rclone/a.txt", CanonicalState::RemoteOnly, 7)],
                20,
            )
            .expect("publish refreshed");
        assert_eq!(snapshot.generation, 7);
        assert_eq!(
            publisher.badge_at(Path::new("/mnt/rclone/a.txt"), 21),
            Some(BadgeVisual::Remote)
        );
        assert_eq!(
            publisher.badge_at(Path::new("/mnt/rclone/b.txt"), 21),
            Some(BadgeVisual::Syncing),
            "unrelated paths must survive a single-path refresh"
        );
    }

    #[test]
    fn folder_aggregation_injects_parent_with_highest_precedence() {
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = publisher(dir.path());
        let snapshot = publisher
            .publish(
                &[
                    status("/mnt/rclone/dir/ok.txt", CanonicalState::LocalAvailable, 1),
                    status("/mnt/rclone/dir/bad.txt", CanonicalState::Error, 2),
                    status("/mnt/rclone/dir/sync.txt", CanonicalState::PendingUpload, 3),
                ],
                10,
            )
            .expect("publish");
        let parent = snapshot
            .entries
            .iter()
            .find(|entry| entry.path == Path::new("/mnt/rclone/dir"))
            .expect("parent entry injected");
        assert_eq!(parent.badge, BadgeVisual::Error);
        assert_eq!(parent.generation, 3);
    }

    #[test]
    fn unmanaged_stale_and_future_observations_never_enter() {
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = publisher(dir.path());
        let stale = PathStatus::with_observation(
            ManagedPath::new("/mnt/rclone/stale.txt"),
            "mnt",
            CanonicalState::LocalAvailable,
            None,
            1,
            true,
            9,
        );
        let snapshot = publisher
            .publish(
                &[
                    status("/mnt/rclone/x.txt", CanonicalState::Unmanaged, 9),
                    stale,
                ],
                10,
            )
            .expect("publish");
        assert_eq!(snapshot.entries.len(), 0);
        assert_eq!(snapshot.generation, 0);
    }

    #[test]
    fn unmanaged_duplicate_never_shadows_current_managed_observation() {
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = publisher(dir.path());
        let snapshot = publisher
            .publish(
                &[
                    status("/mnt/rclone/a.txt", CanonicalState::Unmanaged, 9),
                    status("/mnt/rclone/a.txt", CanonicalState::LocalAvailable, 3),
                ],
                10,
            )
            .expect("publish");
        assert_eq!(
            snapshot.badge_at(Path::new("/mnt/rclone/a.txt"), 11),
            Some(BadgeVisual::Available)
        );
    }

    #[test]
    fn snapshot_generation_never_regresses_when_max_entry_is_evicted() {
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = publisher(dir.path());
        let first = publisher
            .publish(&[status("/mnt/rclone/a.txt", CanonicalState::Error, 9)], 10)
            .expect("first publish");
        let second = publisher
            .publish(
                &[status(
                    "/mnt/rclone/b.txt",
                    CanonicalState::LocalAvailable,
                    2,
                )],
                20,
            )
            .expect("second publish");
        assert_eq!(first.generation, 9);
        assert_eq!(second.generation, 9);
    }

    #[test]
    fn restarted_publisher_resumes_generation_from_disk() {
        let dir = tempfile::tempdir().expect("tempdir");
        let first = publisher(dir.path());
        let published = first
            .publish(&[status("/mnt/rclone/a.txt", CanonicalState::Error, 9)], 10)
            .expect("first publish");
        assert_eq!(published.generation, 9);
        drop(first);
        let second = publisher(dir.path());
        let resumed = second
            .publish(
                &[status(
                    "/mnt/rclone/b.txt",
                    CanonicalState::LocalAvailable,
                    2,
                )],
                20,
            )
            .expect("publish after restart");
        assert_eq!(resumed.generation, 9);
    }

    #[test]
    fn oracle_rejects_foreign_schema_and_paths_outside_roots() {
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = publisher(dir.path());
        publisher
            .publish(
                &[status("/mnt/rclone/a.txt", CanonicalState::Partial, 1)],
                10,
            )
            .expect("publish");
        let destination = publisher.destination().to_path_buf();
        assert_eq!(
            OverlayProjectionPublisher::read_badge_at(
                &destination,
                Path::new("/mnt/rclone-evil/a.txt"),
                11,
            )
            .expect("outside roots oracle"),
            None
        );
        // The roots half alone must suppress a badge the entry map contains.
        let planted = dir.path().join("planted.json");
        std::fs::write(
            &planted,
            r#"{"schemaVersion":1,"generatedAtMs":1,"expiresAtMs":999999999,"generation":1,"roots":["/mnt/rclone"],"entries":[{"path":"/mnt/rclone-evil/a.txt","badge":"ok","state":"LocalAvailable","generation":1}]}"#,
        )
        .expect("write planted snapshot");
        assert_eq!(
            OverlayProjectionPublisher::read_badge_at(
                &planted,
                Path::new("/mnt/rclone-evil/a.txt"),
                11,
            )
            .expect("planted oracle read"),
            None
        );
        let foreign = dir.path().join("foreign.json");
        std::fs::write(
            &foreign,
            r#"{"schemaVersion":99,"generatedAtMs":1,"expiresAtMs":999999999,"roots":["/mnt/rclone"],"entries":[{"path":"/mnt/rclone/a.txt","badge":"ok"}]}"#,
        )
        .expect("write foreign snapshot");
        assert!(OverlayProjectionPublisher::read_badge_at(
            &foreign,
            Path::new("/mnt/rclone/a.txt"),
            11,
        )
        .is_err());
    }

    #[cfg(unix)]
    #[test]
    fn snapshot_file_is_atomic_secure_and_secret_free() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = publisher(dir.path());
        publisher
            .publish(
                &[status("/mnt/rclone/a.txt", CanonicalState::Partial, 1)],
                10,
            )
            .expect("publish");
        let destination = publisher.destination();
        let mode = std::fs::metadata(destination)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600);
        let text = std::fs::read_to_string(destination).expect("read snapshot");
        assert!(!text.contains("credential"));
        assert!(!text.contains("password"));
        assert_eq!(
            OverlayProjectionPublisher::read_badge_at(
                destination,
                Path::new("/mnt/rclone/a.txt"),
                11
            )
            .expect("oracle read"),
            Some(BadgeVisual::Partial)
        );
        assert_eq!(
            OverlayProjectionPublisher::read_badge_at(
                destination,
                Path::new("/mnt/rclone/a.txt"),
                99_999
            )
            .expect("expired oracle read"),
            None
        );
        assert_eq!(
            OverlayProjectionPublisher::read_badge_at(
                &dir.path().join("missing.json"),
                Path::new("/mnt/rclone/a.txt"),
                11,
            )
            .expect("missing oracle read"),
            None
        );
    }

    proptest::proptest! {
        #[test]
        fn aggregation_is_commutative_and_dominant(
            left in 0usize..BadgeVisual::ALL.len(),
            right in 0usize..BadgeVisual::ALL.len(),
        ) {
            let a = BadgeVisual::ALL[left];
            let b = BadgeVisual::ALL[right];
            let forward = aggregate_visuals([a, b]);
            let backward = aggregate_visuals([b, a]);
            proptest::prop_assert_eq!(forward, backward);
            let winner = forward.expect("two visuals aggregate");
            proptest::prop_assert!(winner.precedence() >= a.precedence());
            proptest::prop_assert!(winner.precedence() >= b.precedence());
        }
    }

    #[test]
    fn publisher_is_usable_behind_arc() {
        let dir = tempfile::tempdir().expect("tempdir");
        let publisher = Arc::new(publisher(dir.path()));
        let clone = Arc::clone(&publisher);
        let handle = std::thread::spawn(move || {
            clone
                .publish(&[status("/mnt/rclone/a.txt", CanonicalState::Error, 1)], 10)
                .expect("publish from thread")
        });
        let snapshot = handle.join().expect("thread join");
        assert_eq!(snapshot.entries.len(), 2); // file + injected parent folder
    }
}
