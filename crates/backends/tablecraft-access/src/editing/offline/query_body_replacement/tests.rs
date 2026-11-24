//! Real reviewed four-body saves remain query-only through cold filesystem recovery.
use super::StagedQueryBodyReplacement;
use crate::{
    editing::offline::{
        Cause, CompletionKind, OfflineWriteSession, Phase, QueryChange, plan::MutationIntent,
        test_support::retained_schema_recovery::cold_case,
    },
    prepare_saved_query_body_replacement,
};
use std::{
    fs,
    io::{Cursor, Seek, SeekFrom, Write},
    path::Path,
};
use tablecraft_ace::{
    InspectError, NativeImage, NativeRecoveryQualificationError, QueryBodyReplacementIntentError,
    RecoverableNativeQueryBodyReplacementPlan,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_io::journal::RecoveryOutcome;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    self as creation, delete, local_select::Case, replacement, replacement::definition as raw,
    select, update,
};

const SCOPE: CatalogScope = CatalogScope::new(62711);

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn created() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(&mut Cursor::new(bytes), SCOPE, &mut budget(), &|| false).unwrap()
}

fn read<'a>(projections: &'a [select::Projection<'a>]) -> select::Request<'a> {
    select::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: created(),
    }
}

fn proposed(kind: u16, expression: &str) -> String {
    match kind {
        1 => String::from("SELECT 88 AS [After] FROM [Items]"),
        2 => String::from("UPDATE [Items] SET [Score] = 88"),
        3 => format!("DELETE FROM [Items] WHERE {expression}"),
        4 => String::from("SELECT -17 AS [Answer]"),
        _ => unreachable!(),
    }
}

fn source(case: Case, kind: u16, expression: &str, source_free: bool) -> replacement::Source {
    let columns = [select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let after_columns = [select::Projection {
        expression: "88",
        alias: Some("After"),
    }];
    let assignments = [update::Assignment {
        target: "[Score]",
        expression: "88",
    }];
    let next = match kind {
        1 => raw::Body::Select(read(&after_columns)),
        2 => raw::Body::Update(update::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: &assignments,
            selection: None,
            captured_at: created(),
        }),
        3 => raw::Body::Delete(delete::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: None,
            distinct_row: false,
            selection: Some(expression),
            captured_at: created(),
        }),
        4 => raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: created(),
        },
        _ => unreachable!(),
    };
    if source_free {
        assert_eq!(kind, 4);
        let original = creation::source("Target", "Before", 42, created());
        let expected = raw::after(&original.expected, original.native_query_id, next, at());
        replacement::Source {
            before: original.expected,
            expected,
            native_query_id: original.native_query_id,
        }
    } else {
        raw::source(case, raw::Body::Select(read(&columns)), next, at())
    }
}

fn plan(
    source: &replacement::Source,
    kind: u16,
    expression: &str,
    source_free: bool,
) -> RecoverableNativeQueryBodyReplacementPlan {
    let original = parse_query(
        if source_free {
            "SELECT 42 AS [Before]"
        } else {
            "SELECT [Id] AS [Before] FROM [Items]"
        },
        ParseLimits::default(),
    )
    .unwrap();
    let proposed = parse_query(&proposed(kind, expression), ParseLimits::default()).unwrap();
    let plan = prepare_saved_query_body_replacement(
        image(&source.before),
        "Target",
        &original,
        &proposed,
        at(),
        ParseLimits::default(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    equal(plan.before_bytes(), &source.before);
    equal(plan.after_bytes(), &source.expected);
    assert_eq!(plan.native_query_id(), source.native_query_id);
    if source_free {
        assert_eq!(plan.intent().source_native_id(), None);
        assert_eq!(plan.intent().source_definition_page(), None);
    }
    plan
}

fn equal(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len());
    assert_eq!(
        actual
            .iter()
            .zip(expected)
            .position(|(left, right)| left != right),
        None
    );
}

fn open(path: &Path) -> OfflineWriteSession {
    OfflineWriteSession::open(path, SCOPE, &mut budget(), &|| false).unwrap()
}

#[test]
fn reviewed_four_body_stages_apply_query_only_receipts_and_discard_retains_exact_owner() {
    for kind in 1..=4 {
        for case in [Case::Ordinary, Case::MissingStorage] {
            let source = source(case, kind, "NeverRunMe()", false);
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("replacement.accdb");
            let bundle = directory.path().join("journal");
            fs::write(&path, &source.before).unwrap();
            let staged: StagedQueryBodyReplacement = open(&path)
                .stage_reviewed_query_body_replacement_with_budgets(
                    plan(&source, kind, "NeverRunMe()", false),
                    &mut budget(),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            assert_eq!(staged.name(), "Target");
            assert_eq!(staged.native_query_id(), source.native_query_id);
            assert_eq!(staged.captured_update(), at());
            let wire = staged
                .plan
                .intent()
                .encode(&mut budget(), &|| false)
                .unwrap();
            assert!(wire.starts_with(b"TCQR0003"));
            assert!(matches!(
                MutationIntent::decode(&wire, &mut budget(), &|| false),
                Ok(MutationIntent::QueryBodyReplacement(_))
            ));
            equal(&fs::read(&path).unwrap(), &source.before);
            assert!(!bundle.exists());
            let owner = staged.into_session();
            let staged = owner
                .stage_reviewed_query_body_replacement_with_budgets(
                    plan(&source, kind, "NeverRunMe()", false),
                    &mut budget(),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            let (owner, receipt) = staged.apply(&bundle, &mut budget(), &|| false).unwrap();
            assert_eq!(receipt.kind(), CompletionKind::Applied);
            assert_eq!(receipt.query_change(), Some(QueryChange::ExpressionSaved));
            assert_eq!(
                (
                    receipt.matched_rows(),
                    receipt.changed_rows(),
                    receipt.schema_change(),
                    receipt.database_options_change()
                ),
                (None, None, None, None)
            );
            assert_eq!(receipt.outcome(), Some(RecoveryOutcome::Committed));
            owner.release().unwrap();
            equal(&fs::read(&path).unwrap(), &source.expected);
            assert!(!bundle.exists());
        }
    }
}

#[test]
fn four_body_cold_pending_mixed_committed_and_retired_recovery_keep_full_original_and_after() {
    let long = format!("NeverRunMe('{}')", "新".repeat(2200));
    for kind in 1..=4 {
        for source_free in [false, true] {
            if source_free && kind != 4 {
                continue;
            }
            let expression = if kind == 3 { long.as_str() } else { "88" };
            let source = source(Case::Ordinary, kind, expression, source_free);
            for committed in [false, true] {
                for retired in [false, true] {
                    let original = plan(&source, kind, expression, source_free);
                    let wire = original.intent().encode(&mut budget(), &|| false).unwrap();
                    cold_case(
                        &source.before,
                        &source.expected,
                        wire,
                        committed,
                        retired,
                        QueryChange::ExpressionSaved,
                        |pair, committed, retired| {
                            let (mut target, mut journal) = pair.resizable_storage().unwrap();
                            let prepared = original
                                .prepare_retained(&mut target, &mut journal, &mut budget(), &|| {
                                    false
                                })
                                .unwrap();
                            if committed {
                                prepared.commit(&mut budget(), &|| false).unwrap();
                            } else if retired {
                                prepared.rollback(&mut budget(), &|| false).unwrap();
                            } else {
                                drop(prepared);
                                if kind == 3 {
                                    assert!(source.expected.len() > source.before.len() + 17);
                                    target.seek(SeekFrom::Start(0)).unwrap();
                                    target
                                        .write_all(&source.expected[..source.before.len() + 17])
                                        .unwrap();
                                    target.flush().unwrap();
                                }
                            }
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn stale_cancel_and_independent_native_proof_pools_keep_custody_without_namespace() {
    let source = source(Case::Ordinary, 4, "unused", false);
    for refusal in 0..4 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("replacement.accdb");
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
        let failure = match open(&path).stage_reviewed_query_body_replacement_with_budgets(
            plan(&source, 4, "unused", false),
            &mut native,
            &mut proof,
            &|| refusal == 1,
        ) {
            Err(failure) => failure,
            Ok(_) => panic!("refused actual review cannot issue stage"),
        };
        assert_eq!(failure.phase(), Phase::Planning);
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
                Cause::QueryBodyReplacementIntent(QueryBodyReplacementIntentError::Proof(
                    NativeRecoveryQualificationError::Inspect(InspectError::Limit(_))
                ))
            )),
            _ => unreachable!(),
        }
        failure.into_session().release().unwrap();
        equal(&fs::read(&path).unwrap(), actual);
        assert!(!directory.path().join("journal").exists());
    }
}
