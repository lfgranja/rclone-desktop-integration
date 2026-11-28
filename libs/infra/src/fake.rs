//! In-memory, deterministic [`StatusSource`] used by contract tests.

use std::collections::HashMap;
use std::path::PathBuf;

use rclone_domain::{CanonicalState, ManagedPath, PathStatus, StatusError, StatusSource};

/// One canned observation for a managed path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FakeStatus {
    /// Canonical state reported for the path.
    pub state: CanonicalState,
    /// Raw progress; normalized by [`PathStatus::new`].
    pub percentage: Option<u8>,
}

/// Constant mount id used by every answer unless overridden by a builder.
const DEFAULT_MOUNT_ID: &str = "fake-mount";
/// Deterministic initial observation tick; no clock or IO is consulted.
const DEFAULT_OBSERVED_AT: u64 = 1;

/// Deterministic status source backed by an in-memory table.
#[derive(Debug, Clone)]
pub struct FakeStatusSource {
    entries: HashMap<PathBuf, FakeStatus>,
    generation: u64,
    mount_id: String,
    observed_at: u64,
    stale: bool,
}

impl FakeStatusSource {
    /// Builds a source from `(path, state, percentage)` triples.
    #[must_use]
    pub fn new<I>(entries: I, generation: u64) -> Self
    where
        I: IntoIterator<Item = (ManagedPath, CanonicalState, Option<u8>)>,
    {
        let table = entries
            .into_iter()
            .map(|(path, state, percentage)| {
                (path.into_path_buf(), FakeStatus { state, percentage })
            })
            .collect();
        Self {
            entries: table,
            generation,
            mount_id: DEFAULT_MOUNT_ID.to_owned(),
            observed_at: DEFAULT_OBSERVED_AT,
            stale: false,
        }
    }

    /// Overrides the generation attached to every answer.
    #[must_use]
    pub fn with_generation(mut self, generation: u64) -> Self {
        self.generation = generation;
        self
    }

    /// Overrides the mount id attached to every answer.
    #[must_use]
    pub fn with_mount_id(mut self, mount_id: impl Into<String>) -> Self {
        self.mount_id = mount_id.into();
        self
    }

    /// Overrides the observation tick attached to every answer.
    #[must_use]
    pub fn with_observed_at(mut self, observed_at: u64) -> Self {
        self.observed_at = observed_at;
        self
    }

    /// Marks every answer stale (`true`) or current (`false`).
    #[must_use]
    pub fn with_stale(mut self, stale: bool) -> Self {
        self.stale = stale;
        self
    }
}

impl Default for FakeStatusSource {
    fn default() -> Self {
        Self::new(Vec::new(), 0)
    }
}

impl StatusSource for FakeStatusSource {
    async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
        // Answers in caller order; unknown paths are canonically Unmanaged.
        // Mount id, tick and staleness come from source config: no IO, no secrets.
        std::future::ready(Ok(paths
            .iter()
            .map(|path| {
                let entry = self.entries.get(path.as_path());
                let state = entry.map_or(CanonicalState::Unmanaged, |value| value.state);
                let percentage = entry.and_then(|value| value.percentage);
                PathStatus::with_observation(
                    path.clone(),
                    self.mount_id.as_str(),
                    state,
                    percentage,
                    self.observed_at,
                    self.stale,
                    self.generation,
                )
            })
            .collect()))
        .await
    }
}
