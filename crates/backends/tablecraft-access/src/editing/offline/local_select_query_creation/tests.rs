//! Genuine TCQC2 staging, custody and filesystem cold recovery.
use super::*;
use crate::editing::offline::{
    CompletionKind, plan::MutationIntent, test_support::retained_schema_recovery::cold_case,
};
use crate::{SavedQueryCreationOptions, SavedQueryCreationPlan, prepare_saved_query_creation};
use std::{fs, io::Cursor};
use tablecraft_ace::{InspectError, NativeImage};
use tablecraft_io::journal::RecoveryOutcome;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::local_select as raw;

const SCOPE: CatalogScope = CatalogScope::new(1992);

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 1_000_000, 500_000_000)
}

fn source(case: raw::Case) -> raw::Source {
    raw::source(
        case,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            projections: &[raw::Projection {
                expression: "*",
                alias: None,
            }],
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    )
}

fn plan(source: &raw::Source) -> RecoverableNativeLocalSelectQueryCreationPlan {
    let image = NativeImage::capture_retained(
        &mut Cursor::new(&source.before),
        SCOPE,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let parsed = parse_query("SELECT * FROM Items", ParseLimits::default()).unwrap();
    let selected = prepare_saved_query_creation(
        image,
        parsed.query(),
        SavedQueryCreationOptions {
            destination: "Created",
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
            limits: ParseLimits::default(),
        },
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let SavedQueryCreationPlan::Local(plan) = selected else {
        panic!("wildcard source requires actual local native plan");
    };
    plan
}

fn open(path: &Path) -> OfflineWriteSession {
    OfflineWriteSession::open(path, SCOPE, &mut budget(), &|| false).unwrap()
}

#[test]
fn actual_local_stage_requalifies_and_applies_query_only_full_images() {
    for case in [raw::Case::Ordinary, raw::Case::MissingStorage] {
        let source = source(case);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("local.accdb");
        let bundle = directory.path().join("journal");
        fs::write(&path, &source.before).unwrap();
        let staged = open(&path)
            .stage_reviewed_local_select_query_creation_with_budgets(
                plan(&source),
                &mut budget(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        assert_eq!(staged.name(), "Created");
        assert_eq!(staged.native_query_id(), source.native_query_id);
        let wire = staged
            .plan
            .intent()
            .encode(&mut budget(), &|| false)
            .unwrap();
        assert!(wire.starts_with(b"TCQC0002"));
        assert!(matches!(
            MutationIntent::decode(&wire, &mut budget(), &|| false),
            Ok(MutationIntent::LocalSelectQueryCreation(_))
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
        assert_eq!(fs::read(path).unwrap(), source.expected);
        assert!(!bundle.exists());
    }
}

#[test]
fn cold_local_pending_committed_and_settled_dispatch_only_tcqc2_v3() {
    for case in [raw::Case::Ordinary, raw::Case::MissingStorage] {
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
fn stale_local_review_cancel_and_separate_pools_retain_owner_without_namespace() {
    let source = source(raw::Case::Ordinary);
    for case in 0..4 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("local.accdb");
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
        let failure = match open(&path).stage_reviewed_local_select_query_creation_with_budgets(
            plan(&source),
            &mut native,
            &mut proof,
            &|| case == 1,
        ) {
            Err(failure) => failure,
            Ok(_) => panic!("stale/cancelled/exhausted local review must refuse"),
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
                Cause::LocalSelectQueryCreationIntent(_)
            )),
            _ => unreachable!(),
        }
        failure.into_session().release().unwrap();
        assert_eq!(fs::read(path).unwrap(), *actual);
        assert!(!directory.path().join("journal").exists());
    }
}
