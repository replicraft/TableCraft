//! Existing memory-cold retained UPDATE journey shared by real TCNI28/29 tests.
use crate::{NativeUpdateIntent, RecoverableNativeEditPlan};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::support::io::journal::MemoryStorage;

fn budget() -> ResourceBudget {
    ResourceBudget::new(2_000_000_000, 4_000_000, 1_000_000_000)
}

fn decode(original: &[u8]) -> NativeUpdateIntent {
    NativeUpdateIntent::decode(original, &mut budget(), &|| false).unwrap()
}

pub(super) fn run(
    before: &[u8],
    after: &[u8],
    original: &[u8],
    make_plan: impl Fn() -> RecoverableNativeEditPlan,
) {
    for state in 0..3 {
        let mut target = MemoryStorage::new(before.to_vec());
        let mut journal_file = MemoryStorage::new(Vec::new());
        let prepared = make_plan()
            .prepare_retained(&mut target, &mut journal_file, &mut budget(), &|| false)
            .unwrap();
        if state == 2 {
            prepared.commit(&mut budget(), &|| false).unwrap();
        } else {
            drop(prepared);
            if state == 1 {
                let changed = before
                    .iter()
                    .zip(after)
                    .enumerate()
                    .filter_map(|(offset, (before, after))| (before != after).then_some(offset))
                    .collect::<Vec<_>>();
                if changed.is_empty() {
                    assert_eq!(before, after);
                } else {
                    assert!(changed.len() >= 2);
                    let split = changed[changed.len() / 2];
                    target.bytes.get_mut()[..split].copy_from_slice(&after[..split]);
                    assert!(target.bytes.get_ref().as_slice() != before);
                    assert!(target.bytes.get_ref().as_slice() != after);
                }
            }
        }
        let checked = journal::inspect_v3(&mut journal_file, &mut budget(), &|| false).unwrap();
        let qualified = decode(original)
            .qualify_retained_recovery(checked, CatalogScope::new(4328), &mut budget(), &|| false)
            .unwrap();
        assert_eq!(
            qualified.state(),
            if state == 2 {
                ResizableState::Committed
            } else {
                ResizableState::Pending
            }
        );
        let outcome = qualified
            .recover_retained(&mut target, &mut budget(), &|| false)
            .unwrap();
        assert_eq!(
            outcome,
            if state == 2 {
                RecoveryOutcome::Committed
            } else {
                RecoveryOutcome::RolledBack
            }
        );
        assert_eq!(
            target.bytes.get_ref().as_slice(),
            if state == 2 { after } else { before }
        );
        let writes = target.writes;
        let checked = journal::inspect_v3(&mut journal_file, &mut budget(), &|| false).unwrap();
        decode(original)
            .qualify_retained_recovery(checked, CatalogScope::new(4329), &mut budget(), &|| false)
            .unwrap()
            .confirm_completed(&mut target, &mut budget(), &|| false)
            .unwrap();
        assert_eq!(target.writes, writes);
    }
}
