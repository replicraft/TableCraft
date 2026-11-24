//! Native DELETE metadata selects explicit action review, never retrieval or automatic execution.
use crate::{
    Command, ParameterInput, QueryOperation, QuerySqlEligibility, Response, SavedQueryBodyKind,
    SavedQueryTarget, Worker,
    tests::{open, request},
};
use std::sync::Arc;
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::{Clock, ClockReading};
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{
        delete as raw, local_select::Case, select::Parameter,
    },
    support::expressions::clock::CountingClock,
};

#[test]
fn actual_saved_delete_inspection_and_declined_review_preserve_the_complete_file() {
    let parameters = [Parameter {
        name: "Minimum",
        native_type: 4,
        length: None,
    }];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "StoredDelete",
            table: "Items",
            source_alias: None,
            parameters: &parameters,
            targets: None,
            distinct_row: false,
            selection: Some("[Id] >= [Minimum]"),
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("stored-delete.accdb");
    std::fs::write(&path, &source.expected).unwrap();
    let clock = Arc::new(CountingClock::new(
        ClockReading::new(ExtendedDateTime::new(2026, 11, 23, 12, 0, 0, 0).unwrap()).unwrap(),
    ));
    let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
    let Response::Opened {
        document_revision,
        queries,
        ..
    } = request(&worker, open(&path, "")).unwrap()
    else {
        panic!("actual saved DELETE file");
    };
    let query = queries
        .into_iter()
        .find(|query| query.name == "StoredDelete")
        .unwrap();
    let saved = SavedQueryTarget {
        document_revision,
        object_id: query.object_id,
        name: query.name,
    };
    let Response::QuerySqlDraft { draft } = request(
        &worker,
        Command::InspectQuerySqlDraft {
            target: saved.clone(),
        },
    )
    .unwrap() else {
        panic!("actual inert DELETE metadata");
    };
    assert_eq!(draft.body_kind, SavedQueryBodyKind::Delete);
    assert_eq!(draft.eligibility, QuerySqlEligibility::QualifiedQueryBody);
    let sql = Arc::new(draft.sql.unwrap());
    let Response::QueryParameters {
        target, parameters, ..
    } = request(
        &worker,
        Command::InspectSavedQuerySqlAction {
            target: saved.clone(),
            draft_revision: 47,
            sql: Arc::clone(&sql),
        },
    )
    .unwrap()
    else {
        panic!("actual source-bound DELETE inspection");
    };
    assert_eq!(target.operation(), QueryOperation::Delete);
    assert_eq!(target.sql().as_ptr(), sql.as_ptr());
    let (origin, epoch) = target.saved_sql_origin().unwrap();
    assert_eq!(origin, &saved);
    assert_eq!(epoch, 47);
    assert_eq!(parameters.len(), 1);
    let Response::QueryDeleteReviewed { review, capability } = request(
        &worker,
        Command::ReviewQueryDelete {
            target,
            parameters: vec![ParameterInput {
                name: "Minimum".into(),
                kind: parameters[0].kind.clone(),
                text: "2".into(),
                is_null: false,
            }],
        },
    )
    .unwrap() else {
        panic!("explicit consuming DELETE review");
    };
    assert_eq!((review.matched_rows, review.deleted_rows), (2, 2));
    drop(capability);
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    assert!(!crate::journal_path(&path).exists());
}
