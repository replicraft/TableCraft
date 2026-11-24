//! Real joined review stages source values before the existing native writer/save.
use super::{assert_image, inspect, open, opened, request, save_and_acknowledge};
use crate::{Command, Error, Response};
use tablecraft_access::editing::sql::RecoverableError;
use tablecraft_query::{QueryError, UpdateError};
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::{
    field_changes, joined_update,
};

#[test]
fn joined_update_review_save_ack_and_reopen_preserve_the_independent_native_image() {
    review_save_reopen(
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET t.Score=c.Score+20 WHERE t.ID=1",
    );
}

#[test]
fn joined_correlated_predicates_save_only_selected_original_rows() {
    review_save_reopen(
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET t.Score=c.Score+20 WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.ID AND x.Score=c.Score) AND t.ID IN (SELECT x.Id FROM Changes AS x WHERE x.Score=5)",
    );
}

fn review_save_reopen(sql: &str) {
    review_source_save_reopen(joined_update::source(), sql, ["5", "7"]);
}

#[test]
fn unqualified_set_uses_the_unique_physical_target_and_reopens_exact_rows() {
    review_source_save_reopen(
        joined_update::distinct_source(),
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=c.CopiedScore+24 WHERE t.ID=1",
        ["1", "2"],
    );
}

fn review_source_save_reopen(source: joined_update::Source, sql: &str, changes: [&str; 2]) {
    let before = source.bytes;
    let definition = source.target_definition;
    let expected = field_changes::update_score(&before, definition, 0, Some(25));
    let (_directory, path, worker, revision) = opened(&before);
    let (target, _) = inspect(&worker, revision, sql);
    let (stale, _) = inspect(&worker, revision, sql);
    let Response::QueryUpdateReviewed { review, capability } = request(
        &worker,
        Command::ReviewQueryUpdate {
            target,
            parameters: Vec::new(),
        },
    )
    .unwrap() else {
        panic!("expected a real source-bound joined UPDATE review");
    };
    assert_eq!(review.table, "Table1");
    assert_eq!(review.document_revision, revision);
    assert_eq!((review.matched_rows, review.changed_rows), (1, 1));
    assert_image(&std::fs::read(&path).unwrap(), &before);
    assert!(!crate::journal_path(&path).exists());
    let receipt = save_and_acknowledge(capability, crate::journal_path(&path));
    assert_eq!(
        (receipt.matched_rows, receipt.changed_rows),
        (Some(1), Some(1))
    );
    assert!(receipt.schema_change.is_none());
    assert_image(&std::fs::read(&path).unwrap(), &expected);
    request(&worker, open(&path, "")).unwrap();
    assert!(matches!(
        request(
            &worker,
            Command::ReviewQueryUpdate {
                target: stale,
                parameters: Vec::new()
            }
        ),
        Err(Error::StaleQuery)
    ));
    let Response::Data { columns, rows, .. } = request(
        &worker,
        Command::Page {
            table: "Table1".into(),
            offset: 0,
        },
    )
    .unwrap() else {
        panic!("expected fresh target rows");
    };
    assert_eq!(columns[1].native_number, Some(1));
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][0].text, "1");
    assert_eq!(rows[0][1].text, "25");
    assert_eq!(rows[1][1].text, "NULL");
    let Response::Data { rows, .. } = request(
        &worker,
        Command::Page {
            table: "Changes".into(),
            offset: 0,
        },
    )
    .unwrap() else {
        panic!("expected unchanged joined source rows");
    };
    assert_eq!(rows[0].last().unwrap().text, changes[0]);
    assert_eq!(rows[1].last().unwrap().text, changes[1]);
    assert_image(&std::fs::read(&path).unwrap(), &expected);
    assert!(!crate::journal_path(&path).exists());
}

#[test]
fn joined_late_rhs_failure_and_repeated_target_matches_create_no_save_or_journal() {
    let before = joined_update::source().bytes;
    let (_directory, path, worker, revision) = opened(&before);
    for (sql, expected) in [
        (
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET t.Score=88 WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.ID) AND 1/(t.ID-2) <> 0",
            QueryError::Evaluation(tablecraft_expressions::EvalError::DivisionByZero),
        ),
        (
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET t.Score=10 \\ (c.Score-7)",
            QueryError::Evaluation(tablecraft_expressions::EvalError::DivisionByZero),
        ),
        (
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=1 SET t.Score=c.Score",
            QueryError::Unsupported,
        ),
    ] {
        let (target, _) = inspect(&worker, revision, sql);
        assert!(
            matches!(request(&worker, Command::ReviewQueryUpdate { target, parameters: Vec::new() }), Err(Error::QueryUpdate(RecoverableError::Plan(UpdateError::Query(actual)))) if actual == expected)
        );
        assert_image(&std::fs::read(&path).unwrap(), &before);
        assert!(!crate::journal_path(&path).exists());
    }
}

#[test]
fn target_resolution_refuses_ambiguity_parameters_and_multiple_occurrences_without_effects() {
    for (distinct, sql, parameter, expected) in [
        (
            false,
            "PARAMETERS Score LONG; UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET Score=88",
            Some("Score"),
            QueryError::AmbiguousName,
        ),
        (
            true,
            "UPDATE Table1 AS t INNER JOIN Table1 AS c ON t.ID=c.ID SET Score=88",
            None,
            QueryError::AmbiguousName,
        ),
        (
            true,
            "PARAMETERS missing LONG; UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET missing=88",
            Some("missing"),
            QueryError::UnknownName,
        ),
        (
            true,
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=88,CopiedScore=99",
            None,
            QueryError::Unsupported,
        ),
    ] {
        let source = if distinct {
            joined_update::distinct_source()
        } else {
            joined_update::source()
        };
        let (_directory, path, worker, revision) = opened(&source.bytes);
        let (target, _) = inspect(&worker, revision, sql);
        let parameters = parameter
            .into_iter()
            .map(|name| crate::ParameterInput {
                name: name.into(),
                kind: "int32".into(),
                text: "42".into(),
                is_null: false,
            })
            .collect();
        assert!(matches!(
            request(&worker, Command::ReviewQueryUpdate { target, parameters }),
            Err(Error::QueryUpdate(RecoverableError::Shape(actual))) if actual == expected
        ));
        assert_image(&std::fs::read(&path).unwrap(), &source.bytes);
        assert!(!crate::journal_path(&path).exists());
    }
}

#[test]
fn unqualified_target_late_rhs_error_discards_earlier_staged_assignment() {
    let source = joined_update::distinct_source();
    let (_directory, path, worker, revision) = opened(&source.bytes);
    let (target, _) = inspect(
        &worker,
        revision,
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=10 \\ (c.CopiedScore-2)",
    );
    assert!(matches!(
        request(
            &worker,
            Command::ReviewQueryUpdate {
                target,
                parameters: Vec::new()
            }
        ),
        Err(Error::QueryUpdate(RecoverableError::Plan(
            UpdateError::Query(QueryError::Evaluation(
                tablecraft_expressions::EvalError::DivisionByZero
            ))
        )))
    ));
    assert_image(&std::fs::read(&path).unwrap(), &source.bytes);
    assert!(!crate::journal_path(&path).exists());
}
