//! Actual saved UPDATE metadata issues a distinct inert action inspection origin.
use crate::{
    Command, Error, QuerySqlEditError, Response, SavedQueryBodyKind, SavedQueryTarget, Worker,
    tests::request,
};
use std::sync::Arc;
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::{Clock, ClockReading};
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{local_select::Case, update as raw},
    support::expressions::clock::CountingClock,
};

fn source() -> raw::Source {
    let parameters = [raw::Parameter {
        name: "Minimum",
        native_type: 4,
        length: None,
    }];
    let assignments = [raw::Assignment {
        target: "[Items].[Score]",
        expression: "[Score] + 7",
    }];
    raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "StoredUpdate",
            table: "Items",
            source_alias: None,
            parameters: &parameters,
            assignments: &assignments,
            selection: Some("[Id] >= [Minimum]"),
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    )
}

#[test]
fn actual_saved_update_inspection_retains_identity_epoch_and_uses_real_review() {
    let source = source();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("saved-update.accdb");
    std::fs::write(&path, &source.expected).unwrap();
    let clock = Arc::new(CountingClock::new(
        ClockReading::new(ExtendedDateTime::new(2026, 11, 15, 12, 0, 0, 0).unwrap()).unwrap(),
    ));
    let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
    let Response::Opened {
        document_revision,
        queries,
        ..
    } = request(
        &worker,
        Command::Open {
            path: path.clone(),
            password: String::new(),
        },
    )
    .unwrap()
    else {
        panic!("actual saved UPDATE source");
    };
    let query = queries
        .into_iter()
        .find(|query| query.name == "StoredUpdate")
        .unwrap();
    let saved = SavedQueryTarget {
        document_revision,
        object_id: query.object_id,
        name: query.name,
    };
    // INT is semantically the same ordered declaration as native canonical LONG.
    let sql = "PARAMETERS [Minimum] INT; UPDATE [Items] SET [Items].[Score] = [Score] + 7 WHERE [Id] >= [Minimum]";
    let shared_sql = Arc::new(sql.to_string());
    let Response::QueryParameters { target, parameters } = request(
        &worker,
        Command::InspectSavedQuerySqlAction {
            target: saved.clone(),
            draft_revision: 23,
            sql: Arc::clone(&shared_sql),
        },
    )
    .unwrap() else {
        panic!("actual saved action inspection");
    };
    assert_eq!(target.saved_sql_origin(), Some((&saved, 23)));
    assert_eq!(target.operation(), crate::QueryOperation::Update);
    assert_eq!(target.sql(), sql);
    assert!(Arc::ptr_eq(&target.sql, &shared_sql));
    assert_eq!(target.sql().as_ptr(), shared_sql.as_ptr());
    assert_eq!(parameters.len(), 1);
    assert_eq!(parameters[0].name, "Minimum");
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    assert!(!crate::journal_path(&path).exists());

    let Response::QueryUpdateReviewed { review, capability } = request(
        &worker,
        Command::ReviewQueryUpdate {
            target: Arc::clone(&target),
            parameters: vec![crate::ParameterInput {
                name: "Minimum".into(),
                kind: parameters[0].kind.clone(),
                text: "2".into(),
                is_null: false,
            }],
        },
    )
    .unwrap() else {
        panic!("real consuming row-action review");
    };
    assert_eq!((review.matched_rows, review.changed_rows), (2, 2));
    drop(capability);
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    assert!(!crate::journal_path(&path).exists());

    // Fresh restoration observes the actual saved family and compares its model;
    // it neither executes the action nor captures a new modification timestamp.
    let Response::RestoredQuerySqlDraft {
        draft,
        baseline_matches,
    } = request(
        &worker,
        Command::InspectRestoredQuerySqlDraft {
            target: saved.clone(),
            original_sql: sql.into(),
        },
    )
    .unwrap()
    else {
        panic!("actual UPDATE restoration observation");
    };
    assert_eq!(draft.target, saved);
    assert_eq!(draft.body_kind, SavedQueryBodyKind::Update);
    assert!(baseline_matches);
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    let Response::QueryParameters {
        target: authored, ..
    } = request(
        &worker,
        Command::InspectQuery {
            document_revision,
            sql: sql.into(),
        },
    )
    .unwrap()
    else {
        panic!("existing authored syntax inspection");
    };
    assert!(authored.saved_sql_origin().is_none());

    for changed in [sql.replace("+ 7", "+ 8"), sql.replace(" INT;", " DOUBLE;")] {
        assert!(matches!(
            request(
                &worker,
                Command::InspectSavedQuerySqlAction {
                    target: saved.clone(),
                    draft_revision: 23,
                    sql: Arc::new(changed),
                }
            ),
            Err(Error::QuerySqlEdit(QuerySqlEditError::OriginalChanged))
        ));
    }
    let mut wrong = saved.clone();
    wrong.object_id ^= 1;
    assert!(matches!(
        request(
            &worker,
            Command::InspectSavedQuerySqlAction {
                target: wrong,
                draft_revision: 23,
                sql: Arc::clone(&shared_sql),
            }
        ),
        Err(Error::StaleSavedQuery)
    ));
    request(
        &worker,
        Command::Open {
            path: path.clone(),
            password: String::new(),
        },
    )
    .unwrap();
    assert!(matches!(
        request(
            &worker,
            Command::ReviewQueryUpdate {
                target,
                parameters: Vec::new(),
            }
        ),
        Err(Error::StaleQuery)
    ));
    assert!(matches!(
        request(
            &worker,
            Command::InspectSavedQuerySqlAction {
                target: saved,
                draft_revision: 23,
                sql: Arc::new("UPDATE (".into()),
            }
        ),
        Err(Error::StaleSavedQuery)
    ));
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    assert!(!crate::journal_path(&path).exists());
}
