use std::time::{SystemTime, UNIX_EPOCH};

use rclone_domain::ManagedPath;
use tauri::State;

use crate::{dto::StatusDto, state::AppState};

/// Read-only IPC command consumed by the desktop panel.
///
/// # Errors
///
/// Currently always returns `Ok`; the `Result` shape keeps the IPC contract
/// stable for future payload validation. Query failures are degraded in the domain.
#[tauri::command]
pub async fn query_status(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<Vec<StatusDto>, String> {
    query_status_impl(&state, paths).await
}

/// Testable command body without Tauri runtime state.
///
/// # Errors
///
/// Currently always returns `Ok`; status-source failures become degraded
/// canonical states inside the domain service.
pub async fn query_status_impl(
    state: &AppState,
    paths: Vec<String>,
) -> Result<Vec<StatusDto>, String> {
    let managed = paths.into_iter().map(ManagedPath::new).collect::<Vec<_>>();
    let now = now_ms();
    let statuses = state.query(&managed, now).await;
    Ok(statuses
        .into_iter()
        .map(|status| StatusDto::observed(&status, now))
        .collect())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}
