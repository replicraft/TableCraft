//! Clause-bearing creation uses real review, save, guarded reopen and Saved Run.
use super::{CountedClock, captured_at};
use crate::tests::{request, terminal};
use crate::{
    Command, Error, ParameterInput, QueryCreationOrigin, QueryCreationStorageChange,
    QueryCreationTarget, Response, SaveFailureKind, SaveOutcome, SaveQueryChange, SaveWorker,
    SavedQueryTarget, Worker,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tablecraft_expressions::EvalError;
use tablecraft_query::QueryError;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, select as raw,
};

const SQL: &str = concat!(
    "PARAMETERS Floor INTEGER; ",
    "SELECT DISTINCT TOP 25 PERCENT p.Id AS Bucket, Sum(p.Score) AS Total ",
    "FROM Items AS p WHERE p.Score >= Floor GROUP BY p.Id ",
    "HAVING Sum(p.Score) > 0 ORDER BY Total DESC, Bucket",
);
const PROJECTIONS: [raw::Projection<'static>; 2] = [
    raw::Projection {
        expression: "[p].[Id]",
        alias: Some("Bucket"),
    },
    raw::Projection {
        expression: "Sum([p].[Score])",
        alias: Some("Total"),
    },
];
const PARAMETERS: [raw::Parameter<'static>; 1] = [raw::Parameter {
    name: "Floor",
    native_type: 4,
    length: None,
}];
const SORTS: [raw::Sort<'static>; 2] = [
    raw::Sort {
        expression: "[Total]",
        direction: Some("D"),
    },
    raw::Sort {
        expression: "[Bucket]",
        direction: None,
    },
];

fn raw_request(destination: &str, broken: bool) -> raw::Request<'_> {
    if broken {
        return raw::Request {
            destination,
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &[raw::Projection {
                expression: "([Score] / 0)",
                alias: Some("Broken"),
            }],
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: captured_at(),
        };
    }
    raw::Request {
        destination,
        table: "Items",
        source_alias: Some("p"),
        flags: 50,
        top: Some("25"),
        parameters: &PARAMETERS,
        projections: &PROJECTIONS,
        selection: Some("([p].[Score] >= [Floor])"),
        group_by: &["[p].[Id]"],
        having: Some("(Sum([p].[Score]) > 0)"),
        order_by: &SORTS,
        captured_at: captured_at(),
    }
}

fn inputs(broken: bool) -> Vec<ParameterInput> {
    if broken {
        return Vec::new();
    }
    vec![ParameterInput {
        name: "Floor".into(),
        kind: "int32".into(),
        text: "0".into(),
        is_null: false,
    }]
}

#[test]
fn real_select_save_copy_and_saved_run_preserve_full_images_and_clock_ownership() {
    let prompt = "新".repeat(255);
    let quoted_prompt = format!("[{prompt}]");
    let unicode_sql = format!(
        "PARAMETERS {quoted_prompt} LONG; SELECT {quoted_prompt} AS [Value] FROM Items WHERE Id=1"
    );
    let unicode_parameters = [raw::Parameter {
        name: &prompt,
        native_type: 4,
        length: None,
    }];
    let unicode_projections = [raw::Projection {
        expression: &quoted_prompt,
        alias: Some("Value"),
    }];
    assert_eq!(prompt.len(), 765);
    assert_eq!(prompt.encode_utf16().count(), 255);
    for (case, broken, unicode, expected_rows) in [
        (Case::Ordinary, false, false, vec![vec!["3", "30"]]),
        (Case::MissingStorage, false, false, vec![vec!["1", "10"]]),
        (Case::Ordinary, true, false, Vec::new()),
        (Case::Ordinary, false, true, vec![vec!["77"]]),
    ] {
        let expected = if unicode {
            raw::Request {
                destination: "Created",
                table: "Items",
                source_alias: None,
                flags: 0,
                top: None,
                parameters: &unicode_parameters,
                projections: &unicode_projections,
                selection: Some("([Id] = 1)"),
                group_by: &[],
                having: None,
                order_by: &[],
                captured_at: captured_at(),
            }
        } else {
            raw_request("Created", broken)
        };
        let source = raw::source(case, expected);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("select.accdb");
        std::fs::write(&path, &source.before).unwrap();
        let clock = Arc::new(CountedClock(AtomicUsize::new(0)));
        // NO_CLONE: The worker owns the real provider independently of this
        // observer, so save/ACK/reopen/Run cannot hide clock resampling.
        let shared_clock = Arc::clone(&clock);
        let worker = Worker::with_query_clock(|| {}, shared_clock);
        // NO_CLONE: Open consumes its path while the full-image observer retains
        // an independent path for disk and namespace checks.
        let Response::Opened {
            document_revision, ..
        } = request(
            &worker,
            Command::Open {
                path: path.clone(),
                password: String::new(),
            },
        )
        .unwrap()
        else {
            panic!("actual select source");
        };
        let sql = Arc::new(
            if unicode {
                unicode_sql.as_str()
            } else if broken {
                "SELECT Score/0 AS Broken FROM Items"
            } else {
                SQL
            }
            .into(),
        );
        let pointer = Arc::as_ptr(&sql);
        let Response::QueryCreationReviewed { review, capability } = request(
            &worker,
            Command::ReviewQueryCreation {
                target: QueryCreationTarget {
                    document_revision,
                    draft_revision: 37,
                    source: None,
                },
                sql,
                destination: "Created".into(),
            },
        )
        .unwrap() else {
            panic!("actual SELECT review");
        };
        assert_eq!(review.native_id, source.native_query_id);
        assert_eq!(review.captured_at, captured_at());
        let QueryCreationOrigin::Draft {
            sql,
            draft_revision,
            source: origin,
        } = review.origin
        else {
            panic!("authored source stays authored");
        };
        assert_eq!(Arc::as_ptr(&sql), pointer);
        assert_eq!(draft_revision, 37);
        assert!(origin.is_none());
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read(&path).unwrap(), source.before);
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);

        let witness = capability.reopen_witness();
        if matches!(case, Case::MissingStorage) {
            assert!(matches!(
                witness.storage_change(),
                QueryCreationStorageChange::Initialized { .. }
            ));
        } else {
            assert_eq!(
                witness.storage_change(),
                QueryCreationStorageChange::Existing
            );
        }
        let saves = SaveWorker::new(|| {});
        let id = saves
            .start_query_creation(capability, directory.path().join("select.tcj"))
            .unwrap();
        let SaveOutcome::Saved { receipt } = terminal(&saves).outcome else {
            panic!("real SELECT save");
        };
        assert_eq!(receipt.query_change, Some(SaveQueryChange::Created));
        assert_eq!(
            (
                receipt.schema_change,
                receipt.matched_rows,
                receipt.changed_rows
            ),
            (None, None, None)
        );
        assert_eq!(std::fs::read(&path).unwrap(), source.expected);
        assert!(saves.acknowledge(id));
        let Response::Opened {
            document_revision: fresh,
            queries,
            ..
        } = request(&worker, Command::OpenQueryCreated { witness }).unwrap()
        else {
            panic!("complete guarded publication");
        };
        assert_ne!(fresh, document_revision);
        let created = queries
            .into_iter()
            .find(|query| query.name == "Created")
            .unwrap();
        let object_id = created.object_id;
        // NO_CLONE: Run's owned parameter input crosses the worker boundary
        // while the independent raw descriptor still borrows the long prompt.
        let parameters = if unicode {
            vec![ParameterInput {
                name: prompt.to_owned(),
                kind: "int32".into(),
                text: "77".into(),
                is_null: false,
            }]
        } else {
            inputs(broken)
        };
        let result = request(
            &worker,
            Command::RunSavedQuery {
                target: SavedQueryTarget {
                    document_revision: fresh,
                    object_id,
                    name: created.name,
                },
                options: Default::default(),
                parameters,
            },
        );
        if broken {
            assert!(matches!(
                result,
                Err(Error::Query(QueryError::Evaluation(
                    EvalError::DivisionByZero
                )))
            ));
        } else {
            let Response::Data {
                rows,
                source_revision,
                ..
            } = result.unwrap()
            else {
                panic!("explicit Saved Run");
            };
            assert_eq!(
                rows.iter()
                    .map(|row| row
                        .iter()
                        .map(|cell| cell.text.as_str())
                        .collect::<Vec<_>>())
                    .collect::<Vec<_>>(),
                expected_rows
            );
            assert!(source_revision.is_none());
        }
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read(&path).unwrap(), source.expected);
        if broken || unicode {
            continue;
        }

        // This copies the real stored model with its declaration families,
        // rather than substituting old authored text or evaluating projections.
        let copied_id = source.native_query_id.checked_add(1).unwrap();
        let copied_after = raw::after(&source.expected, copied_id, raw_request("Copied", false));
        let Response::QueryCreationReviewed { review, capability } = request(
            &worker,
            Command::ReviewStoredQueryCopy {
                target: SavedQueryTarget {
                    document_revision: fresh,
                    object_id,
                    name: "Created".into(),
                },
                destination: "Copied".into(),
            },
        )
        .unwrap() else {
            panic!("actual stored SELECT copy");
        };
        assert_eq!(review.native_id, copied_id);
        assert_eq!(clock.0.load(Ordering::SeqCst), 2);
        let QueryCreationOrigin::Saved(origin) = review.origin else {
            panic!("stored identity");
        };
        assert_eq!(origin.object_id, object_id);
        let witness = capability.reopen_witness();
        assert_eq!(
            witness.storage_change(),
            QueryCreationStorageChange::Existing
        );
        let id = saves
            .start_query_creation(capability, directory.path().join("copy.tcj"))
            .unwrap();
        assert!(matches!(
            terminal(&saves).outcome,
            SaveOutcome::Saved { .. }
        ));
        assert!(saves.acknowledge(id));
        let Response::Opened {
            document_revision: copied_revision,
            queries,
            ..
        } = request(&worker, Command::OpenQueryCreated { witness }).unwrap()
        else {
            panic!("actual copied reopen");
        };
        let copied = queries
            .into_iter()
            .find(|query| query.name == "Copied")
            .unwrap();
        let Response::Data { rows, .. } = request(
            &worker,
            Command::RunSavedQuery {
                target: SavedQueryTarget {
                    document_revision: copied_revision,
                    object_id: copied.object_id,
                    name: copied.name,
                },
                options: Default::default(),
                parameters: inputs(false),
            },
        )
        .unwrap() else {
            panic!("explicit copied Saved Run");
        };
        assert_eq!(
            rows.iter()
                .map(|row| row
                    .iter()
                    .map(|cell| cell.text.as_str())
                    .collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            expected_rows
        );
        assert_eq!(std::fs::read(&path).unwrap(), copied_after);
        assert_eq!(clock.0.load(Ordering::SeqCst), 2);
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}

#[test]
fn stale_general_select_review_retains_the_real_actor_until_release_without_retry() {
    let source = raw::source(Case::Ordinary, raw_request("Created", false));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("select.accdb");
    std::fs::write(&path, &source.before).unwrap();
    let clock = Arc::new(CountedClock(AtomicUsize::new(0)));
    // NO_CLONE: The actual worker and observer retain independent handles to
    // the same provider to detect retries or resampling during release.
    let shared_clock = Arc::clone(&clock);
    let worker = Worker::with_query_clock(|| {}, shared_clock);
    // NO_CLONE: The open request owns its path while the observer retains a path
    // for independent external change and full-image checks.
    let Response::Opened {
        document_revision, ..
    } = request(
        &worker,
        Command::Open {
            path: path.clone(),
            password: String::new(),
        },
    )
    .unwrap()
    else {
        panic!("actual select source");
    };
    let Response::QueryCreationReviewed { capability, .. } = request(
        &worker,
        Command::ReviewQueryCreation {
            target: QueryCreationTarget {
                document_revision,
                draft_revision: 38,
                source: None,
            },
            sql: Arc::new(SQL.into()),
            destination: "Created".into(),
        },
    )
    .unwrap() else {
        panic!("actual general review");
    };
    std::fs::write(&path, &source.expected).unwrap();
    let bundle = directory.path().join("select.tcj");
    let saves = SaveWorker::new(|| {});
    // NO_CLONE: The consuming actor owns its namespace path while the observer
    // verifies that source refusal created no durable namespace.
    let id = saves
        .start_query_creation(capability, bundle.clone())
        .unwrap();
    let report = terminal(&saves);
    let SaveOutcome::Failed(failure) = report.outcome else {
        panic!("source must refuse");
    };
    assert_eq!(failure.kind, SaveFailureKind::SourceChanged);
    assert!(failure.can_release);
    assert!(!failure.can_recover);
    assert!(!saves.acknowledge(id));
    assert!(saves.recover(id).is_err());
    assert!(!bundle.exists());
    let release = saves.release(id).unwrap();
    assert!(matches!(
        terminal(&saves).outcome,
        SaveOutcome::Released {
            current_outcome: None,
            last_completed: None
        }
    ));
    assert!(saves.acknowledge(release));
    assert!(saves.poll().is_none());
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);
}
