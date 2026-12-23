//! Read-only per-mount VFS health command (spec 013).

use std::collections::BTreeMap;
use std::time::Instant;

use rclone_domain::{classify_liveness, MountObservation};
use tauri::State;

use crate::{dto::VfsHealthDto, state::AppState};

/// Fixed, secret-free failure message for the whole-command error.
const UNAVAILABLE: &str = "vfs health unavailable";

/// Read-only IPC command: per-mount VFS cache and disk health.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the endpoint cannot list mounts
/// or VFS instances. Per-mount failures degrade to `unavailable` cards.
#[tauri::command]
pub async fn query_vfs_health(state: State<'_, AppState>) -> Result<Vec<VfsHealthDto>, String> {
    query_vfs_health_impl(&state).await
}

/// Testable command body without Tauri runtime state.
///
/// # Errors
///
/// See [`query_vfs_health`].
pub async fn query_vfs_health_impl(state: &AppState) -> Result<Vec<VfsHealthDto>, String> {
    let mounts = state
        .list_mounts()
        .await
        .map_err(|_| UNAVAILABLE.to_owned())?;
    let vfs = state.vfs_list().await.map_err(|_| UNAVAILABLE.to_owned())?;
    let plan = rclone_domain::plan_mounts(&mounts, &vfs);
    let mut counters = BTreeMap::new();
    let mut disk = BTreeMap::new();
    let mut liveness = BTreeMap::new();
    for entry in &plan {
        if entry.ambiguous() {
            continue;
        }
        // The probe is the stats call itself: a hung mount never answers, and
        // the transport bounds the wait (spec 024, P1 detection). Suspend
        // detection (`resumed_at_ms`) and daemon-death attribution
        // (`disconnected`) are P2 edge cases; this slice wires the three
        // states it can prove.
        let started = Instant::now();
        let outcome = state.vfs_stats(entry.fs()).await;
        let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let now = crate::commands::status::now_ms();
        liveness.insert(
            entry.fs().to_owned(),
            classify_liveness(MountObservation {
                last_success_ms: outcome.as_ref().ok().map(|_| now),
                resumed_at_ms: None,
                now_ms: now,
                probe_elapsed_ms: elapsed_ms,
                probe_timeout_ms: rclone_infra::RC_IO_TIMEOUT_MS,
                probe_failed: outcome.is_err(),
                disconnected: false,
            }),
        );
        if let Ok(value) = outcome {
            // SC-002 is structural: the domain only yields a query path for
            // a non-off cache with a non-empty disk path.
            if let Some(path) = value.disk_query_path() {
                if let Ok(usage) = state.disk_usage(path).await {
                    disk.insert(path.to_owned(), usage);
                }
            }
            counters.insert(entry.fs().to_owned(), value);
        }
    }
    Ok(rclone_domain::assemble(&plan, &counters, &disk)
        .iter()
        .map(|health| VfsHealthDto::new(health, liveness.get(health.fs()).copied()))
        .collect())
}
