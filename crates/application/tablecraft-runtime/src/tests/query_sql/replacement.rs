//! Desired real TCQR workflows, authored separately from native/protocol oracles.
mod definition;

use super::inspect;
use crate::tests::{request, terminal};
use crate::{
    Command, Error, ParameterInput, QuerySqlEligibility, Response, SaveFailureKind, SaveOutcome,
    SaveQueryChange, SaveWorker, SavedQueryTarget, Worker,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::{
    EvalError,
    functions::dates::clock::{Clock, ClockReading},
};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement as oracle, select as raw,
};

struct ModificationClock(AtomicUsize);

impl Clock for ModificationClock {
    fn read(&self) -> Result<ClockReading, EvalError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap())
    }
}

fn date(days: f64) -> LegacyDateTime {
    LegacyDateTime::from_ole_days(days).unwrap()
}

fn declaration<'a>(projections: &'a [raw::Projection<'a>]) -> raw::Request<'a> {
    raw::Request {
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
        captured_at: date(-2.5),
    }
}

#[test]
fn real_existing_select_save_preserves_identity_and_reopens_complete_raw_after_before_run() {
    let prompt = "新".repeat(255);
    let quoted = format!("[{prompt}]");
    let parameters = [raw::Parameter {
        name: &prompt,
        native_type: 4,
        length: None,
    }];
    let original_columns = [raw::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let unicode_columns = [raw::Projection {
        expression: &quoted,
        alias: Some("Value"),
    }];
    let grouped_columns = [
        raw::Projection {
            expression: "[p].[Id]",
            alias: Some("Bucket"),
        },
        raw::Projection {
            expression: "Sum([p].[Score])",
            alias: Some("Total"),
        },
    ];
    let grouped_parameters = [raw::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let sorts = [
        raw::Sort {
            expression: "[Total]",
            direction: Some("D"),
        },
        raw::Sort {
            expression: "[Bucket]",
            direction: None,
        },
    ];
    for unicode in [false, true] {
        let proposed = if unicode {
            format!("PARAMETERS {quoted} INTEGER; SELECT {quoted} AS [Value] FROM Items WHERE Id=1")
        } else {
            String::from(concat!(
                "PARAMETERS Floor INTEGER; SELECT DISTINCT TOP 25 PERCENT ",
                "p.Id AS Bucket, Sum(p.Score) AS Total FROM Items AS p ",
                "WHERE p.Score >= Floor GROUP BY p.Id HAVING Sum(p.Score)>0 ",
                "ORDER BY Total DESC, Bucket",
            ))
        };
        let replacement = if unicode {
            raw::Request {
                parameters: &parameters,
                projections: &unicode_columns,
                selection: Some("([Id] = 1)"),
                ..declaration(&unicode_columns)
            }
        } else {
            raw::Request {
                source_alias: Some("p"),
                flags: 50,
                top: Some("25"),
                parameters: &grouped_parameters,
                projections: &grouped_columns,
                selection: Some("([p].[Score] >= [Floor])"),
                group_by: &["[p].[Id]"],
                having: Some("(Sum([p].[Score]) > 0)"),
                order_by: &sorts,
                ..declaration(&grouped_columns)
            }
        };
        let source = oracle::source(
            Case::Ordinary,
            declaration(&original_columns),
            replacement,
            date(45000.5),
        );
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("replace.accdb");
        std::fs::write(&path, &source.before).unwrap();
        let clock = Arc::new(ModificationClock(AtomicUsize::new(0)));
        // NO_CLONE: The real worker and this independent clock observer need
        // separate shared handles to prove inspection/reopen never read it.
        let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
        // NO_CLONE: Open owns its path while this test retains the same actual
        // filesystem location for full-image and no-effect observations.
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
            panic!("actual replacement source must open")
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
        let original = inspect(&worker, &target).sql.unwrap();
        assert_eq!(clock.0.load(Ordering::SeqCst), 0);
        // NO_CLONE: The submitted command owns its target while this observer
        // keeps the exact original identity to compare the issued review.
        let Response::QuerySqlReviewed { review, capability } = request(
            &worker,
            Command::ReviewQuerySql {
                target: target.clone(),
                original_sql: original,
                proposed_sql: proposed,
            },
        )
        .unwrap() else {
            panic!("full-definition replacement must issue its own plan")
        };
        assert_eq!(review.target, target);
        assert_eq!(review.native_id, source.native_query_id);
        assert!(review.changed);
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read(&path).unwrap(), source.before);
        let witness = capability.reopen_witness();
        let saves = SaveWorker::new(|| {});
        let id = saves
            .start_query_sql(capability, directory.path().join("replace.journal"))
            .unwrap();
        let SaveOutcome::Saved { receipt } = terminal(&saves).outcome else {
            panic!("actual TCQR actor must finish")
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
        let Response::Opened {
            document_revision,
            queries,
            ..
        } = request(&worker, Command::OpenQueryExpressionSaved { witness }).unwrap()
        else {
            panic!("exact full AFTER must reopen")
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
        assert_eq!(
            inspect(&worker, &fresh).eligibility,
            QuerySqlEligibility::QualifiedQueryBody
        );
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        let (name, input) = if unicode {
            (prompt.as_str(), "77")
        } else {
            ("Floor", "0")
        };
        let Response::Data { rows, .. } = request(
            &worker,
            Command::RunSavedQuery {
                target: fresh,
                parameters: vec![ParameterInput {
                    name: name.into(),
                    kind: "int32".into(),
                    text: input.into(),
                    is_null: false,
                }],
                options: Default::default(),
            },
        )
        .unwrap() else {
            panic!("Run remains separate and consumes real typed parameters")
        };
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0][0].text, if unicode { "77" } else { "3" });
        if !unicode {
            assert_eq!(rows[0][1].text, "30");
        }
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    }
}

#[test]
fn old_expression_family_does_not_read_modification_clock() {
    let before = tablecraft_testkit::fixtures::access::query_expression_edits::source();
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("expression.accdb");
    std::fs::write(&path, &before).unwrap();
    let clock = Arc::new(ModificationClock(AtomicUsize::new(0)));
    // NO_CLONE: The worker and test observe the same real provider independently.
    let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
    let Response::Opened {
        document_revision,
        queries,
        ..
    } = request(
        &worker,
        Command::Open {
            path,
            password: String::new(),
        },
    )
    .unwrap()
    else {
        panic!("old source must open")
    };
    let query = queries
        .into_iter()
        .find(|query| query.name == "Saved")
        .unwrap();
    let target = SavedQueryTarget {
        document_revision,
        object_id: query.object_id,
        name: query.name,
    };
    let original = inspect(&worker, &target).sql.unwrap();
    assert!(matches!(
        request(
            &worker,
            Command::ReviewQuerySql {
                target,
                original_sql: original,
                proposed_sql: "SELECT 43 AS Answer".into(),
            }
        ),
        Ok(Response::QuerySqlReviewed { .. })
    ));
    assert_eq!(clock.0.load(Ordering::SeqCst), 0);
}

#[test]
fn stale_select_plan_retains_actual_actor_and_full_witness_refuses_original_image() {
    let previous = [raw::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let proposed = [raw::Projection {
        expression: "([Score] + 1)",
        alias: Some("After"),
    }];
    let source = oracle::source(
        Case::Ordinary,
        declaration(&previous),
        declaration(&proposed),
        date(45000.5),
    );
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("stale.accdb");
    std::fs::write(&path, &source.before).unwrap();
    let clock = Arc::new(ModificationClock(AtomicUsize::new(0)));
    // NO_CLONE: The worker and observer share the real provider to detect any
    // inspection, failed-stage, release or guarded-reopen resampling.
    let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
    // NO_CLONE: The open command owns the path independently of the external
    // change/full-image observer at this same actual filesystem location.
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
        panic!("real replacement source")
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
    let original = inspect(&worker, &target).sql.unwrap();
    let Response::QuerySqlReviewed { capability, .. } = request(
        &worker,
        Command::ReviewQuerySql {
            target,
            original_sql: original,
            proposed_sql: "SELECT Score+1 AS [After] FROM Items".into(),
        },
    )
    .unwrap() else {
        panic!("actual full replacement review")
    };
    let witness = capability.reopen_witness();
    std::fs::write(&path, &source.expected).unwrap();
    let bundle = directory.path().join("stale.journal");
    let saves = SaveWorker::new(|| {});
    // NO_CLONE: The save actor consumes its namespace path; the observer keeps
    // that path to prove source refusal creates no durable namespace.
    let id = saves.start_query_sql(capability, bundle.clone()).unwrap();
    let SaveOutcome::Failed(failure) = terminal(&saves).outcome else {
        panic!("source revision change must refuse without another family")
    };
    assert_eq!(failure.kind, SaveFailureKind::SourceChanged);
    assert!(failure.can_release);
    assert!(!failure.can_recover);
    assert!(!saves.acknowledge(id));
    assert!(saves.recover(id).is_err());
    assert!(!bundle.exists());
    let released = saves.release(id).unwrap();
    assert!(matches!(
        terminal(&saves).outcome,
        SaveOutcome::Released {
            current_outcome: None,
            last_completed: None,
        }
    ));
    assert!(saves.acknowledge(released));
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    // Explicit external restoration occurs only after the failed save actor
    // was released and acknowledged. A read-only witness cannot publish it as
    // the accepted replacement or revive the retired capability.
    std::fs::write(&path, &source.before).unwrap();
    assert!(matches!(
        request(&worker, Command::OpenQueryExpressionSaved { witness }),
        Err(Error::QueryExpressionSourceChanged)
    ));
    assert_eq!(std::fs::read(&path).unwrap(), source.before);
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);
}

#[test]
fn same_alias_long_expression_chooses_tcqr_before_any_expression_plan() {
    let text = "x".repeat(2100);
    let expression = format!("'{text}'");
    let previous = [raw::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let proposed = [raw::Projection {
        expression: &expression,
        alias: Some("Before"),
    }];
    let source = oracle::source(
        Case::Ordinary,
        declaration(&previous),
        declaration(&proposed),
        date(45000.5),
    );
    assert!(source.expected.len() > source.before.len());
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("long-body.accdb");
    std::fs::write(&path, &source.before).unwrap();
    let clock = Arc::new(ModificationClock(AtomicUsize::new(0)));
    // NO_CLONE: The actual read worker and clock observer independently share
    // one provider; a TCQE retry or persistence clock read cannot pass unnoticed.
    let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
    // NO_CLONE: The request owns its path while this full-image observer retains
    // the actual filesystem location across review/save/ACK/reopen.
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
        panic!("actual long-body source")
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
    let original = inspect(&worker, &target).sql.unwrap();
    assert_eq!(clock.0.load(Ordering::SeqCst), 0);
    let Response::QuerySqlReviewed { capability, .. } = request(
        &worker,
        Command::ReviewQuerySql {
            target,
            original_sql: original,
            proposed_sql: format!("SELECT {expression} AS [Before] FROM Items"),
        },
    )
    .unwrap() else {
        panic!("preferred external Memo must select TCQR directly")
    };
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);
    let witness = capability.reopen_witness();
    let saves = SaveWorker::new(|| {});
    let id = saves
        .start_query_sql(capability, directory.path().join("long.journal"))
        .unwrap();
    assert!(matches!(
        terminal(&saves).outcome,
        SaveOutcome::Saved { .. }
    ));
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    assert!(saves.acknowledge(id));
    let Response::Opened {
        document_revision,
        queries,
        ..
    } = request(&worker, Command::OpenQueryExpressionSaved { witness }).unwrap()
    else {
        panic!("grown complete AFTER must reopen")
    };
    let query = queries
        .into_iter()
        .find(|query| query.name == "Target")
        .unwrap();
    let Response::Data { rows, .. } = request(
        &worker,
        Command::RunSavedQuery {
            target: SavedQueryTarget {
                document_revision,
                object_id: query.object_id,
                name: query.name,
            },
            parameters: Vec::new(),
            options: Default::default(),
        },
    )
    .unwrap() else {
        panic!("explicit saved Run")
    };
    assert_eq!(rows.len(), 3);
    for row in rows {
        assert_eq!(row[0].text, text);
    }
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
}
