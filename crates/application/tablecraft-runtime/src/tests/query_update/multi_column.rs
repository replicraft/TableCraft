//! Mixed fixed SET assignments retain one original frame and count changed rows once.
use super::{assert_image, inspect, open, opened, request, save_and_acknowledge};
use crate::{Command, Error, Response};
use tablecraft_access::editing::sql::RecoverableError;
use tablecraft_expressions::EvalError;
use tablecraft_query::{QueryError, UpdateError};
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::multi_column_updates::{
    self as raw,
    Assignment::{Keep, Set},
    Change,
};

#[test]
fn mixed_assignments_preserve_original_frames_nulls_and_differing_column_membership() {
    for (sql, changes, matched, changed) in [
        (
            "UPDATE Table1 SET Score=Score+1, Amount=IIf(ID=1,CCur(Score),Amount) WHERE Score IS NOT NULL",
            vec![
                Change {
                    root: 0,
                    score: Set(Some(18)),
                    amount: Set(Some(170_000)),
                },
                Change {
                    root: 2,
                    score: Set(Some(21)),
                    amount: Keep,
                },
            ],
            2,
            2,
        ),
        (
            "UPDATE Table1 SET Score=Nz(Score,0)+1, Amount=IIf(ID=1,CCur(Nz(Score,0)),Amount)",
            vec![
                Change {
                    root: 0,
                    score: Set(Some(18)),
                    amount: Set(Some(170_000)),
                },
                Change {
                    root: 1,
                    score: Set(Some(1)),
                    amount: Keep,
                },
                Change {
                    root: 2,
                    score: Set(Some(21)),
                    amount: Keep,
                },
            ],
            3,
            3,
        ),
        (
            "UPDATE Table1 SET Score=IIf(ID=1,NULL,Score), Amount=CCur(ID) WHERE ID IN (1,2)",
            vec![
                Change {
                    root: 0,
                    score: Set(None),
                    amount: Set(Some(10_000)),
                },
                Change {
                    root: 1,
                    score: Keep,
                    amount: Set(Some(20_000)),
                },
            ],
            2,
            2,
        ),
        (
            "UPDATE Table1 SET Score=CLng(Amount), Amount=CCur(Score) WHERE ID=1",
            vec![Change {
                root: 0,
                score: Set(Some(25)),
                amount: Set(Some(170_000)),
            }],
            1,
            1,
        ),
        (
            "UPDATE Table1 SET Score=Score, Amount=Amount WHERE ID IN (1,2)",
            Vec::new(),
            2,
            0,
        ),
    ] {
        let source = raw::source();
        let expected = raw::after(&source, &changes);
        let (_directory, path, worker, revision) = opened(&source.before);
        let (target, _) = inspect(&worker, revision, sql);
        let (stale, _) = inspect(&worker, revision, sql);
        let Response::QueryUpdateReviewed { review, capability } = request(
            &worker,
            Command::ReviewQueryUpdate {
                target,
                parameters: Vec::new(),
            },
        )
        .unwrap_or_else(|error| panic!("mixed review {sql}: {error:?}")) else {
            panic!("one consuming mixed-column review");
        };
        assert_eq!(review.table, "Table1");
        assert_eq!(
            (review.matched_rows, review.changed_rows),
            (matched, changed)
        );
        assert_image(&std::fs::read(&path).unwrap(), &source.before);
        assert!(!crate::journal_path(&path).exists());

        let receipt = save_and_acknowledge(capability, crate::journal_path(&path));
        assert_eq!(
            (receipt.matched_rows, receipt.changed_rows),
            (Some(matched), Some(changed))
        );
        assert!(receipt.schema_change.is_none());
        assert_image(&std::fs::read(&path).unwrap(), &expected);
        request(&worker, open(&path, "")).unwrap();
        assert!(matches!(
            request(
                &worker,
                Command::ReviewQueryUpdate {
                    target: stale,
                    parameters: Vec::new(),
                }
            ),
            Err(Error::StaleQuery)
        ));
        let Response::Data { rows, .. } = request(
            &worker,
            Command::Query {
                options: Default::default(),
                sql: "SELECT ID,Score,IIf(IsNull(Amount),NULL,CLng(Nz(Amount,0)*10000)) AS ScaledAmount FROM Table1 ORDER BY ID"
                    .into(),
            },
        )
        .unwrap() else {
            panic!("fresh mixed-column read after ACK and Open");
        };
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0][0].text, "1");
        assert_eq!(rows[2][0].text, "3");
        assert_image(&std::fs::read(&path).unwrap(), &expected);
    }
}

#[test]
fn late_second_row_failure_publishes_no_mixed_capability_or_namespace() {
    let source = raw::source();
    let (_directory, path, worker, revision) = opened(&source.before);
    let (target, _) = inspect(
        &worker,
        revision,
        "UPDATE Table1 SET Score=Score+1, Amount=CCur(1/(Score-20)) WHERE Score IS NOT NULL",
    );
    assert!(matches!(
        request(
            &worker,
            Command::ReviewQueryUpdate {
                target,
                parameters: Vec::new(),
            }
        ),
        Err(Error::QueryUpdate(RecoverableError::Plan(
            UpdateError::Query(QueryError::Evaluation(EvalError::DivisionByZero))
        )))
    ));
    assert_image(&std::fs::read(&path).unwrap(), &source.before);
    assert!(!crate::journal_path(&path).exists());
    let Response::Data { rows, .. } = request(
        &worker,
        Command::Query {
            options: Default::default(),
            sql: "SELECT Score FROM Table1 ORDER BY ID".into(),
        },
    )
    .unwrap() else {
        panic!("failure leaves the worker readable");
    };
    assert_eq!(rows[0][0].text, "17");
    assert_eq!(rows[2][0].text, "20");
}
