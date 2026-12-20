#![allow(clippy::module_name_repetitions)]
//! Pure planning and assembly for the per-mount VFS health panel (spec 013).
//!
//! The service never performs IO: the caller queries the endpoint following a
//! [`VfsPlanEntry`] and hands the fetched maps back to [`assemble`], which
//! applies the honesty rules of [`VfsHealth::classify`].

use std::collections::BTreeMap;

use crate::model::{DiskUsage, MountEntry, VfsCacheStats, VfsHealth};

/// One fs that the panel will show, after joining the mount and VFS lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VfsPlanEntry {
    fs: String,
    mount_point: String,
    vfs_count: usize,
}

impl VfsPlanEntry {
    /// The filesystem to query.
    #[must_use]
    pub fn fs(&self) -> &str {
        &self.fs
    }

    /// The mount point, preferring the mount list's value.
    #[must_use]
    pub fn mount_point(&self) -> &str {
        &self.mount_point
    }

    /// How many VFS instances share this fs.
    #[must_use]
    pub const fn vfs_count(&self) -> usize {
        self.vfs_count
    }

    /// Whether the RC cannot attribute numbers to this fs.
    #[must_use]
    pub const fn ambiguous(&self) -> bool {
        self.vfs_count > 1
    }
}

/// Joins `mount/listmounts` and `vfs/list` entries by fs, preserving order.
///
/// Every mount appears once. The mount list's mount point wins; a fs known
/// only to the VFS list still appears, with its own mount point. The VFS count
/// is the number of VFS instances reported for that fs, which drives the
/// ambiguity rule downstream.
#[must_use]
pub fn plan_mounts(mounts: &[MountEntry], vfs: &[MountEntry]) -> Vec<VfsPlanEntry> {
    let mut entries: Vec<VfsPlanEntry> = Vec::new();
    for mount in mounts {
        if entries.iter().any(|entry| entry.fs == mount.fs()) {
            continue;
        }
        entries.push(VfsPlanEntry {
            fs: mount.fs().to_owned(),
            mount_point: mount.mount_point().to_owned(),
            vfs_count: vfs.iter().filter(|v| v.fs() == mount.fs()).count(),
        });
    }
    for vfs_entry in vfs {
        if entries.iter().any(|entry| entry.fs == vfs_entry.fs()) {
            continue;
        }
        entries.push(VfsPlanEntry {
            fs: vfs_entry.fs().to_owned(),
            mount_point: vfs_entry.mount_point().to_owned(),
            vfs_count: vfs.iter().filter(|v| v.fs() == vfs_entry.fs()).count(),
        });
    }
    entries
}

/// Assembles the panel snapshots from a plan and the fetched maps.
///
/// `stats` is keyed by fs and lacks an entry when the stats call failed or its
/// payload was invalid; `disk` is keyed by cache path and lacks an entry when
/// no measurement was taken. Absence is preserved as such: nothing is guessed.
#[must_use]
pub fn assemble(
    plan: &[VfsPlanEntry],
    stats: &BTreeMap<String, VfsCacheStats>,
    disk: &BTreeMap<String, DiskUsage>,
) -> Vec<VfsHealth> {
    plan.iter()
        .map(|entry| {
            let cache_stats = stats.get(entry.fs()).cloned();
            let disk_usage = cache_stats
                .as_ref()
                .and_then(VfsCacheStats::disk_cache_path)
                .and_then(|path| disk.get(path).copied());
            VfsHealth::classify(
                entry.fs(),
                entry.mount_point(),
                entry.vfs_count(),
                cache_stats,
                disk_usage,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{DiskState, VfsCacheMode, VfsCacheState};

    fn sample_stats(path: Option<&str>) -> VfsCacheStats {
        VfsCacheStats::new(VfsCacheMode::Writes, path.map(str::to_owned))
            .usage(Some(10), Some(100))
            .with_files(Some(2), Some(1))
            .uploads(Some(3), Some(1))
            .metadata(Some(4), Some(5))
            .with_out_of_space(Some(false))
    }

    #[test]
    fn plan_joins_mounts_and_vfs_by_fs() {
        let mounts = vec![
            MountEntry::new("gdrive:", "/mnt/g"),
            MountEntry::new("onedrive:", "/mnt/o"),
        ];
        let vfs = vec![
            MountEntry::new("gdrive:", "/mnt/g"),
            MountEntry::new("dropbox:", "/mnt/d"),
        ];

        let plan = plan_mounts(&mounts, &vfs);

        assert_eq!(plan.len(), 3);
        assert_eq!(plan[0].fs(), "gdrive:");
        assert_eq!(plan[0].mount_point(), "/mnt/g");
        assert_eq!(plan[0].vfs_count(), 1);
        assert_eq!(plan[1].fs(), "onedrive:");
        assert_eq!(plan[1].vfs_count(), 0);
        assert_eq!(plan[2].fs(), "dropbox:");
        assert_eq!(plan[2].mount_point(), "/mnt/d");
    }

    #[test]
    fn plan_counts_duplicate_vfs_as_ambiguous() {
        let mounts = vec![MountEntry::new("gdrive:", "/mnt/g")];
        let vfs = vec![
            MountEntry::new("gdrive:", "/mnt/g"),
            MountEntry::new("gdrive:", "/mnt/g2"),
        ];

        let plan = plan_mounts(&mounts, &vfs);

        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].vfs_count(), 2);
        assert!(plan[0].ambiguous());
    }

    #[test]
    fn assemble_keeps_ambiguity_honest() {
        let plan = plan_mounts(
            &[MountEntry::new("gdrive:", "/mnt/g")],
            &[
                MountEntry::new("gdrive:", "/mnt/g"),
                MountEntry::new("gdrive:", "/mnt/g2"),
            ],
        );
        let mut stats = BTreeMap::new();
        stats.insert("gdrive:".to_owned(), sample_stats(Some("/cache")));
        let mut disk = BTreeMap::new();
        disk.insert("/cache".to_owned(), DiskUsage::new(1, 2, 3));

        let health = assemble(&plan, &stats, &disk);

        assert_eq!(health.len(), 1);
        assert_eq!(health[0].cache(), &VfsCacheState::Ambiguous);
        assert_eq!(health[0].disk(), DiskState::Unavailable);
    }

    #[test]
    fn assemble_attaches_disk_only_through_the_reported_path() {
        let plan = plan_mounts(&[MountEntry::new("gdrive:", "/mnt/g")], &[]);
        let mut stats = BTreeMap::new();
        stats.insert("gdrive:".to_owned(), sample_stats(Some("/cache")));
        let mut disk = BTreeMap::new();
        disk.insert("/cache".to_owned(), DiskUsage::new(1, 2, 3));

        let health = assemble(&plan, &stats, &disk);

        assert_eq!(
            health[0].disk(),
            DiskState::Measured(DiskUsage::new(1, 2, 3))
        );
    }

    #[test]
    fn assemble_reports_missing_disk_as_unavailable() {
        let plan = plan_mounts(&[MountEntry::new("gdrive:", "/mnt/g")], &[]);
        let mut stats = BTreeMap::new();
        stats.insert("gdrive:".to_owned(), sample_stats(Some("/cache")));

        let health = assemble(&plan, &stats, &BTreeMap::new());

        assert!(matches!(health[0].cache(), VfsCacheState::Active(_)));
        assert_eq!(health[0].disk(), DiskState::Unavailable);
    }

    #[test]
    fn assemble_reports_missing_stats_as_unavailable() {
        let plan = plan_mounts(&[MountEntry::new("gdrive:", "/mnt/g")], &[]);

        let health = assemble(&plan, &BTreeMap::new(), &BTreeMap::new());

        assert_eq!(health[0].cache(), &VfsCacheState::Unavailable);
        assert_eq!(health[0].disk(), DiskState::Unavailable);
    }
}

#[cfg(test)]
mod honesty_tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::model::{DiskState, VfsCacheMode, VfsCacheStats};

    #[test]
    fn a_disk_capable_mode_without_path_never_claims_no_disk_cache() {
        let plan = plan_mounts(&[MountEntry::new("gdrive:", "/mnt/g")], &[]);

        let mut writes = BTreeMap::new();
        writes.insert(
            "gdrive:".to_owned(),
            VfsCacheStats::new(VfsCacheMode::Writes, None),
        );
        let health = assemble(&plan, &writes, &BTreeMap::new());
        assert_eq!(health[0].disk(), DiskState::Unavailable);

        let mut minimal = BTreeMap::new();
        minimal.insert(
            "gdrive:".to_owned(),
            VfsCacheStats::new(VfsCacheMode::Minimal, None),
        );
        let health = assemble(&plan, &minimal, &BTreeMap::new());
        assert_eq!(health[0].disk(), DiskState::NotCached);
    }
}
