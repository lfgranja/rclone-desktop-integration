//! Pure planning of overlay changes from canonical path statuses.
//!
//! The service derives at most one [`OverlayDecision`] per managed path. It
//! never reads a clock or touches IO: freshness is decided against the tick
//! supplied by the caller, and identity is decided by comparing generations.

use std::collections::{hash_map::Entry, HashMap};

use crate::model::{CanonicalState, ManagedPath, OverlayDecision, PathStatus};

/// Derives overlay decisions from canonical observations.
#[derive(Debug, Default, Clone, Copy)]
pub struct OverlayDecisionService;

impl OverlayDecisionService {
    /// Builds the decision for one status at tick `now`, if one is warranted.
    #[must_use]
    pub fn decide(&self, status: &PathStatus, now: u64) -> Option<OverlayDecision> {
        OverlayDecision::new(status, now)
    }

    /// Plans the decisions to apply at tick `now`.
    ///
    /// Only current, managed observations are considered; repeated paths
    /// collapse to their highest generation; a path is emitted only when its
    /// generation differs from the last decision recorded for it.
    #[must_use]
    pub fn plan(
        &self,
        statuses: &[PathStatus],
        previous: &[OverlayDecision],
        now: u64,
    ) -> Vec<OverlayDecision> {
        // Collapse repeated previous decisions by their highest generation.
        // Equal generations keep the first appearance for determinism.
        let mut previous_by_path: HashMap<&ManagedPath, &OverlayDecision> = HashMap::new();
        for decision in previous {
            match previous_by_path.entry(decision.path()) {
                Entry::Occupied(mut occupied) => {
                    let best = occupied.get_mut();
                    if decision.source_generation() > (*best).source_generation() {
                        *best = decision;
                    }
                }
                Entry::Vacant(vacant) => {
                    vacant.insert(decision);
                }
            }
        }

        // Keep the best observation per path while remembering the order in
        // which paths first appeared, so output order is deterministic.
        let mut best_by_path: HashMap<&ManagedPath, &PathStatus> = HashMap::new();
        let mut ordered_paths: Vec<&ManagedPath> = Vec::new();
        for status in statuses {
            // Discard unpresentable observations before deduplicating: a
            // stale/future higher-generation duplicate must not shadow a
            // current observation for the same path.
            let Some(state) = status.current_state_as_of(now) else {
                continue;
            };
            if state == CanonicalState::Unmanaged {
                continue;
            }
            match best_by_path.entry(status.path()) {
                Entry::Occupied(mut occupied) => {
                    let best = occupied.get_mut();
                    if (status.generation(), status.observed_at())
                        > ((*best).generation(), (*best).observed_at())
                    {
                        *best = status;
                    }
                }
                Entry::Vacant(vacant) => {
                    ordered_paths.push(status.path());
                    vacant.insert(status);
                }
            }
        }

        let mut planned = Vec::new();
        for path in ordered_paths {
            // Both maps are populated from `statuses`/`previous` keyed by the
            // same path references, so a missing best observation simply skips.
            let Some(status) = best_by_path.get(path).copied() else {
                continue;
            };
            let Some(decision) = self.decide(status, now) else {
                continue;
            };
            let previous_decision = previous_by_path.get(path).copied();
            if decision.has_change_from(previous_decision) {
                planned.push(decision);
            }
        }
        planned
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::model::{BadgeKind, CanonicalState, ManagedPath, PathStatus};

    use super::OverlayDecisionService;

    #[test]
    fn overlay_decision_plan_filters_unchanged() {
        let service = OverlayDecisionService;
        let now = 10;
        let unchanged = ManagedPath::from(Path::new("/mount/unchanged.txt"));
        let changed = ManagedPath::from(Path::new("/mount/changed.txt"));
        let old_status = PathStatus::with_observation(
            unchanged.clone(),
            "mnt",
            CanonicalState::LocalAvailable,
            None,
            1,
            false,
            5,
        );
        let new_status = PathStatus::with_observation(
            changed.clone(),
            "mnt",
            CanonicalState::Partial,
            None,
            now,
            false,
            6,
        );

        let first = service.plan(std::slice::from_ref(&old_status), &[], now);
        assert_eq!(first.len(), 1, "a new path must yield an initial decision");
        assert_eq!(first[0].path(), &unchanged);

        let planned = service.plan(&[old_status, new_status], &first, now);
        assert_eq!(
            planned.len(),
            1,
            "only paths whose generation changed may be emitted"
        );
        assert_eq!(planned[0].path(), &changed);
        assert_eq!(planned[0].source_generation(), 6);
    }

    #[test]
    fn overlay_decision_plan_dedups_by_path_keeping_highest_generation() {
        let service = OverlayDecisionService;
        let now = 20;
        let path = ManagedPath::from(Path::new("/mount/dedup.txt"));
        let lower = PathStatus::with_observation(
            path.clone(),
            "mnt",
            CanonicalState::Partial,
            None,
            2,
            false,
            3,
        );
        let higher = PathStatus::with_observation(
            path.clone(),
            "mnt",
            CanonicalState::PendingUpload,
            Some(25),
            5,
            false,
            9,
        );

        let planned = service.plan(&[lower, higher], &[], now);
        assert_eq!(
            planned.len(),
            1,
            "repeated paths must be collapsed into one decision"
        );
        assert_eq!(planned[0].path(), &path);
        assert_eq!(planned[0].source_generation(), 9);
    }

    #[test]
    fn overlay_decision_plan_skips_unmanaged() {
        let service = OverlayDecisionService;
        let now = 10;
        let unmanaged = ManagedPath::from(Path::new("/mount/unmanaged.txt"));
        let stale = ManagedPath::from(Path::new("/mount/stale.txt"));
        let future = ManagedPath::from(Path::new("/mount/future.txt"));
        let current = ManagedPath::from(Path::new("/mount/current.txt"));

        let unmanaged_status = PathStatus::with_observation(
            unmanaged,
            "mnt",
            CanonicalState::Unmanaged,
            None,
            4,
            false,
            1,
        );
        let stale_status = PathStatus::with_observation(
            stale,
            "mnt",
            CanonicalState::LocalAvailable,
            None,
            4,
            true,
            2,
        );
        let future_status = PathStatus::with_observation(
            future,
            "mnt",
            CanonicalState::RemoteOnly,
            None,
            11,
            false,
            3,
        );
        let current_path = current.clone();
        let current_status = PathStatus::with_observation(
            current,
            "mnt",
            CanonicalState::LocalAvailable,
            None,
            4,
            false,
            4,
        );

        let planned = service.plan(
            &[
                unmanaged_status,
                stale_status,
                future_status,
                current_status,
            ],
            &[],
            now,
        );
        assert_eq!(
            planned.len(),
            1,
            "unmanaged, stale and future observations must be omitted"
        );
        assert_eq!(planned[0].path(), &current_path);
    }

    #[test]
    fn overlay_decision_plan_does_not_shadow_current_with_stale_duplicate() {
        let service = OverlayDecisionService;
        let now = 10;
        let path = ManagedPath::from(Path::new("/mount/shadowed.txt"));
        let current = PathStatus::with_observation(
            path.clone(),
            "mnt",
            CanonicalState::LocalAvailable,
            None,
            4,
            false,
            5,
        );
        let stale = PathStatus::with_observation(
            path,
            "mnt",
            CanonicalState::Uploading,
            Some(40),
            4,
            true,
            6,
        );

        let planned = service.plan(&[current, stale], &[], now);
        assert_eq!(
            planned.len(),
            1,
            "a stale duplicate must not shadow a presentable observation"
        );
        assert_eq!(planned[0].source_generation(), 5);
        assert_eq!(planned[0].badge(), BadgeKind::LocalAvailable);
    }
}
