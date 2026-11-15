//! Actual TCQC3 normal staging, filesystem apply and cold recovery.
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
    local_select::Case, select as raw,
};

const SCOPE: CatalogScope = CatalogScope::new(1996);
const SQL: &str = concat!(
    "PARAMETERS Floor INTEGER; ",
    "SELECT DISTINCT TOP 25 PERCENT p.Id AS Bucket, Sum(p.Score) AS Total ",
    "FROM Items AS p WHERE p.Score >= Floor GROUP BY p.Id ",
    "HAVING Sum(p.Score) > 0 ORDER BY Total DESC, Bucket",
);
const PROJECTIONS: [raw::Projection<'static>; 2] = [
    raw::Projection {
        expression: "[p].[Id]",
        alias: Some("Bucket"),
    },
    raw::Projection {
        expression: "Sum([p].[Score])",
        alias: Some("Total"),
    },
];
const PARAMETERS: [raw::Parameter<'static>; 1] = [raw::Parameter {
    name: "Floor",
    native_type: 4,
    length: None,
}];
const SORTS: [raw::Sort<'static>; 2] = [
    raw::Sort {
        expression: "[Total]",
        direction: Some("D"),
    },
    raw::Sort {
        expression: "[Bucket]",
        direction: None,
    },
];

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn source(case: Case) -> raw::Source {
    raw::source(
        case,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: Some("p"),
            flags: 50,
            top: Some("25"),
            parameters: &PARAMETERS,
            projections: &PROJECTIONS,
            selection: Some("([p].[Score] >= [Floor])"),
            group_by: &["[p].[Id]"],
            having: Some("(Sum([p].[Score]) > 0)"),
            order_by: &SORTS,
            captured_at: at(),
        },
    )
}

fn plan(source: &raw::Source) -> RecoverableNativeSelectQueryCreationPlan {
    let image = NativeImage::capture_retained(
        &mut Cursor::new(&source.before),
        SCOPE,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let parsed = parse_query(SQL, ParseLimits::default()).unwrap();
    let selected = prepare_saved_query_creation(
        image,
        parsed.query(),
        SavedQueryCreationOptions {
            destination: "Created",
            captured_at: at(),
            limits: ParseLimits::default(),
        },
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let SavedQueryCreationPlan::Select(plan) = selected else {
        panic!("actual clause family");
    };
    assert_eq!(plan.before_bytes(), source.before);
    assert_eq!(plan.after_bytes(), source.expected);
    plan
}

fn open(path: &Path) -> OfflineWriteSession {
    OfflineWriteSession::open(path, SCOPE, &mut budget(), &|| false).unwrap()
}

#[test]
fn clause_stage_keeps_query_only_receipts_and_complete_independent_after() {
    for case in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::MissingStorage,
    ] {
        let source = source(case);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("select.accdb");
        let bundle = directory.path().join("journal");
        fs::write(&path, &source.before).unwrap();
        let staged = open(&path)
            .stage_reviewed_select_query_creation_with_budgets(
                plan(&source),
                &mut budget(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        assert_eq!(staged.name(), "Created");
        assert_eq!(staged.captured_at(), at());
        assert_eq!(staged.native_query_id(), source.native_query_id);
        let wire = staged
            .plan
            .intent()
            .encode(&mut budget(), &|| false)
            .unwrap();
        assert!(wire.starts_with(b"TCQC0003"));
        assert!(matches!(
            MutationIntent::decode(&wire, &mut budget(), &|| false),
            Ok(MutationIntent::SelectQueryCreation(_))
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
fn cold_select_pending_committed_and_retired_dispatch_only_the_real_v3_original() {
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
fn source_change_cancellation_and_both_pools_preserve_the_actual_owner_without_namespace() {
    let source = source(Case::Ordinary);
    for case in 0..4 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("select.accdb");
        let actual = if case == 0 {
            &source.expected
        } else {
            &source.before
        };
        fs::write(&path, actual).unwrap();
        let mut native = if case == 2 {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let mut proof = if case == 3 {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let failure = match open(&path).stage_reviewed_select_query_creation_with_budgets(
            plan(&source),
            &mut native,
            &mut proof,
            &|| case == 1,
        ) {
            Err(failure) => failure,
            Ok(_) => panic!("changed/cancelled/exhausted original must refuse"),
        };
        match case {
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
                Cause::SelectQueryCreationIntent(SelectQueryCreationIntentError::Proof(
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
