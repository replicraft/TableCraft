//! Actual design import/build and retrieval share predicate/tie/eager semantics.
use super::{Command, Error, QueryDesignTarget, Response, request};
use crate::tests::stored::opened;
use std::{fs, sync::Arc};
use tablecraft_expressions::EvalError;
use tablecraft_query::QueryError;
use tablecraft_testkit::fixtures::access::mutation_fixture;

#[test]
fn modifiers_roundtrip_through_services_and_execute_with_percentages_and_ties() {
    let before =
        mutation_fixture::with_rows_and_sort_order(&[(1, 10), (2, 20), (3, 20)], [9, 4, 0, 0]);
    let (_directory, path, worker, revision) = opened(&before);
    for (sql, expected) in [
        (
            "SELECT TOP 1 Score FROM Items ORDER BY Score DESC",
            vec![vec!["20"], vec!["20"]],
        ),
        (
            "SELECT DISTINCT TOP 1 Score FROM Items ORDER BY Score DESC",
            vec![vec!["20"]],
        ),
        (
            "SELECT TOP 50 PERCENT Id FROM Items ORDER BY Id",
            vec![vec!["1"], vec!["2"]],
        ),
    ] {
        let Response::QueryDesignBuilt { built, .. } = request(
            &worker,
            Command::ImportQueryDesign {
                target: QueryDesignTarget {
                    document_revision: revision,
                },
                sql: sql.into(),
            },
        )
        .unwrap() else {
            panic!("real import service");
        };
        let imported_sql = built.sql;
        let Response::QueryDesignBuilt { built, .. } = request(
            &worker,
            Command::BuildQueryDesign {
                target: QueryDesignTarget {
                    document_revision: revision,
                },
                draft: Arc::new(built.draft),
            },
        )
        .unwrap() else {
            panic!("real Build service");
        };
        assert_eq!(built.sql, imported_sql);
        let Response::Data { rows, .. } = request(
            &worker,
            Command::Query {
                options: Default::default(),
                sql: built.sql,
            },
        )
        .unwrap() else {
            panic!("explicit Run service");
        };
        let actual: Vec<_> = rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| cell.text.as_str())
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(actual, expected, "{sql}");
    }
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(
        std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .all(|entry| entry.unwrap().path() == path)
    );
}

#[test]
fn top_keeps_later_projection_errors_and_the_source_unchanged() {
    let before =
        mutation_fixture::with_rows_and_sort_order(&[(1, 10), (2, 20), (3, 20)], [9, 4, 0, 0]);
    let (_directory, path, worker, revision) = opened(&before);
    let Response::QueryDesignBuilt { built, .. } = request(
        &worker,
        Command::ImportQueryDesign {
            target: QueryDesignTarget {
                document_revision: revision,
            },
            sql: "SELECT TOP 1 Id,1/(Id-3) AS Broken FROM Items ORDER BY Id".into(),
        },
    )
    .unwrap() else {
        panic!("metadata import must not evaluate expression");
    };
    assert!(matches!(
        request(
            &worker,
            Command::Query {
                options: Default::default(),
                sql: built.sql
            }
        ),
        Err(Error::Query(QueryError::Evaluation(
            EvalError::DivisionByZero
        )))
    ));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(
        std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .all(|entry| entry.unwrap().path() == path)
    );
}
