//! Remote-management commands for the Tauri bridge.
//!
//! These commands expose RC reads and pure lifecycle projection on the same
//! `AppState`, plus creation, update and removal of a configured remote. No
//! shell-out, credential material or persisted operational state crosses the
//! IPC boundary.

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use rclone_domain::{
    project_lifecycle, project_remote_lifecycles, set_option, ManagedPath, MountBlock, MountGuards,
    MountOptionError, MountOptionsDraft, RemoteConfig, RemoteLifecycle,
};
use tauri::State;

use crate::dto::{MountOptionsSchemaDto, MountSelectionDto, ProviderSchemaDto, RemoteLifecycleDto};
use crate::state::AppState;

/// The pinned `RcClient` port exposes remote names but not their provider.
/// The RC daemon itself is the only provider known to this client, so this
/// non-empty label keeps the projected configuration valid without inventing
/// an endpoint, spawning rclone or reading credential material.
const RC_PROVIDER: &str = "rclone";

/// Lifecycle of one remote, derived from its RC configuration and the current
/// status observations for its mount.
///
/// # Errors
///
/// Returns an error when the RC endpoint fails exposure validation, when
/// remotes cannot be listed, or when this `AppState` has no RC bridge. Every
/// message is fixed text: no endpoint, credential or parameter value crosses
/// the IPC boundary.
#[tauri::command]
pub async fn remote_lifecycle(
    state: State<'_, AppState>,
    name: String,
    paths: Vec<String>,
) -> Result<String, String> {
    remote_lifecycle_impl(&state, name, paths).await
}

/// Testable command body without the Tauri runtime state wrapper.
///
/// # Errors
///
/// See [`remote_lifecycle`]. Failures carry only fixed, secret-free strings.
pub async fn remote_lifecycle_impl(
    state: &AppState,
    name: String,
    paths: Vec<String>,
) -> Result<String, String> {
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;

    let remotes = state
        .list_remotes()
        .await
        .map_err(|_| "unable to list rclone remotes".to_owned())?;
    // An unknown name means there is no configuration to project, which the
    // domain classifies as Invalid ahead of every observation.
    let config = if remotes.contains(&name) {
        Some(RemoteConfig::new(name, RC_PROVIDER, BTreeMap::new()))
    } else {
        None
    };

    let now = now_ms();
    let managed = paths.into_iter().map(ManagedPath::new).collect::<Vec<_>>();
    let mut statuses = state.query(&managed, now).await;

    // The status service already returns only current, managed observations.
    // The first carrying a mount id anchors the mount; the remaining entries
    // form the VFS sample. Caller ordering makes the choice deterministic.
    let mount = statuses
        .iter()
        .position(|status| status.is_current_as_of(now) && !status.mount_id().is_empty())
        .map(|index| statuses.remove(index));

    let outcome = project_lifecycle(config.as_ref(), mount.as_ref(), &statuses, now);
    Ok(lifecycle_name(outcome).to_owned())
}

fn lifecycle_name(outcome: RemoteLifecycle) -> &'static str {
    match outcome {
        RemoteLifecycle::Invalid => "Invalid",
        RemoteLifecycle::Connected => "Connected",
        RemoteLifecycle::Disconnected => "Disconnected",
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Trims and validates a remote name used by IPC commands.
///
/// Rejects empty names and path-like names that would escape a derived mount
/// root or carry path separators.
pub(crate) fn validate_remote_name(name: &str) -> Result<&str, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("remote name is required".to_owned());
    }
    if name == "." || name == ".." || name.contains('/') || name.contains('\\') {
        return Err("remote name is invalid".to_owned());
    }
    Ok(name)
}
/// Lists configured rclone remote names through the read-only RC bridge.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the RC endpoint is invalid, the
/// bridge is unavailable, or remotes cannot be listed.
#[tauri::command]
pub async fn list_remotes(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    list_remotes_impl(&state).await
}

/// Testable command body for [`list_remotes`].
///
/// # Errors
///
/// See [`list_remotes`]. Failures carry only fixed, secret-free strings.
pub async fn list_remotes_impl(state: &AppState) -> Result<Vec<String>, String> {
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    state
        .list_remotes()
        .await
        .map_err(|_| "unable to list rclone remotes".to_owned())
}

/// Lists every configured remote with its projected mount lifecycle.
///
/// The projection is pure: configured remotes are paired with the mounts the
/// endpoint currently reports. Nothing is executed, persisted or read from a
/// credential store.
///
/// # Errors
///
/// Returns a fixed, secret-free message when the RC endpoint is invalid, the
/// bridge is unavailable, or remotes or mounts cannot be listed.
#[tauri::command]
pub async fn remote_lifecycles(
    state: State<'_, AppState>,
) -> Result<Vec<RemoteLifecycleDto>, String> {
    remote_lifecycles_impl(&state).await
}

/// Testable command body for [`remote_lifecycles`].
///
/// # Errors
///
/// See [`remote_lifecycles`]. Failures carry only fixed, secret-free strings.
pub async fn remote_lifecycles_impl(state: &AppState) -> Result<Vec<RemoteLifecycleDto>, String> {
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;

    let remotes = state
        .list_remotes()
        .await
        .map_err(|_| "unable to list rclone remotes".to_owned())?;
    let mounts = state
        .list_mounts()
        .await
        .map_err(|_| "unable to list rclone mounts".to_owned())?;

    Ok(project_remote_lifecycles(&remotes, &mounts)
        .iter()
        .map(RemoteLifecycleDto::from)
        .collect())
}

/// Creates one rclone remote through the RC bridge.
///
/// The name and provider are trimmed before use; an empty value in either is
/// rejected before any RC call. Parameter keys and values are forwarded
/// verbatim and never echoed in an error.
///
/// # Errors
///
/// Returns `"remote name is required"` for an empty name,
/// `"remote provider is required"` for an empty provider,
/// `"RC endpoint configuration is invalid"` when the endpoint cannot be used,
/// and `"unable to create rclone remote"` for any bridge failure.
#[tauri::command]
pub async fn create_remote(
    state: State<'_, AppState>,
    name: String,
    provider: String,
    parameters: BTreeMap<String, String>,
) -> Result<(), String> {
    create_remote_impl(&state, name, provider, parameters).await
}

/// Testable command body for [`create_remote`].
///
/// # Errors
///
/// See [`create_remote`]. Failures carry only fixed, secret-free strings.
// `parameters` mirrors the owned IPC map even though the body only borrows it.
#[allow(clippy::needless_pass_by_value)]
pub async fn create_remote_impl(
    state: &AppState,
    name: String,
    provider: String,
    parameters: BTreeMap<String, String>,
) -> Result<(), String> {
    let name = validate_remote_name(&name)?;
    let provider = provider.trim();
    if provider.is_empty() {
        return Err("remote provider is required".to_owned());
    }

    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    let config = RemoteConfig::new(name, provider, parameters);
    state
        .create_remote(&config)
        .await
        .map_err(|_| "unable to create rclone remote".to_owned())
}

/// Updates one rclone remote's parameters through the RC bridge.
///
/// The name and every parameter key are trimmed before use; keys that trim to
/// empty are dropped. An empty or path-like name (`.`, `..`, or a name
/// containing `/` or `\`) or a request without any non-empty key is rejected
/// before any RC call. Values are opaque and forwarded unchanged, and no
/// parameter name or value is ever echoed in an error.
///
/// # Errors
///
/// Returns `"remote name is required"` for an empty name,
/// `"remote name is invalid"` for a path-like name,
/// `"at least one parameter is required"` when no non-empty key remains,
/// `"RC endpoint configuration is invalid"` when the endpoint cannot be used,
/// and `"unable to update rclone remote"` for any bridge failure.
#[tauri::command]
pub async fn update_remote(
    state: State<'_, AppState>,
    name: String,
    parameters: BTreeMap<String, String>,
) -> Result<(), String> {
    update_remote_impl(&state, name, parameters).await
}

/// Testable command body for [`update_remote`].
///
/// # Errors
///
/// See [`update_remote`]. Failures carry only fixed, secret-free strings.
// `parameters` mirrors the owned IPC map even though the body only borrows it.
#[allow(clippy::needless_pass_by_value)]
pub async fn update_remote_impl(
    state: &AppState,
    name: String,
    parameters: BTreeMap<String, String>,
) -> Result<(), String> {
    let name = validate_remote_name(&name)?;
    let parameters: BTreeMap<String, String> = parameters
        .into_iter()
        .filter_map(|(key, value)| {
            let key = key.trim();
            (!key.is_empty()).then(|| (key.to_owned(), value))
        })
        .collect();
    if parameters.is_empty() {
        return Err("at least one parameter is required".to_owned());
    }

    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    state
        .update_remote(name, &parameters)
        .await
        .map_err(|_| "unable to update rclone remote".to_owned())
}

/// Removes one configured rclone remote through the RC bridge.
///
/// The name is trimmed and validated before use; an empty or path-like name
/// (`.`, `..`, or a name containing `/` or `\`) is rejected before any RC
/// call. Failures carry only fixed, secret-free strings.
///
/// # Errors
///
/// Returns `"remote name is required"` for an empty name,
/// `"remote name is invalid"` for a path-like name,
/// `"RC endpoint configuration is invalid"` when the endpoint cannot be used,
/// and `"unable to remove rclone remote"` for any bridge failure.
#[tauri::command]
pub async fn remove_remote(state: State<'_, AppState>, name: String) -> Result<(), String> {
    remove_remote_impl(&state, name).await
}

/// Testable command body for [`remove_remote`].
///
/// # Errors
///
/// See [`remove_remote`]. Failures carry only fixed, secret-free strings.
// `name` mirrors the owned IPC parameter even though the body only borrows it.
#[allow(clippy::needless_pass_by_value)]
pub async fn remove_remote_impl(state: &AppState, name: String) -> Result<(), String> {
    let name = validate_remote_name(&name)?;

    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    state
        .remove_remote(name)
        .await
        .map_err(|_| "unable to remove rclone remote".to_owned())
}

/// Mounts one remote at its derived mount point through the RC bridge.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an empty or invalid name, an
/// invalid RC endpoint, a missing mount root, an unprepared mount point or a
/// bridge failure.
#[tauri::command]
pub async fn mount_remote(state: State<'_, AppState>, name: String) -> Result<(), String> {
    mount_remote_impl(&state, name).await
}

/// Testable command body for [`mount_remote`].
///
/// # Errors
///
/// See [`mount_remote`]. Failures carry only fixed, secret-free strings.
// `name` mirrors the owned IPC parameter even though the body only borrows it.
#[allow(clippy::needless_pass_by_value)]
pub async fn mount_remote_impl(state: &AppState, name: String) -> Result<(), String> {
    let name = validate_remote_name(&name)?;

    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    let mount_point = state
        .mount_point(name)
        .ok_or_else(|| "mount root is not configured".to_owned())?;
    std::fs::create_dir_all(&mount_point)
        .map_err(|_| "unable to prepare mount point".to_owned())?;
    let mount_point = mount_point.to_string_lossy().into_owned();
    state
        .mount_remote(name, &mount_point)
        .await
        .map_err(|_| "unable to mount rclone remote".to_owned())
}

/// Reads the mount option schema the daemon announces (spec 014).
///
/// # Errors
///
/// Returns a fixed, secret-free message when the endpoint cannot answer.
#[tauri::command]
pub async fn query_mount_options(
    state: State<'_, AppState>,
) -> Result<MountOptionsSchemaDto, String> {
    query_mount_options_impl(&state).await
}

/// Testable command body for [`query_mount_options`].
///
/// # Errors
///
/// See [`query_mount_options`].
pub async fn query_mount_options_impl(state: &AppState) -> Result<MountOptionsSchemaDto, String> {
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    let schema = state
        .mount_options_schema()
        .await
        .map_err(|_| "unable to read mount options".to_owned())?;
    Ok(MountOptionsSchemaDto::from(&schema))
}

/// Mounts one remote applying the chosen options (spec 014).
///
/// Every selection is re-validated against the freshly read schema, in its
/// own block, before any mount call: an invalid, forbidden or sensitive
/// option never reaches the daemon.
///
/// # Errors
///
/// Returns a fixed, secret-free message on an invalid selection or a failed
/// mount.
#[tauri::command]
pub async fn mount_remote_with_options(
    state: State<'_, AppState>,
    name: String,
    selections: Vec<MountSelectionDto>,
) -> Result<(), String> {
    mount_remote_with_options_impl(&state, name, selections).await
}

/// Testable command body for [`mount_remote_with_options`].
///
/// # Errors
///
/// See [`mount_remote_with_options`].
#[allow(clippy::needless_pass_by_value)]
pub async fn mount_remote_with_options_impl(
    state: &AppState,
    name: String,
    selections: Vec<MountSelectionDto>,
) -> Result<(), String> {
    let name = validate_remote_name(&name)?;
    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    let mount_point = state
        .mount_point(name)
        .ok_or_else(|| "mount root is not configured".to_owned())?;
    let schema = state
        .mount_options_schema()
        .await
        .map_err(|_| "unable to read mount options".to_owned())?;
    let guards = MountGuards::new(system_allows_other_users());
    let mut draft = MountOptionsDraft::new();
    for selection in &selections {
        let (block, options) = match selection.block.as_str() {
            "vfs" => (MountBlock::Vfs, schema.vfs()),
            "mount" => (MountBlock::Mount, schema.mount()),
            _ => return Err("invalid mount option".to_owned()),
        };
        let option = options
            .iter()
            .find(|option| option.field_name() == selection.field)
            .ok_or_else(|| "invalid mount option".to_owned())?;
        set_option(&mut draft, block, option, &selection.value, guards).map_err(
            |error| match error {
                MountOptionError::AllowOtherNotPermitted => {
                    let flag = if selection.field == "AllowRoot" {
                        "allow-root"
                    } else {
                        "allow-other"
                    };
                    format!("{flag} requires user_allow_other in /etc/fuse.conf")
                }
                _ => "invalid mount option".to_owned(),
            },
        )?;
    }
    std::fs::create_dir_all(&mount_point)
        .map_err(|_| "unable to prepare mount point".to_owned())?;
    let mount_point = mount_point.to_string_lossy().into_owned();
    state
        .mount_remote_with_options(name, &mount_point, &draft)
        .await
        .map_err(|_| "unable to mount rclone remote".to_owned())
}

/// IPC command: the options one provider announces (spec 018).
///
/// # Errors
///
/// Returns a fixed, secret-free message when the daemon cannot be read.
#[tauri::command]
pub async fn query_provider_options(
    state: State<'_, AppState>,
    provider: String,
) -> Result<ProviderSchemaDto, String> {
    let provider = provider.trim();
    if provider.is_empty() {
        return Err("provider is required".to_owned());
    }
    let schema = state
        .config_providers(provider)
        .await
        .map_err(|_| "provider options unavailable".to_owned())?;
    Ok(ProviderSchemaDto::from(&schema))
}

/// Whether the system's fuse.conf enables `user_allow_other`.
fn system_allows_other_users() -> bool {
    std::fs::read_to_string("/etc/fuse.conf")
        .is_ok_and(|text| text.lines().any(|line| line.trim() == "user_allow_other"))
}

/// Unmounts the mount point derived for one remote.
///
/// # Errors
///
/// Returns a fixed, secret-free message for an empty or invalid name, an
/// invalid RC endpoint, a missing mount root or a bridge failure.
#[tauri::command]
pub async fn unmount_remote(state: State<'_, AppState>, name: String) -> Result<String, String> {
    unmount_remote_impl(&state, name).await
}

/// Testable command body for [`unmount_remote`].
///
/// # Errors
///
/// See [`unmount_remote`]. Failures carry only fixed, secret-free strings.
///
/// On success returns the mount point that was unmounted, so the presentation
/// can invalidate the statuses living under it (FR-018) instead of keeping
/// pre-disconnection values on screen.
// `name` mirrors the owned IPC parameter even though the body only borrows it.
#[allow(clippy::needless_pass_by_value)]
pub async fn unmount_remote_impl(state: &AppState, name: String) -> Result<String, String> {
    let name = validate_remote_name(&name)?;

    state
        .validate_rc()
        .map_err(|_| "RC endpoint configuration is invalid".to_owned())?;
    let mount_point = state
        .mount_point(name)
        .ok_or_else(|| "mount root is not configured".to_owned())?;
    let mount_point = mount_point.to_string_lossy().into_owned();
    state
        .unmount_remote(&mount_point)
        .await
        .map_err(|_| "unable to unmount rclone remote".to_owned())?;
    Ok(mount_point)
}
