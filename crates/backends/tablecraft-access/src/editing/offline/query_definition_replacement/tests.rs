//! Real same-ID definition stages and cold filesystem recovery; never row actions.
use super::StagedQueryDefinitionReplacement;
use crate::editing::offline::{
    Cause, CompletionKind, OfflineWriteSession, Phase, QueryChange, plan::MutationIntent,
    test_support::retained_schema_recovery::cold_case,
};
use std::{
    fs,
    io::{Cursor, Seek, SeekFrom, Write},
    path::Path,
};
use tablecraft_ace::{
    InspectError, NativeImage, NativeRecoveryQualificationError,
    QueryDefinitionReplacementDefinition, QueryDefinitionReplacementIntentError,
    RecoverableNativeQueryDefinitionReplacementPlan, SelectQueryDistinct, SelectQueryPredicate,
    SelectQueryProjection, SelectQuerySource, SelectQuerySpec, UpdateQueryAssignment,
    UpdateQuerySpec,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_io::journal::RecoveryOutcome;
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement, replacement::definition as oracle, select, update,
};

const SCOPE: CatalogScope = CatalogScope::new(62051);

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn select_request<'a>(columns: &'a [select::Projection<'a>]) -> select::Request<'a> {
    select::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections: columns,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

fn update_request<'a>(assignments: &'a [update::Assignment<'a>]) -> update::Request<'a> {
    update::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

fn source(case: Case, update_body: bool, expression: &str) -> replacement::Source {
    let columns = [select::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let old = [update::Assignment {
        target: "[Score]",
        expression: "NULL",
    }];
    let assignments = [update::Assignment {
        target: "[Table2].[col1]",
        expression,
    }];
    let (before, after) = if update_body {
        (
            oracle::Body::Select(select_request(&columns)),
            oracle::Body::Update(update_request(&assignments)),
        )
    } else {
        (
            oracle::Body::Update(update_request(&old)),
            oracle::Body::Select(select_request(&columns)),
        )
    };
    oracle::source(case, before, after, at())
}

fn plan(
    source: &replacement::Source,
    update_body: bool,
    expression: &str,
) -> RecoverableNativeQueryDefinitionReplacementPlan {
    let image = NativeImage::capture_retained(
        &mut Cursor::new(&source.before),
        SCOPE,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let definition = if update_body {
        let assignments = [UpdateQueryAssignment {
            target: "[Table2].[col1]",
            expression,
        }];
        QueryDefinitionReplacementDefinition::capture_update(
            "Target",
            UpdateQuerySpec {
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: &assignments,
                selection: None,
            },
            at(),
            &mut budget(),
            &|| false,
        )
        .unwrap()
    } else {
        let columns = [SelectQueryProjection::Expression {
            expression: "[Id]",
            alias: None,
        }];
        QueryDefinitionReplacementDefinition::capture_select(
            "Target",
            SelectQuerySpec {
                source: SelectQuerySource {
                    table: "Items",
                    alias: None,
                },
                predicate: SelectQueryPredicate {
                    distinct: SelectQueryDistinct::All,
                    top: None,
                },
                parameters: &[],
                projections: &columns,
                selection: None,
                group_by: &[],
                having: None,
                order_by: &[],
            },
            at(),
            &mut budget(),
            &|| false,
        )
        .unwrap()
    };
    let plan = image
        .plan_recoverable_query_definition_replacement(definition, &mut budget(), &|| false)
        .unwrap();
    equal(plan.before_bytes(), &source.before);
    equal(plan.after_bytes(), &source.expected);
    assert_eq!(plan.native_query_id(), source.native_query_id);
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
fn reviewed_family_replacements_stage_and_apply_only_query_definition_receipts() {
    for update_body in [false, true] {
        for case in [Case::Ordinary, Case::Nullable, Case::MissingStorage] {
            let source = source(case, update_body, "NeverRunMe()");
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("replacement.accdb");
            let bundle = directory.path().join("journal");
            fs::write(&path, &source.before).unwrap();
            let staged: StagedQueryDefinitionReplacement = open(&path)
                .stage_reviewed_query_definition_replacement_with_budgets(
                    plan(&source, update_body, "NeverRunMe()"),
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
            assert!(wire.starts_with(b"TCQR0002"));
            assert!(matches!(
                MutationIntent::decode(&wire, &mut budget(), &|| false),
                Ok(MutationIntent::QueryDefinitionReplacement(_))
            ));
            equal(&fs::read(&path).unwrap(), &source.before);
            assert!(!bundle.exists());
            // Discarding a real stage retains the exact exclusive source owner;
            // the next independently reviewed stage must still requalify it.
            let owner = staged.into_session();
            let staged = owner
                .stage_reviewed_query_definition_replacement_with_budgets(
                    plan(&source, update_body, "NeverRunMe()"),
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
fn real_tcqr2_pending_grown_mix_committed_and_settled_recovery_keep_the_checked_owner() {
    let long = format!("'{}'", "新".repeat(2200));
    for update_body in [false, true] {
        let expression = if update_body { long.as_str() } else { "77" };
        let source = source(Case::Ordinary, update_body, expression);
        for committed in [false, true] {
            for retired in [false, true] {
                let original = plan(&source, update_body, expression);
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
                            .prepare_retained(&mut target, &mut journal, &mut budget(), &|| false)
                            .unwrap();
                        if committed {
                            prepared.commit(&mut budget(), &|| false).unwrap();
                        } else if retired {
                            prepared.rollback(&mut budget(), &|| false).unwrap();
                        } else {
                            drop(prepared);
                            if update_body {
                                assert!(source.expected.len() > source.before.len() + 17);
                                // Only real AFTER-origin bytes extend actual EOF;
                                // no fabricated zero tails or pre-resize occur.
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

#[test]
fn changed_source_cancel_native_and_proof_pools_keep_session_without_namespace() {
    let source = source(Case::Ordinary, true, "77");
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
        let failure = match open(&path).stage_reviewed_query_definition_replacement_with_budgets(
            plan(&source, true, "77"),
            &mut native,
            &mut proof,
            &|| refusal == 1,
        ) {
            Err(failure) => failure,
            Ok(_) => panic!("refused reviewed original cannot produce a stage"),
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
                Cause::QueryDefinitionReplacementIntent(
                    QueryDefinitionReplacementIntentError::Proof(
                        NativeRecoveryQualificationError::Inspect(InspectError::Limit(_))
                    )
                )
            )),
            _ => unreachable!(),
        }
        failure.into_session().release().unwrap();
        equal(&fs::read(path).unwrap(), actual);
        assert!(!directory.path().join("journal").exists());
    }
}
