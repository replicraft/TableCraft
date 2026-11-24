//! Normal consuming Save for actual same-ID four-body transitions.
use super::{ModificationClock, date, declaration};
use crate::tests::{open, request, terminal};
use crate::{
    Command, Error, QuerySqlEligibility, Response, SaveOutcome, SaveQueryChange, SaveWorker,
    SavedQueryBodyKind, SavedQueryTarget, Worker,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tablecraft_expressions::functions::dates::clock::Clock;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as raw_delete, local_select::Case, replacement::definition as oracle,
    select as raw_select, update as raw_update,
};

fn update<'a>(assignments: &'a [raw_update::Assignment<'a>]) -> raw_update::Request<'a> {
    raw_update::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
        captured_at: date(-2.5),
    }
}

#[test]
fn normal_definition_save_keeps_identity_and_publishes_actual_body_after_full_image_reopen() {
    let old_columns = [raw_select::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let new_columns = [raw_select::Projection {
        expression: "([Score] + 1)",
        alias: Some("After"),
    }];
    let old_assignments = [raw_update::Assignment {
        target: "[Score]",
        expression: "1",
    }];
    let new_assignments = [raw_update::Assignment {
        target: "[Score]",
        expression: "NeverRunMe(2)",
    }];
    let read = oracle::Body::Select(declaration(&old_columns));
    let updated_read = oracle::Body::Select(declaration(&new_columns));
    let previous_update = oracle::Body::Update(update(&old_assignments));
    let next_update = oracle::Body::Update(update(&new_assignments));
    let constant = oracle::Body::Constant {
        destination: "Target",
        alias: "Answer",
        value: -17,
        captured_at: date(-2.5),
    };
    let next_constant = oracle::Body::Constant {
        destination: "Target",
        alias: "After",
        value: 43,
        captured_at: date(-2.5),
    };
    let delete = raw_delete::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets: None,
        distinct_row: false,
        selection: None,
        captured_at: date(-2.5),
    };
    let targets = ["[Items].*"];
    let next_delete = oracle::Body::Delete(raw_delete::Request {
        targets: Some(&targets),
        selection: Some("NeverRunMe([Id])"),
        ..delete
    });
    for (previous, before_kind) in [
        (constant, SavedQueryBodyKind::Read),
        (read, SavedQueryBodyKind::Read),
        (previous_update, SavedQueryBodyKind::Update),
        (oracle::Body::Delete(delete), SavedQueryBodyKind::Delete),
    ] {
        for (proposed_body, sql, after_kind) in [
            (
                next_constant,
                "SELECT 43 AS [After]",
                SavedQueryBodyKind::Read,
            ),
            (
                updated_read,
                "SELECT Score+1 AS [After] FROM Items",
                SavedQueryBodyKind::Read,
            ),
            (
                next_update,
                "UPDATE Items SET Score=NeverRunMe(2)",
                SavedQueryBodyKind::Update,
            ),
            (
                next_delete,
                "DELETE [Items].* FROM Items WHERE NeverRunMe(Id)",
                SavedQueryBodyKind::Delete,
            ),
        ] {
            let source = oracle::source(Case::Ordinary, previous, proposed_body, date(45000.5));
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join("definition.accdb");
            std::fs::write(&path, &source.before).unwrap();
            let clock = Arc::new(ModificationClock(AtomicUsize::new(0)));
            let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
            let Response::Opened {
                document_revision,
                queries,
                ..
            } = request(&worker, open(&path, "")).unwrap()
            else {
                panic!("actual complete native source");
            };
            let query = queries
                .into_iter()
                .find(|query| query.name == "Target")
                .unwrap();
            let target = SavedQueryTarget {
                document_revision,
                object_id: query.object_id,
                name: query.name,
            };
            let original = super::super::inspect(&worker, &target);
            assert_eq!(original.body_kind, before_kind);
            if before_kind != SavedQueryBodyKind::Read {
                assert_eq!(
                    original.eligibility,
                    QuerySqlEligibility::QualifiedQueryBody
                );
            }
            assert_eq!(clock.0.load(Ordering::SeqCst), 0);
            let Response::QuerySqlReviewed { review, capability } = request(
                &worker,
                Command::ReviewQuerySql {
                    target: target.clone(),
                    original_sql: original.sql.unwrap(),
                    proposed_sql: sql.into(),
                },
            )
            .unwrap() else {
                panic!("actual nominal definition review");
            };
            assert_eq!(review.target, target);
            assert_eq!(review.native_id, source.native_query_id);
            assert!(review.changed);
            assert_eq!(review.proposed_sql, sql);
            assert_eq!(clock.0.load(Ordering::SeqCst), 1);
            assert_eq!(std::fs::read(&path).unwrap(), source.before);
            let witness = capability.reopen_witness();
            assert_eq!(witness.body_kind(), after_kind);
            assert_eq!(witness.native_id(), source.native_query_id);
            let saves = SaveWorker::new(|| {});
            let bundle = directory.path().join("definition.tcj");
            let id = saves.start_query_sql(capability, bundle.clone()).unwrap();
            let report = terminal(&saves);
            let SaveOutcome::Saved { receipt } = report.outcome else {
                panic!("actual definition Save actor: {report:?}");
            };
            assert_eq!(receipt.query_change, Some(SaveQueryChange::ExpressionSaved));
            assert_eq!(
                (
                    receipt.schema_change,
                    receipt.matched_rows,
                    receipt.changed_rows
                ),
                (None, None, None)
            );
            assert_eq!(std::fs::read(&path).unwrap(), source.expected);
            assert_eq!(clock.0.load(Ordering::SeqCst), 1);
            assert!(saves.acknowledge(id));
            assert!(!bundle.exists());

            // A body fact alone cannot publish the original image as accepted AFTER.
            std::fs::write(&path, &source.before).unwrap();
            assert!(matches!(
                request(
                    &worker,
                    Command::OpenQueryExpressionSaved {
                        witness: Arc::clone(&witness)
                    }
                ),
                Err(Error::QueryExpressionSourceChanged)
            ));
            std::fs::write(&path, &source.expected).unwrap();
            let Response::Opened {
                document_revision,
                queries,
                ..
            } = request(&worker, Command::OpenQueryExpressionSaved { witness }).unwrap()
            else {
                panic!("whole accepted AFTER must reopen");
            };
            let query = queries
                .into_iter()
                .find(|query| query.name == "Target")
                .unwrap();
            assert_eq!(query.object_id, target.object_id);
            let fresh = SavedQueryTarget {
                document_revision,
                object_id: query.object_id,
                name: query.name,
            };
            let actual = super::super::inspect(&worker, &fresh);
            assert_eq!(actual.body_kind, after_kind);
            assert_eq!(
                parse_query(actual.sql.as_deref().unwrap(), ParseLimits::default())
                    .unwrap()
                    .query()
                    .statement,
                parse_query(sql, ParseLimits::default())
                    .unwrap()
                    .query()
                    .statement,
            );
            if after_kind != SavedQueryBodyKind::Read {
                assert_eq!(actual.eligibility, QuerySqlEligibility::QualifiedQueryBody);
            }
            assert_eq!(clock.0.load(Ordering::SeqCst), 1);
            assert_eq!(std::fs::read(&path).unwrap(), source.expected);
        }
    }
}
