//! Actual TCAC15 reconstruction retains the same checked complete V3 owner.
use super::{Error, Intent, budget, cases, equal_image, literal, plan, raw};
use crate::NativeRecoveryQualificationError;
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::support::io::journal::MemoryStorage;

#[test]
fn binary_add_pending_mixed_committed_and_settled_reconstruct_the_same_full_native_images() {
    for case in cases() {
        let expected = raw::binary_after(&case.before, case.definition, "Payload", 37);
        let wire = literal(&case, 37);
        for state in 0..3 {
            let mut target = MemoryStorage::new(case.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            let prepared = plan(&case, 37)
                .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                .unwrap();
            if state == 2 {
                prepared.commit(&mut budget(), &|| false).unwrap();
            } else {
                drop(prepared);
                if state == 1 {
                    let base = case.definition as usize * 4096;
                    target.bytes.get_mut()[base..base + 100]
                        .copy_from_slice(&expected[base..base + 100]);
                    assert_ne!(target.bytes.get_ref(), &case.before);
                    assert_ne!(target.bytes.get_ref(), &expected);
                }
            }
            let journal_bytes = file.bytes.get_ref().clone();
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let qualified = Intent::decode(&wire, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(64210),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            assert_eq!(
                qualified.state(),
                if state == 2 {
                    ResizableState::Committed
                } else {
                    ResizableState::Pending
                }
            );
            assert_eq!(target.writes, writes.0);
            drop(qualified);
            assert_eq!((target.writes, file.writes), writes);
            assert_eq!(file.bytes.get_ref(), &journal_bytes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let result = Intent::decode(&wire, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(64210),
                    &mut budget(),
                    &|| false,
                )
                .unwrap()
                .recover_retained(&mut target, &mut budget(), &|| false)
                .unwrap();
            assert_eq!(
                result,
                if state == 2 {
                    RecoveryOutcome::Committed
                } else {
                    RecoveryOutcome::RolledBack
                }
            );
            equal_image(
                target.bytes.get_ref(),
                if state == 2 { &expected } else { &case.before },
            );
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            Intent::decode(&wire, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(64211),
                    &mut budget(),
                    &|| false,
                )
                .unwrap()
                .confirm_completed(&mut target, &mut budget(), &|| false)
                .unwrap();
            assert_eq!((target.writes, file.writes), writes);
        }
    }
}

enum Refusal {
    Identity,
    Before,
    After,
}

fn refuse(wire: &[u8], before: &[u8], after: &[u8], expected: Refusal) {
    let mut target = MemoryStorage::new(before.to_vec());
    let mut file = MemoryStorage::new(Vec::new());
    drop(
        journal::prepare_resizable_v3_expected(
            &mut target,
            &mut file,
            before,
            after,
            &mut budget(),
            &|| false,
        )
        .unwrap(),
    );
    let journal_bytes = file.bytes.get_ref().clone();
    let writes = (target.writes, file.writes);
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    let error = match Intent::decode(wire, &mut budget(), &|| false)
        .unwrap()
        .qualify_retained_recovery(checked, CatalogScope::new(64212), &mut budget(), &|| false)
    {
        Err(error) => error,
        Ok(_) => panic!("altered native facts or complete images cannot qualify"),
    };
    match expected {
        Refusal::Identity => assert!(matches!(error, Error::IdentityMismatch), "{error:?}"),
        Refusal::Before => assert!(matches!(error, Error::BeforeMismatch), "{error:?}"),
        Refusal::After => assert!(
            matches!(
                error,
                Error::Proof(NativeRecoveryQualificationError::ImageMismatch)
            ),
            "{error:?}"
        ),
    }
    assert_eq!((target.writes, file.writes), writes);
    equal_image(target.bytes.get_ref(), before);
    equal_image(file.bytes.get_ref(), &journal_bytes);
}

#[test]
fn altered_binding_identity_capacity_and_protected_images_refuse_without_any_storage_effect() {
    for case in cases() {
        let expected = raw::binary_after(&case.before, case.definition, "Payload", 37);
        let wire = literal(&case, 37);
        for offset in [56, 60, 64, 66, 68, 76] {
            let mut altered = wire.clone();
            if offset == 76 {
                altered[offset] = if case.source == 1 { 2 } else { 1 };
            } else {
                altered[offset] += 1;
            }
            refuse(&altered, &case.before, &expected, Refusal::Identity);
        }
        let mut wrong_binding = wire.clone();
        wrong_binding[24] ^= 1;
        refuse(&wrong_binding, &case.before, &expected, Refusal::Before);
        let mut wrong_width = wire.clone();
        wrong_width[78..80].copy_from_slice(&38_u16.to_le_bytes());
        refuse(&wrong_width, &case.before, &expected, Refusal::After);
        let mut changed_before = case.before.clone();
        *changed_before.last_mut().unwrap() ^= 1;
        refuse(&wire, &changed_before, &expected, Refusal::Before);
        let mut changed_after = expected;
        *changed_after.last_mut().unwrap() ^= 1;
        refuse(&wire, &case.before, &changed_after, Refusal::After);
    }
}
