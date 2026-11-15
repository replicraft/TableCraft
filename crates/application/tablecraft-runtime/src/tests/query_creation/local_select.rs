//! Real Local SELECT review, consuming actor and complete guarded publication.
use super::{CountedClock, captured_at};
use crate::tests::{request, terminal};
use crate::{
    Command, QueryCreationOrigin, QueryCreationStorageChange, QueryCreationTarget, Response,
    SaveFailureKind, SaveOutcome, SaveQueryChange, SaveWorker, SavedQueryTarget, Worker,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tablecraft_testkit::fixtures::access::saved_queries::creation::local_select as raw;

fn projections(wildcard: bool) -> &'static [raw::Projection<'static>] {
    if wildcard {
        &[raw::Projection {
            expression: "[Items].*",
            alias: None,
        }]
    } else {
        &[
            raw::Projection {
                expression: "[Score]",
                alias: Some("Amount"),
            },
            raw::Projection {
                expression: "[Id]",
                alias: None,
            },
        ]
    }
}

fn source(case: raw::Case, wildcard: bool) -> raw::Source {
    raw::source(
        case,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            projections: projections(wildcard),
            captured_at: captured_at(),
        },
    )
}

#[test]
fn authored_direct_fields_and_initialized_dynamic_wildcard_save_and_run_actual_local_data() {
    for (case, wildcard, expected_rows) in [
        (
            raw::Case::Ordinary,
            false,
            vec![vec!["10", "1"], vec!["20", "2"], vec!["30", "3"]],
        ),
        (raw::Case::MissingStorage, true, vec![vec!["1", "10"]]),
    ] {
        let source = source(case, wildcard);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("local.accdb");
        std::fs::write(&path, &source.before).unwrap();
        let clock = Arc::new(CountedClock(AtomicUsize::new(0)));
        // NO_CLONE: The injected worker and observer retain the same real clock
        // to detect reads during save, ACK, guarded reopen and explicit Run.
        let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock));
        // NO_CLONE: The open command owns a path while the observer retains its
        // independent full-image and durable-namespace verification path.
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
            panic!("actual local source must open");
        };
        let sql = Arc::new(
            if wildcard {
                "SELECT Items.* FROM Items"
            } else {
                "SELECT Score AS Amount, Id FROM Items"
            }
            .into(),
        );
        let pointer = Arc::as_ptr(&sql);
        let Response::QueryCreationReviewed { review, capability } = request(
            &worker,
            Command::ReviewQueryCreation {
                target: QueryCreationTarget {
                    document_revision,
                    draft_revision: 17,
                    source: None,
                },
                sql,
                destination: "Created".into(),
            },
        )
        .unwrap() else {
            panic!("real local creation review");
        };
        assert_eq!(review.id, capability.id());
        assert_eq!(review.native_id, source.native_query_id);
        assert_eq!(review.captured_at, captured_at());
        let QueryCreationOrigin::Draft {
            sql,
            draft_revision,
            source: origin,
        } = review.origin
        else {
            panic!("authored local SQL stays authored");
        };
        assert_eq!(Arc::as_ptr(&sql), pointer);
        assert_eq!(draft_revision, 17);
        assert!(origin.is_none());
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read(&path).unwrap(), source.before);
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);

        let witness = capability.reopen_witness();
        if wildcard {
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
            .start_query_creation(capability, directory.path().join("local.tcj"))
            .unwrap();
        let SaveOutcome::Saved { receipt } = terminal(&saves).outcome else {
            panic!("actual local creation save");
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
            panic!("actual full-image guarded reopen");
        };
        assert_ne!(fresh, document_revision);
        let created = queries
            .into_iter()
            .find(|query| query.name == "Created")
            .unwrap();
        let Response::Data { rows, .. } = request(
            &worker,
            Command::RunSavedQuery {
                target: SavedQueryTarget {
                    document_revision: fresh,
                    object_id: created.object_id,
                    name: created.name,
                },
                options: Default::default(),
                parameters: Vec::new(),
            },
        )
        .unwrap() else {
            panic!("explicit actual local Saved Run");
        };
        assert_eq!(rows.len(), expected_rows.len());
        for (actual, expected) in rows.iter().zip(expected_rows) {
            assert_eq!(actual.len(), expected.len());
            for (cell, expected) in actual.iter().zip(expected) {
                assert_eq!(cell.text, expected);
            }
        }
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        assert_eq!(std::fs::read(&path).unwrap(), source.expected);

        // Copy the actual newly stored local model, not a re-parsed rendering or
        // stale authored draft. The independent raw oracle appends its own rows.
        let copied_id = source.native_query_id.checked_add(1).unwrap();
        let copied_after = raw::after(
            &source.expected,
            copied_id,
            raw::Request {
                destination: "Copied",
                table: "Items",
                source_alias: None,
                projections: projections(wildcard),
                captured_at: captured_at(),
            },
        );
        let Response::QueryCreationReviewed { review, capability } = request(
            &worker,
            Command::ReviewStoredQueryCopy {
                target: SavedQueryTarget {
                    document_revision: fresh,
                    object_id: created.object_id,
                    name: "Created".into(),
                },
                destination: "Copied".into(),
            },
        )
        .unwrap() else {
            panic!("real stored local copy review");
        };
        let QueryCreationOrigin::Saved(origin) = review.origin else {
            panic!("stored copy must keep its actual source owner");
        };
        assert_eq!(origin.object_id, created.object_id);
        assert_eq!(origin.name, "Created");
        assert_eq!(review.native_id, copied_id);
        assert_eq!(clock.0.load(Ordering::SeqCst), 2);
        let witness = capability.reopen_witness();
        assert_eq!(
            witness.storage_change(),
            QueryCreationStorageChange::Existing
        );
        let id = saves
            .start_query_creation(capability, directory.path().join("copy.tcj"))
            .unwrap();
        let SaveOutcome::Saved { receipt } = terminal(&saves).outcome else {
            panic!("actual stored local copy save");
        };
        assert_eq!(receipt.query_change, Some(SaveQueryChange::Created));
        assert_eq!(std::fs::read(&path).unwrap(), copied_after);
        assert!(saves.acknowledge(id));
        let Response::Opened {
            document_revision: copied_revision,
            queries,
            ..
        } = request(&worker, Command::OpenQueryCreated { witness }).unwrap()
        else {
            panic!("actual stored-copy guarded reopen");
        };
        for name in ["Created", "Copied"] {
            let query = queries.iter().find(|query| query.name == name).unwrap();
            // NO_CLONE: Each run owns its selected source name while the actual
            // fresh catalog stays available for the other protected definition.
            let target = SavedQueryTarget {
                document_revision: copied_revision,
                object_id: query.object_id,
                name: query.name.clone(),
            };
            let Response::Data {
                rows: copied_rows, ..
            } = request(
                &worker,
                Command::RunSavedQuery {
                    target,
                    options: Default::default(),
                    parameters: Vec::new(),
                },
            )
            .unwrap()
            else {
                panic!("explicit stored original/copy Run");
            };
            assert_eq!(copied_rows.len(), rows.len());
            for (actual, expected) in copied_rows.iter().zip(&rows) {
                assert_eq!(actual.len(), expected.len());
                for (actual, expected) in actual.iter().zip(expected) {
                    assert_eq!(actual.text, expected.text);
                }
            }
        }
        assert_eq!(clock.0.load(Ordering::SeqCst), 2);
        assert_eq!(std::fs::read(path).unwrap(), copied_after);
    }
}

#[test]
fn stale_local_source_keeps_the_real_actor_until_release_without_namespace_or_retry() {
    let source = source(raw::Case::Ordinary, false);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("local.accdb");
    std::fs::write(&path, &source.before).unwrap();
    let clock = Arc::new(CountedClock(AtomicUsize::new(0)));
    // NO_CLONE: Retain an observer independently of the worker's clock owner.
    let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock));
    // NO_CLONE: The read command owns its path while the observer retains access
    // to the real disk source that changes after nominal review.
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
        panic!("real local source");
    };
    let Response::QueryCreationReviewed { capability, .. } = request(
        &worker,
        Command::ReviewQueryCreation {
            target: QueryCreationTarget {
                document_revision,
                draft_revision: 3,
                source: None,
            },
            sql: Arc::new("SELECT Score AS Amount, Id FROM Items".into()),
            destination: "Created".into(),
        },
    )
    .unwrap() else {
        panic!("real local review");
    };
    std::fs::write(&path, &source.expected).unwrap();
    let bundle = directory.path().join("local.tcj");
    let saves = SaveWorker::new(|| {});
    // NO_CLONE: The consuming actor owns its namespace path while the observer
    // independently checks that stale-source refusal created no durable bundle.
    let id = saves
        .start_query_creation(capability, bundle.clone())
        .unwrap();
    let report = terminal(&saves);
    assert!(
        matches!(report.outcome, SaveOutcome::Failed(failure)
        if failure.kind == SaveFailureKind::SourceChanged && failure.can_release && !failure.can_recover),
        "{report:?}"
    );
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
    assert_eq!(std::fs::read(path).unwrap(), source.expected);
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);
}
