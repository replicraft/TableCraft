//! Actual TCAC15 staging and cold recovery retain independent native bytes.
use super::*;
use crate::editing::offline::{CompletionKind, test_support::retained_schema_recovery};
use std::{fs, io::Cursor};
use tablecraft_ace::{
    BinaryFieldAdditionDefinition, CreateColumn, RecoverableBinaryFieldAdditionPlan,
};
use tablecraft_io::journal::RecoveryOutcome;
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::{
    fields, unadorned_fields as raw,
};

const SCOPE: CatalogScope = CatalogScope::new(17313);

fn budget() -> ResourceBudget {
    ResourceBudget::new(u64::MAX, u64::MAX, u64::MAX)
}

fn open(path: &Path) -> OfflineWriteSession {
    OfflineWriteSession::open(path, SCOPE, &mut budget(), &|| false).unwrap()
}

fn plan(before: &[u8]) -> RecoverableBinaryFieldAdditionPlan {
    let image =
        NativeImage::capture_retained(&mut Cursor::new(before), SCOPE, &mut budget(), &|| false)
            .unwrap();
    let definition = BinaryFieldAdditionDefinition::capture(
        CreateColumn::short_binary("Payload", 37).unwrap(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    image
        .plan_recoverable_retained_binary_field_addition(
            "Table1",
            definition,
            &mut budget(),
            &|| false,
        )
        .unwrap()
}

#[test]
fn binary_stage_apply_emits_schema_only_receipt_and_independent_full_image() {
    let source = fields::source(fields::Case::FirstNumber);
    let expected = raw::binary_after(&source.bytes, source.definition, "Payload", 37);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("binary.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.bytes).unwrap();
    let staged = open(&path)
        .stage_reviewed_retained_binary_field_addition_with_budgets(
            plan(&source.bytes),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    assert_eq!((staged.table(), staged.column()), ("Table1", "Payload"));
    assert_eq!(fs::read(&path).unwrap(), source.bytes);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    let (owner, receipt) = staged.apply(&bundle, &mut budget(), &|| false).unwrap();
    assert_eq!(receipt.kind(), CompletionKind::Applied);
    assert_eq!(receipt.outcome(), Some(RecoveryOutcome::Committed));
    assert_eq!(receipt.schema_change(), Some(SchemaChange::ColumnAdded));
    assert_eq!(
        (receipt.matched_rows(), receipt.changed_rows()),
        (None, None)
    );
    owner.release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), expected);
}

#[test]
fn binary_pending_committed_and_retired_cold_paths_rebuild_the_real_original() {
    let source = fields::source(fields::Case::FirstNumber);
    let expected = raw::binary_after(&source.bytes, source.definition, "Payload", 37);
    for committed in [false, true] {
        for retired in [false, true] {
            let original = plan(&source.bytes);
            let encoded = original.intent().encode(&mut budget(), &|| false).unwrap();
            assert!(encoded.starts_with(b"TCAC0015"));
            retained_schema_recovery::cold_case(
                &source.bytes,
                &expected,
                encoded,
                committed,
                retired,
                SchemaChange::ColumnAdded,
                |pair, committed, retired| {
                    let (mut target, mut journal) = pair.resizable_storage().unwrap();
                    let prepared = original
                        .prepare_retained(&mut target, &mut journal, &mut budget(), &|| false)
                        .unwrap();
                    if committed {
                        prepared.commit(&mut budget(), &|| false).unwrap();
                    } else if retired {
                        prepared.rollback(&mut budget(), &|| false).unwrap();
                    }
                },
            );
        }
    }
}

#[test]
fn binary_stage_limits_cancellation_and_changed_original_retain_custody_without_namespace() {
    let source = fields::source(fields::Case::FirstNumber);
    for mode in 0..4 {
        let reviewed = plan(&source.bytes);
        let changed = raw::binary_after(&source.bytes, source.definition, "Other", 11);
        let before = if mode == 3 { &changed } else { &source.bytes };
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("binary.accdb");
        fs::write(&path, before).unwrap();
        let mut native = if mode == 0 {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let mut proof = if mode == 1 {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let failure = open(&path)
            .stage_reviewed_retained_binary_field_addition_with_budgets(
                reviewed,
                &mut native,
                &mut proof,
                &|| mode == 2,
            )
            .err()
            .expect("review does not grant a different source or bypass operation budgets");
        assert_eq!(failure.phase(), Phase::Planning);
        match mode {
            0 | 1 => assert!(matches!(
                failure.cause(),
                Cause::Native(InspectError::Limit(_))
            )),
            2 => assert!(matches!(
                failure.cause(),
                Cause::Native(InspectError::Cancelled)
            )),
            3 => assert!(matches!(failure.cause(), Cause::SourceChanged)),
            _ => unreachable!(),
        }
        assert!(failure.pair_state().is_none());
        assert!(failure.current_outcome().is_none());
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
        assert_eq!(&fs::read(&path).unwrap(), before);
        failure.into_session().release().unwrap();
    }
}
