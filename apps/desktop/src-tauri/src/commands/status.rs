use std::path::Path;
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

/// Maximum number of entries (top-level plus one level deep) auto-discovery
/// may surface.
pub const DISCOVER_CAP: usize = 200;

/// Discovers the visible entries under the configured mount root: top-level
/// entries plus one level into each top-level directory.
///
/// The panel calls this only when the user supplied no `paths` parameter, so
/// a fresh launch monitors the mount contents instead of an empty panel.
/// Discovery reads entry *names* only; classification and state still flow
/// through the domain service, so links escaping the mount stay `Unmanaged`.
///
/// # Errors
///
/// Always returns `Ok`: a missing/unreadable root or a missing mount-root
/// configuration yields an empty list and the manual path editor remains the
/// fallback. The `Result` shape keeps the IPC contract stable.
#[tauri::command]
pub async fn discover_paths(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    discover_paths_impl(&state).await
}

/// Testable command body without Tauri runtime state.
///
/// # Errors
///
/// Currently always returns `Ok`; see [`discover_paths`].
pub async fn discover_paths_impl(state: &AppState) -> Result<Vec<String>, String> {
    std::future::ready(()).await;
    Ok(match state.mount_root() {
        Some(root) => discover_entries(root, DISCOVER_CAP),
        None => Vec::new(),
    })
}

/// Lists the discoverable entry paths under `root`: the top-level entries
/// plus, one level down, the entries inside each top-level *directory*
/// (symlinked directories are not followed). Sorted by full path and
/// truncated to `cap`. A missing or unreadable root yields an empty list.
#[must_use]
pub fn discover_entries(root: &Path, cap: usize) -> Vec<String> {
    let Ok(read_dir) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    // Non-UTF8 names are skipped instead of lossily mangled into paths that
    // do not exist, and names the comma-separated `paths` contract cannot
    // represent (contains `,` or edge whitespace) are excluded — the same
    // restriction the manual path editor enforces.
    let mut top: Vec<(String, bool)> = read_dir
        .flatten()
        .filter_map(|entry| {
            let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
            entry
                .file_name()
                .into_string()
                .ok()
                .map(|name| (name, is_dir))
        })
        .filter(|(name, _)| !name.contains(',') && name.trim() == name.as_str())
        .collect();
    top.sort_by(|left, right| left.0.cmp(&right.0));

    let mut paths: Vec<String> = top
        .iter()
        .map(|(name, _)| root.join(name).to_string_lossy().into_owned())
        .collect();
    // Bounded collection: descending stops once candidates reach 8×cap, so a
    // mount with enormous subdirectories cannot grow memory/latency without
    // limit before the sort+truncate. Within the bound the result is exactly
    // the global sort→truncate semantics; beyond it the smallest paths from
    // later subdirectories may be missed (documented, deterministic).
    let collect_cap = cap.saturating_mul(8).max(cap);
    for (name, is_dir) in &top {
        if !is_dir || paths.len() >= collect_cap {
            continue;
        }
        let Ok(children) = std::fs::read_dir(root.join(name)) else {
            continue;
        };
        paths.extend(
            children
                .flatten()
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|child| !child.contains(',') && child.trim() == child.as_str())
                .map(|child| root.join(name).join(child).to_string_lossy().into_owned()),
        );
    }
    paths.sort();
    paths.truncate(cap);
    paths
}

pub(crate) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX)
        })
}

#[cfg(test)]
mod discover_tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::discover_entries;

    fn fixture_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "rclone-discover-test-{label}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("fixture dir");
        dir
    }

    #[test]
    fn discover_entries_are_sorted_and_capped() {
        let root = fixture_dir("sorted");
        for name in [
            "zeta.txt",
            "alpha.txt",
            "mid.txt",
            "a,b.txt",
            " leading.txt",
        ] {
            fs::write(root.join(name), b"").expect("fixture entry");
        }
        fs::create_dir(root.join("subdir")).expect("fixture subdir");
        fs::write(root.join("subdir").join("inner.txt"), b"").expect("nested entry");
        fs::write(root.join("subdir").join("a,b.txt"), b"").expect("nested comma entry");
        fs::create_dir(root.join("subdir").join("deep")).expect("fixture deep subdir");
        fs::write(root.join("subdir").join("deep").join("nested.txt"), b"").expect("depth-2 entry");

        let capped = discover_entries(&root, 2);
        assert_eq!(capped.len(), 2, "cap must truncate the sorted entries");
        assert!(capped[0].ends_with("alpha.txt"), "sorted first: {capped:?}");
        assert!(capped[1].ends_with("mid.txt"), "sorted second: {capped:?}");

        let found = discover_entries(&root, 200);
        let _ = fs::remove_dir_all(&root);

        assert_eq!(
            found.len(),
            6,
            "top-level plus one level deep, comma/edge-space excluded: {found:?}"
        );
        assert!(
            found.iter().any(|path| path.ends_with("subdir/inner.txt")),
            "one-level-deep entries must be discovered: {found:?}"
        );
        assert!(
            !found.iter().any(|path| path.contains("nested.txt")),
            "depth-2 entries must not be discovered: {found:?}"
        );
        assert!(
            found.iter().all(|path| !path.contains(',')),
            "no discovered path may carry a comma: {found:?}"
        );
        let prefix = format!("{}/", root.to_string_lossy());
        let tails: Vec<&str> = found
            .iter()
            .map(|path| path.strip_prefix(&prefix).unwrap_or(path.as_str()))
            .collect();
        assert_eq!(
            tails,
            [
                "alpha.txt",
                "mid.txt",
                "subdir",
                "subdir/deep",
                "subdir/inner.txt",
                "zeta.txt"
            ],
            "full result must be globally sorted by path: {found:?}"
        );
    }

    #[test]
    fn discover_entries_cap_crosses_levels() {
        let root = fixture_dir("capcross");
        fs::write(root.join("a.txt"), b"").expect("entry a");
        fs::create_dir(root.join("bdir")).expect("subdir b");
        fs::write(root.join("bdir").join("c.txt"), b"").expect("child c");
        fs::write(root.join("bdir").join("d.txt"), b"").expect("child d");
        fs::write(root.join("z.txt"), b"").expect("entry z");

        let found = discover_entries(&root, 3);
        let _ = fs::remove_dir_all(&root);

        assert_eq!(found.len(), 3, "cap must apply across levels: {found:?}");
        assert!(found[0].ends_with("a.txt"), "first: {found:?}");
        assert!(
            found[1].ends_with("bdir"),
            "subdir itself second: {found:?}"
        );
        assert!(
            found[2].ends_with("bdir/c.txt"),
            "one-level child must displace later top-level z.txt: {found:?}"
        );
    }

    #[test]
    fn discover_entries_excludes_edge_space_child() {
        let root = fixture_dir("edgespace");
        fs::create_dir(root.join("sub")).expect("subdir");
        fs::write(root.join("sub").join("ok.txt"), b"").expect("ok child");
        fs::write(root.join("sub").join(" bad.txt"), b"").expect("edge-space child");

        let found = discover_entries(&root, 200);
        let _ = fs::remove_dir_all(&root);

        assert_eq!(
            found.len(),
            2,
            "edge-space child must be excluded: {found:?}"
        );
        assert!(found.iter().all(|path| !path.contains(" bad")), "{found:?}");
    }

    #[cfg(unix)]
    #[test]
    fn discover_entries_does_not_descend_symlinked_dir() {
        let root = fixture_dir("symlink");
        fs::create_dir(root.join("real")).expect("real subdir");
        fs::write(root.join("real").join("inside.txt"), b"").expect("real child");
        std::os::unix::fs::symlink(root.join("real"), root.join("linkdir"))
            .expect("symlink to subdir");

        let found = discover_entries(&root, 200);
        let _ = fs::remove_dir_all(&root);

        assert!(
            found.iter().any(|path| path.ends_with("real/inside.txt")),
            "real subdir child must be discovered: {found:?}"
        );
        assert!(
            !found.iter().any(|path| path.contains("linkdir/")),
            "symlinked dir must be listed by name only, never descended: {found:?}"
        );
        assert!(
            found.iter().any(|path| path.ends_with("linkdir")),
            "the symlink itself is listed: {found:?}"
        );
    }

    #[test]
    fn discover_entries_missing_root_is_empty() {
        let missing = fixture_dir("missing-parent").join("does-not-exist");
        assert_eq!(discover_entries(&missing, 200).len(), 0);
    }
}
