//! Actual normal UPDATE definition staging; user data is never executed.
use super::*;
use crate::editing::offline::{
    CompletionKind, plan::MutationIntent, test_support::retained_schema_recovery::cold_case,
};
use crate::{SavedQueryCreationOptions, SavedQueryCreationPlan, prepare_saved_query_creation};
use std::{fs, io::Cursor};
use tablecraft_ace::{InspectError, NativeImage, NativeRecoveryQualificationError};
use tablecraft_io::journal::RecoveryOutcome;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, update as raw,
};

const SCOPE: CatalogScope = CatalogScope::new(1998);
const SQL: &str = "PARAMETERS [Floor] INTEGER; UPDATE [Items] AS [p] SET \
    [p].[Score]=[p].[Score]+7, [Table2].[col1]=[Floor] WHERE [p].[Id]>=[Floor]";

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn source(case: Case) -> raw::Source {
    let parameters = [raw::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let assignments = [
        raw::Assignment {
            target: "[p].[Score]",
            expression: "([p].[Score] + 7)",
        },
        raw::Assignment {
            target: "[Table2].[col1]",
            expression: "[Floor]",
        },
    ];
    raw::source(
        case,
        raw::Request {
            destination: "CreatedUpdate",
            table: "Items",
            source_alias: Some("p"),
            parameters: &parameters,
            assignments: &assignments,
            selection: Some("([p].[Id] >= [Floor])"),
            captured_at: at(),
        },
    )
}

fn plan(source: &raw::Source) -> RecoverableNativeUpdateQueryCreationPlan {
    let image = NativeImage::capture_retained(
        &mut Cursor::new(&source.before),
        SCOPE,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let query = parse_query(SQL, ParseLimits::default()).unwrap();
    let selected = prepare_saved_query_creation(
        image,
        query.query(),
        SavedQueryCreationOptions {
            destination: "CreatedUpdate",
            captured_at: at(),
            limits: ParseLimits::default(),
        },
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(selected.name(), "CreatedUpdate");
    assert_eq!(selected.captured_at(), at());
    assert_eq!(selected.before_bytes(), source.before);
    assert_eq!(selected.after_bytes(), source.expected);
    let SavedQueryCreationPlan::Update(plan) = selected else {
        panic!("actual UPDATE family");
    };
    plan
}

fn open(path: &Path) -> OfflineWriteSession {
    OfflineWriteSession::open(path, SCOPE, &mut budget(), &|| false).unwrap()
}

#[test]
fn reviewed_update_creation_saves_only_metadata_and_query_only_receipts() {
    for case in [Case::Ordinary, Case::Nullable, Case::MissingStorage] {
        let source = source(case);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("update.accdb");
        let bundle = directory.path().join("journal");
        fs::write(&path, &source.before).unwrap();
        let staged = open(&path)
            .stage_reviewed_update_query_creation_with_budgets(
                plan(&source),
                &mut budget(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        assert_eq!(staged.name(), "CreatedUpdate");
        assert_eq!(staged.captured_at(), at());
        assert_eq!(staged.native_query_id(), source.native_query_id);
        let wire = staged
            .plan
            .intent()
            .encode(&mut budget(), &|| false)
            .unwrap();
        assert!(wire.starts_with(b"TCQC0004"));
        assert!(matches!(
            MutationIntent::decode(&wire, &mut budget(), &|| false),
            Ok(MutationIntent::UpdateQueryCreation(_))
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
fn pending_committed_and_settled_update_creation_use_only_actual_tcqc4_v3() {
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
        let path = directory.path().join("update.accdb");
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
        let failure = match open(&path).stage_reviewed_update_query_creation_with_budgets(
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
                Cause::UpdateQueryCreationIntent(UpdateQueryCreationIntentError::Proof(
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
