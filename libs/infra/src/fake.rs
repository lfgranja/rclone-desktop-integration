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

/// Deterministic status source backed by an in-memory table.
#[derive(Debug, Clone, Default)]
pub struct FakeStatusSource {
    entries: HashMap<PathBuf, FakeStatus>,
    generation: u64,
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
        }
    }

    /// Overrides the generation attached to every answer.
    #[must_use]
    pub fn with_generation(mut self, generation: u64) -> Self {
        self.generation = generation;
        self
    }
}

impl StatusSource for FakeStatusSource {
    async fn query(&self, paths: &[ManagedPath]) -> Result<Vec<PathStatus>, StatusError> {
        // Answers in caller order; unknown paths are canonically Unmanaged.
        std::future::ready(Ok(paths
            .iter()
            .map(|path| {
                let entry = self.entries.get(path.as_path());
                let state = entry.map_or(CanonicalState::Unmanaged, |value| value.state);
                let percentage = entry.and_then(|value| value.percentage);
                PathStatus::new(path.clone(), state, percentage, self.generation)
            })
            .collect()))
        .await
    }
}
