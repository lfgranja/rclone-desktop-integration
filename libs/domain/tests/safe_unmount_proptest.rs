//! Property invariants for the unmount gate and the observed drain (spec 015).
//!
//! The honesty rules are load-bearing: an unobservable queue never warns, the
//! drain never times out before its deadline, and a backwards clock never
//! shortens a renewed wait.

use proptest::prelude::*;
use rclone_domain::{
    prompt_for, DrainSession, DrainTick, UnmountPrompt, VfsQueueItem, VfsQueueSnapshot,
    DRAIN_TIMEOUT_MS,
};

fn snapshot(sizes: &[u64]) -> VfsQueueSnapshot {
    VfsQueueSnapshot::new(
        sizes
            .iter()
            .enumerate()
            .map(|(index, size)| {
                VfsQueueItem::new(
                    i64::try_from(index).unwrap_or_default(),
                    format!("f-{index}.bin"),
                    *size,
                    0,
                    false,
                )
            })
            .collect(),
    )
}

fn pending_snapshot() -> VfsQueueSnapshot {
    snapshot(&[6])
}

proptest! {
    #[test]
    fn unobservable_never_warns(_unused in 0u8..1) {
        prop_assert_eq!(prompt_for(None), UnmountPrompt::Proceed);
    }

    #[test]
    fn prompt_warns_exactly_when_items_exist(sizes in prop::collection::vec(0u64..1_000, 0..5)) {
        let snap = snapshot(&sizes);
        let expected = if sizes.is_empty() { UnmountPrompt::Proceed } else { UnmountPrompt::Warn };
        prop_assert_eq!(prompt_for(Some(&snap)), expected);
    }

    #[test]
    fn drain_never_times_out_before_the_deadline(
        start in 0u64..10_000,
        elapsed in 0u64..DRAIN_TIMEOUT_MS,
    ) {
        let session = DrainSession::new(start, DRAIN_TIMEOUT_MS);
        prop_assert_eq!(
            session.tick(start.saturating_add(elapsed), &pending_snapshot()),
            DrainTick::Continue
        );
    }

    #[test]
    fn renew_from_a_backwards_clock_never_shortens_the_deadline(
        start in 0u64..10_000,
        back in 0u64..10_000,
    ) {
        let original = DrainSession::new(start, DRAIN_TIMEOUT_MS);
        let mut renewed = original.clone();
        renewed.renew(start.saturating_sub(back));
        let just_before = start.saturating_add(DRAIN_TIMEOUT_MS).saturating_sub(1);
        prop_assert_eq!(original.tick(just_before, &pending_snapshot()), DrainTick::Continue);
        prop_assert_eq!(renewed.tick(just_before, &pending_snapshot()), DrainTick::Continue);
    }
}
