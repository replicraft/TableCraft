//! Actual normal DELETE definition staging; user data is never executed.
use super::*;
use crate::editing::offline::{
    CompletionKind, plan::MutationIntent, test_support::retained_schema_recovery::cold_case,
};
use std::{
    fs,
    io::{Cursor, Seek, SeekFrom, Write},
};
use tablecraft_ace::{
    DeleteQueryCreationDefinition, DeleteQuerySpec, DeleteQueryTargets, InspectError, NativeImage,
    NativeQueryStorageChange, NativeRecoveryQualificationError, SelectQueryParameter,
    SelectQueryParameterType,
};
use tablecraft_io::journal::RecoveryOutcome;
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as raw, local_select::Case, select as raw_select,
};

const SCOPE: CatalogScope = CatalogScope::new(1998);

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn source(case: Case) -> raw::Source {
    let parameters = [raw_select::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let targets = ["[p].*"];
    let selection = format!("NeverRunMe('{}') > [Floor]", "long新".repeat(800));
    raw::source(
        case,
        raw::Request {
            destination: "CreatedDelete",
            table: "Items",
            source_alias: Some("p"),
            parameters: &parameters,
            targets: Some(&targets),
            distinct_row: true,
            selection: Some(&selection),
            captured_at: at(),
        },
    )
}

fn plan(source: &raw::Source) -> RecoverableNativeDeleteQueryCreationPlan {
    let image = NativeImage::capture_retained(
        &mut Cursor::new(&source.before),
        SCOPE,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let parameters = [SelectQueryParameter {
        name: "Floor",
        data_type: SelectQueryParameterType::Int32,
    }];
    let targets = ["[p].*"];
    let selection = format!("NeverRunMe('{}') > [Floor]", "long新".repeat(800));
    let definition = DeleteQueryCreationDefinition::capture(
        "CreatedDelete",
        DeleteQuerySpec {
            table: "Items",
            source_alias: Some("p"),
            parameters: &parameters,
            targets: DeleteQueryTargets::Expressions(&targets),
            distinct_row: true,
            selection: Some(&selection),
        },
        at(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let plan = image
        .plan_recoverable_delete_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(plan.before_bytes(), source.before);
    assert_eq!(plan.after_bytes(), source.expected);
    plan
}

fn open(path: &Path) -> OfflineWriteSession {
    OfflineWriteSession::open(path, SCOPE, &mut budget(), &|| false).unwrap()
}

#[test]
fn reviewed_delete_creation_saves_only_metadata_and_query_only_receipts() {
    for case in [Case::Ordinary, Case::Nullable, Case::MissingStorage] {
        let source = source(case);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("delete.accdb");
        let bundle = directory.path().join("journal");
        fs::write(&path, &source.before).unwrap();
        let staged = open(&path)
            .stage_reviewed_delete_query_creation_with_budgets(
                plan(&source),
                &mut budget(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        assert_eq!(staged.name(), "CreatedDelete");
        assert_eq!(staged.captured_at(), at());
        assert_eq!(staged.native_query_id(), source.native_query_id);
        assert!(
            matches!(
                staged.storage_change(),
                NativeQueryStorageChange::Initialized { .. }
            ) == matches!(case, Case::MissingStorage)
        );
        let wire = staged
            .plan
            .intent()
            .encode(&mut budget(), &|| false)
            .unwrap();
        assert!(wire.starts_with(b"TCQC0005"));
        assert!(matches!(
            MutationIntent::decode(&wire, &mut budget(), &|| false),
            Ok(MutationIntent::DeleteQueryCreation(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), source.before);
        assert!(!bundle.exists());
        let (owner, receipt) = staged.apply(&bundle, &mut budget(), &|| false).unwrap();
        assert_eq!(receipt.kind(), CompletionKind::Applied);
        assert_eq!(receipt.query_change(), Some(QueryChange::Created));
        assert_eq!(
            (
                receipt.matched_rows(),
                receipt.changed_rows(),
                receipt.schema_change()
            ),
            (None, None, None)
        );
        assert_eq!(receipt.outcome(), Some(RecoveryOutcome::Committed));
        owner.release().unwrap();
        assert_eq!(fs::read(&path).unwrap(), source.expected);
        assert!(!bundle.exists());
    }
}

#[test]
fn pending_committed_and_settled_delete_creation_use_only_actual_tcqc5_v3() {
    for case in [Case::Ordinary, Case::MissingStorage] {
        let source = source(case);
        for committed in [false, true] {
            for retired in [false, true] {
                let original = plan(&source);
                let encoded = original.intent().encode(&mut budget(), &|| false).unwrap();
                cold_case(
                    &source.before,
                    &source.expected,
                    encoded,
                    committed,
                    retired,
                    QueryChange::Created,
                    |pair, committed, retired| {
                        let (mut target, mut journal) = pair.resizable_storage().unwrap();
                        let prepared = original
                            .prepare_retained(&mut target, &mut journal, &mut budget(), &|| false)
                            .unwrap();
                        if committed {
                            prepared.commit(&mut budget(), &|| false).unwrap();
                        } else if retired {
                            prepared.rollback(&mut budget(), &|| false).unwrap();
                        } else {
                            drop(prepared);
                            // Model a real interrupted grown-image write while the
                            // retained journal still owns its complete BEFORE/AFTER.
                            assert!(source.expected.len() > source.before.len());
                            target
                                .seek(SeekFrom::Start(source.before.len() as u64))
                                .unwrap();
                            target
                                .write_all(&source.expected[source.before.len()..])
                                .unwrap();
                            let changed = source
                                .before
                                .iter()
                                .zip(&source.expected)
                                .position(|(left, right)| left != right)
                                .unwrap();
                            target.seek(SeekFrom::Start(0)).unwrap();
                            target.write_all(&source.expected[..=changed]).unwrap();
                        }
                    },
                );
            }
        }
    }
}

#[test]
fn stale_source_cancellation_and_both_pools_retain_the_session_without_namespace() {
    let source = source(Case::Ordinary);
    for refusal in 0..4 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("delete.accdb");
        let actual = if refusal == 0 {
            &source.expected
        } else {
            &source.before
        };
        fs::write(&path, actual).unwrap();
        let mut native = if refusal == 2 {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let mut proof = if refusal == 3 {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let failure = match open(&path).stage_reviewed_delete_query_creation_with_budgets(
            plan(&source),
            &mut native,
            &mut proof,
            &|| refusal == 1,
        ) {
            Err(failure) => failure,
            Ok(_) => panic!("refused original cannot acquire a stage"),
        };
        match refusal {
            0 => assert!(matches!(failure.cause(), Cause::SourceChanged)),
            1 => assert!(matches!(
                failure.cause(),
                Cause::Native(InspectError::Cancelled)
            )),
            2 => assert!(matches!(
                failure.cause(),
                Cause::Native(InspectError::Limit(_))
            )),
            3 => assert!(matches!(
                failure.cause(),
                Cause::DeleteQueryCreationIntent(DeleteQueryCreationIntentError::Proof(
                    NativeRecoveryQualificationError::Inspect(InspectError::Limit(_))
                ))
            )),
            _ => unreachable!(),
        }
        failure.into_session().release().unwrap();
        assert_eq!(fs::read(&path).unwrap(), *actual);
        assert!(!directory.path().join("journal").exists());
    }
}

#[test]
fn discarded_delete_stage_retains_owner_without_creating_a_namespace() {
    let source = source(Case::Ordinary);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("discard.accdb");
    fs::write(&path, &source.before).unwrap();
    let staged = open(&path)
        .stage_reviewed_delete_query_creation_with_budgets(
            plan(&source),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    assert_eq!(staged.name(), "CreatedDelete");
    staged.into_session().release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}
