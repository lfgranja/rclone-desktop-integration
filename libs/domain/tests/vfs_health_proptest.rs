//! Property invariants for the VFS health mapping (spec 013).
//!
//! The honesty rules are load-bearing: an ambiguous fs never carries numbers,
//! a disabled cache never reports disk usage, and a disk measurement only
//! exists for an active cache.

use proptest::prelude::*;
use rclone_domain::{DiskState, DiskUsage, VfsCacheMode, VfsCacheState, VfsCacheStats, VfsHealth};

fn cache_mode() -> impl Strategy<Value = VfsCacheMode> {
    prop_oneof![
        Just(VfsCacheMode::Off),
        Just(VfsCacheMode::Minimal),
        Just(VfsCacheMode::Writes),
        Just(VfsCacheMode::Full),
        Just(VfsCacheMode::Unknown),
    ]
}

fn cache_stats() -> impl Strategy<Value = VfsCacheStats> {
    (
        cache_mode(),
        prop::option::of("[a-z/]{1,24}"),
        prop::option::of(0u64..1_000_000),
        prop::option::of(0u64..1_000_000),
        prop::option::of(0u64..10_000),
        prop::option::of(0u64..10_000),
        prop::option::of(any::<bool>()),
    )
        .prop_map(|(mode, path, bytes, max, files, errors, out)| {
            VfsCacheStats::new(mode, path)
                .usage(bytes, max)
                .with_files(files, errors)
                .uploads(Some(0), Some(0))
                .metadata(Some(0), Some(0))
                .with_out_of_space(out)
        })
}

fn disk_usage() -> impl Strategy<Value = DiskUsage> {
    (0u64..u64::MAX, 0u64..u64::MAX, 0u64..u64::MAX)
        .prop_map(|(free, available, total)| DiskUsage::new(free, available, total))
}

proptest! {
    #[test]
    fn ambiguity_never_carries_numbers(
        vfs_count in 2usize..8,
        stats in prop::option::of(cache_stats()),
        disk in prop::option::of(disk_usage()),
    ) {
        let health = VfsHealth::classify("fs:", "/mnt/x", vfs_count, stats, disk);
        prop_assert_eq!(health.cache(), &VfsCacheState::Ambiguous);
        prop_assert_eq!(health.disk(), DiskState::Unavailable);
    }

    #[test]
    fn absent_stats_never_produce_numbers(
        vfs_count in 0usize..=1,
        disk in prop::option::of(disk_usage()),
    ) {
        let health = VfsHealth::classify("fs:", "/mnt/x", vfs_count, None, disk);
        prop_assert_eq!(health.cache(), &VfsCacheState::Unavailable);
        prop_assert_eq!(health.disk(), DiskState::Unavailable);
    }

    #[test]
    fn off_cache_never_reports_disk(
        path in prop::option::of("[a-z/]{1,24}"),
        disk in prop::option::of(disk_usage()),
    ) {
        let stats = VfsCacheStats::new(VfsCacheMode::Off, path);
        let health = VfsHealth::classify("fs:", "/mnt/x", 1, Some(stats), disk);
        prop_assert_eq!(health.cache(), &VfsCacheState::Off);
        prop_assert_eq!(health.disk(), DiskState::NotCached);
    }

    #[test]
    fn measured_disk_implies_active_cache(
        stats in prop::option::of(cache_stats()),
        disk in prop::option::of(disk_usage()),
    ) {
        let health = VfsHealth::classify("fs:", "/mnt/x", 1, stats, disk);
        if matches!(health.disk(), DiskState::Measured(_)) {
            prop_assert!(matches!(health.cache(), VfsCacheState::Active(_)));
        }
    }
}
