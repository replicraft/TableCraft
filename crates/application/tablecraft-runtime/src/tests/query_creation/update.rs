//! Real UPDATE QueryDef creation does not execute assignments or bind action inputs.
use super::{CountedClock, captured_at};
use crate::tests::{open, request, terminal};
use crate::{
    Command, Error, QueryCreatedBodyKind, QueryCreatedReopen, QueryCreationOrigin,
    QueryCreationTarget, QuerySqlEligibility, Response, SaveFailureKind, SaveOutcome,
    SaveQueryChange, SaveWorker, SavedQueryTarget, Worker,
};
use std::{
    io::Cursor,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
use tablecraft_access::{NativeSavedReadError, SavedReadError};
use tablecraft_ace::{EncryptionRewrite, rewrite_encryption};
use tablecraft_sql::{ParseLimits, parse_query, query::Statement};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, update as raw,
};

const SQL: &str = "PARAMETERS Floor INTEGER; UPDATE Items AS p SET \
    p.Score=NeverRunMe(Floor), Table2.Id=NULL WHERE p.Id>=Floor";
const PARAMETERS: [raw::Parameter<'static>; 1] = [raw::Parameter {
    name: "Floor",
    native_type: 4,
    length: None,
}];
const ASSIGNMENTS: [raw::Assignment<'static>; 2] = [
    raw::Assignment {
        target: "[p].[Score]",
        expression: "NeverRunMe([Floor])",
    },
    raw::Assignment {
        target: "[Table2].[Id]",
        expression: "NULL",
    },
];

fn raw_request(destination: &str) -> raw::Request<'_> {
    raw::Request {
        destination,
        table: "Items",
        source_alias: Some("p"),
        parameters: &PARAMETERS,
        assignments: &ASSIGNMENTS,
        selection: Some("([p].[Id] >= [Floor])"),
        captured_at: captured_at(),
    }
}

fn worker() -> (Worker, Arc<CountedClock>) {
    let clock = Arc::new(CountedClock(AtomicUsize::new(0)));
    // NO_CLONE: The observer and actual worker retain the same injected provider
    // across review, save, guarded read, inspection and refused retrieval.
    let provider = Arc::clone(&clock);
    (Worker::with_query_clock(|| {}, provider), clock)
}

fn opened(worker: &Worker, path: &Path) -> (u64, Vec<crate::SavedQuery>) {
    let Response::Opened {
        document_revision,
        queries,
        ..
    } = request(worker, open(path, "")).unwrap()
    else {
        panic!("real native catalog");
    };
    (document_revision, queries)
}

fn save(
    saves: &SaveWorker,
    capability: crate::ReviewedQueryCreation,
    bundle: &Path,
    path: &Path,
    expected: &[u8],
) -> Arc<QueryCreatedReopen> {
    let witness = capability.reopen_witness();
    assert_eq!(witness.body_kind(), QueryCreatedBodyKind::Update);
    let id = saves
        .start_query_creation(capability, bundle.into())
        .unwrap();
    let report = terminal(saves);
    let SaveOutcome::Saved { receipt } = report.outcome else {
        panic!("real UPDATE creation: {report:?}");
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
    assert!(
        std::fs::read(path).unwrap() == expected,
        "complete independent AFTER"
    );
    assert!(saves.acknowledge(id));
    assert!(saves.poll().is_none());
    assert!(!bundle.exists());
    witness
}

fn created(worker: &Worker, witness: Arc<QueryCreatedReopen>) -> SavedQueryTarget {
    let name = witness.query_name().to_string();
    let Response::Opened {
        document_revision,
        queries,
        ..
    } = request(worker, Command::OpenQueryCreated { witness }).unwrap()
    else {
        panic!("guarded actual UPDATE body publication");
    };
    let query = queries
        .into_iter()
        .find(|query| query.name == name)
        .unwrap();
    SavedQueryTarget {
        document_revision,
        object_id: query.object_id,
        name: query.name,
    }
}

#[test]
fn authored_update_and_actual_stored_copy_preserve_full_images_without_action_execution() {
    for kind in [Case::Ordinary, Case::MissingStorage] {
        let source = raw::source(kind, raw_request("CreatedUpdate"));
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("update.accdb");
        std::fs::write(&path, &source.before).unwrap();
        let (worker, clock) = worker();
        let (revision, queries) = opened(&worker, &path);
        let source_target = queries
            .into_iter()
            .find(|query| query.name == "Saved")
            .map(|query| SavedQueryTarget {
                document_revision: revision,
                object_id: query.object_id,
                name: query.name,
            });
        let sql = Arc::new(SQL.to_string());
        let pointer = Arc::as_ptr(&sql);
        let Response::QueryCreationReviewed { review, capability } = request(
            &worker,
            Command::ReviewQueryCreation {
                target: QueryCreationTarget {
                    document_revision: revision,
                    draft_revision: 41,
                    source: source_target,
                },
                sql,
                destination: "CreatedUpdate".into(),
            },
        )
        .unwrap() else {
            panic!("actual UPDATE review");
        };
        assert_eq!(review.body_kind, QueryCreatedBodyKind::Update);
        assert_eq!(review.native_id, source.native_query_id);
        assert_eq!(review.captured_at, captured_at());
        let QueryCreationOrigin::Draft {
            sql,
            draft_revision,
            source: origin,
        } = review.origin
        else {
            panic!("authored source");
        };
        assert_eq!(Arc::as_ptr(&sql), pointer);
        assert_eq!(sql.as_str(), SQL);
        assert_eq!(draft_revision, 41);
        if matches!(kind, Case::Ordinary) {
            assert_eq!(origin.unwrap().name, "Saved");
        }
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        assert!(std::fs::read(&path).unwrap() == source.before);
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
        let saves = SaveWorker::new(|| {});
        let witness = save(
            &saves,
            capability,
            &directory.path().join("created.tcj"),
            &path,
            &source.expected,
        );
        let target = created(&worker, witness);
        let Response::QuerySqlDraft { draft } = request(
            &worker,
            Command::InspectQuerySqlDraft {
                target: target.clone(),
            },
        )
        .unwrap() else {
            panic!("actual UPDATE SQL View");
        };
        assert_eq!(draft.eligibility, QuerySqlEligibility::Unavailable);
        let actual = parse_query(&draft.sql.unwrap(), ParseLimits::default()).unwrap();
        let authored = parse_query(SQL, ParseLimits::default()).unwrap();
        assert_eq!(actual.query().statement, authored.query().statement);
        assert!(matches!(actual.query().statement, Statement::Update(_)));
        assert!(matches!(
            request(
                &worker,
                Command::RunSavedQuery {
                    target: target.clone(),
                    parameters: Vec::new(),
                    options: Default::default()
                }
            ),
            Err(Error::Saved(NativeSavedReadError::Reconstruction(
                SavedReadError::Unsupported
            )))
        ));
        assert_eq!(clock.0.load(Ordering::SeqCst), 1);
        assert!(std::fs::read(&path).unwrap() == source.expected);

        let expected_copy = raw::after(
            &source.expected,
            source.native_query_id + 1,
            raw_request("CopiedUpdate"),
        );
        let Response::QueryCreationReviewed { review, capability } = request(
            &worker,
            Command::ReviewStoredQueryCopy {
                target,
                destination: "CopiedUpdate".into(),
            },
        )
        .unwrap() else {
            panic!("actual stored UPDATE copy");
        };
        assert_eq!(review.body_kind, QueryCreatedBodyKind::Update);
        assert!(matches!(review.origin, QueryCreationOrigin::Saved(_)));
        assert_eq!(review.native_id, source.native_query_id + 1);
        assert_eq!(clock.0.load(Ordering::SeqCst), 2);
        let witness = save(
            &saves,
            capability,
            &directory.path().join("copy.tcj"),
            &path,
            &expected_copy,
        );
        assert_eq!(created(&worker, witness).name, "CopiedUpdate");
        assert_eq!(clock.0.load(Ordering::SeqCst), 2);
        assert!(std::fs::read(&path).unwrap() == expected_copy);
    }
}

#[test]
fn stale_and_authenticated_readonly_sources_refuse_before_sql_or_clock() {
    let before = raw::before(Case::Ordinary);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("plain.accdb");
    std::fs::write(&path, &before).unwrap();
    let (worker, clock) = worker();
    let (revision, _) = opened(&worker, &path);
    assert!(matches!(
        request(
            &worker,
            Command::ReviewQueryCreation {
                target: QueryCreationTarget {
                    document_revision: revision + 1,
                    draft_revision: 1,
                    source: None
                },
                sql: Arc::new("UPDATE (".into()),
                destination: "CreatedUpdate".into(),
            }
        ),
        Err(Error::StaleDocument)
    ));
    let encrypted = rewrite_encryption(
        &mut Cursor::new(&before),
        EncryptionRewrite::Add {
            password: None,
            new_password: "test-only credential",
        },
        &mut crate::controls::budget(),
        &|| false,
    )
    .unwrap();
    let encrypted_path = directory.path().join("read-only.accdb");
    std::fs::write(&encrypted_path, encrypted.as_bytes()).unwrap();
    let Response::Opened {
        document_revision, ..
    } = request(&worker, open(&encrypted_path, "test-only credential")).unwrap()
    else {
        panic!("authenticated native source");
    };
    assert!(matches!(
        request(
            &worker,
            Command::ReviewQueryCreation {
                target: QueryCreationTarget {
                    document_revision,
                    draft_revision: 1,
                    source: None
                },
                sql: Arc::new("UPDATE (".into()),
                destination: "CreatedUpdate".into(),
            }
        ),
        Err(Error::Edit(crate::EditError::ReadOnlySource))
    ));
    assert_eq!(clock.0.load(Ordering::SeqCst), 0);
    assert!(std::fs::read(path).unwrap() == before);
    assert!(std::fs::read(encrypted_path).unwrap() == encrypted.as_bytes());
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 2);
}

#[test]
fn changed_update_source_retains_the_actual_actor_until_release_without_creating_query() {
    let case = raw::source(Case::Ordinary, raw_request("CreatedUpdate"));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("queries.accdb");
    std::fs::write(&path, &case.before).unwrap();
    let clock = Arc::new(CountedClock(AtomicUsize::new(0)));
    // NO_CLONE: Worker and observer retain the same real provider so source-race
    // handling and explicit resource release cannot silently resample metadata.
    let worker = Worker::with_query_clock(|| {}, clock.clone());
    // NO_CLONE: The command owns the open path while the observer retains its
    // independent filesystem precondition and full-image oracle.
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
        panic!("expected source catalog");
    };
    let saved = queries
        .into_iter()
        .find(|query| query.name == "Saved")
        .unwrap();
    let Response::QueryCreationReviewed { review, capability } = request(
        &worker,
        Command::ReviewQueryCreation {
            target: QueryCreationTarget {
                document_revision,
                draft_revision: 17,
                source: Some(SavedQueryTarget {
                    document_revision,
                    object_id: saved.object_id,
                    name: saved.name,
                }),
            },
            sql: Arc::new(SQL.into()),
            destination: "CreatedUpdate".into(),
        },
    )
    .unwrap() else {
        panic!("expected authored saved-editor review");
    };
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);
    let QueryCreationOrigin::Draft {
        draft_revision,
        sql,
        source,
    } = review.origin
    else {
        panic!("dirty authored SQL must not become a stored-copy request");
    };
    assert_eq!(draft_revision, 17);
    assert_eq!(sql.as_str(), SQL);
    assert_eq!(source.as_ref().unwrap().name, "Saved");

    let mut changed = case.before;
    *changed.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &changed).unwrap();
    let bundle = directory.path().join("creation.tcj");
    let saves = SaveWorker::new(|| {});
    // NO_CLONE: The actor owns its namespace path while the test independently
    // verifies that failure/release or successful ACK retires that exact bundle.
    let id = saves
        .start_query_creation(capability, bundle.clone())
        .unwrap();
    let report = terminal(&saves);
    assert_eq!(report.id, id);
    assert!(
        matches!(report.outcome, SaveOutcome::Failed(failure)
            if failure.kind == SaveFailureKind::SourceChanged && failure.can_release && !failure.can_recover),
        "unexpected source-change report: {report:?}"
    );
    assert_eq!(saves.poll(), Some(report));
    assert!(!saves.acknowledge(id));
    assert!(saves.recover(id).is_err());
    assert!(!bundle.exists());
    assert!(std::fs::read(&path).unwrap() == changed);

    let release = saves.release(id).unwrap();
    assert!(matches!(
        terminal(&saves).outcome,
        SaveOutcome::Released {
            current_outcome: None,
            last_completed: None,
        }
    ));
    assert!(saves.acknowledge(release));
    assert!(saves.poll().is_none());
    assert!(std::fs::read(path).unwrap() == changed);
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);
    assert_eq!(sql.as_str(), SQL);
    assert_eq!(source.unwrap().name, "Saved");
}

#[test]
fn update_witness_refuses_foreign_after_and_readonly_retry_never_replays_the_save() {
    let case = raw::source(Case::MissingStorage, raw_request("CreatedUpdate"));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("queries.accdb");
    std::fs::write(&path, &case.before).unwrap();
    let clock = Arc::new(CountedClock(AtomicUsize::new(0)));
    // NO_CLONE: The observer and actual worker independently retain the same
    // counted provider across review, save and both guarded read attempts.
    let worker = Worker::with_query_clock(|| {}, clock.clone());
    // NO_CLONE: Open owns its path; the test retains filesystem access to model
    // a real external change after the actual actor's completed save.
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
        panic!("expected source catalog");
    };
    let Response::QueryCreationReviewed { capability, .. } = request(
        &worker,
        Command::ReviewQueryCreation {
            target: QueryCreationTarget {
                document_revision,
                draft_revision: 21,
                source: None,
            },
            sql: Arc::new(SQL.into()),
            destination: "CreatedUpdate".into(),
        },
    )
    .unwrap() else {
        panic!("expected creation review");
    };
    let witness = capability.reopen_witness();
    let saves = SaveWorker::new(|| {});
    let bundle = directory.path().join("creation.tcj");
    // NO_CLONE: The actor owns its namespace path while the test independently
    // verifies that failure/release or successful ACK retires that exact bundle.
    let id = saves
        .start_query_creation(capability, bundle.clone())
        .unwrap();
    let report = terminal(&saves);
    assert!(
        report
            .outcome
            .query_creation_reopen_facts()
            .unwrap()
            .replacement
    );
    assert!(std::fs::read(&path).unwrap() == case.expected);
    assert!(saves.acknowledge(id));
    assert!(!bundle.exists());

    // NO_CLONE: The external writer owns a distinct mutation while the raw
    // AFTER remains the immutable oracle used to restore and verify read retry.
    let mut foreign = case.expected.clone();
    *foreign.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &foreign).unwrap();
    // NO_CLONE: Failed publication consumes its command reference while the
    // caller retains the same immutable witness for an explicit read-only retry.
    assert!(matches!(
        request(
            &worker,
            Command::OpenQueryCreated {
                witness: Arc::clone(&witness)
            }
        ),
        Err(Error::QueryCreatedSourceChanged)
    ));
    assert!(std::fs::read(&path).unwrap() == foreign);
    assert!(saves.poll().is_none());
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);

    // Model an explicit external restoration for this test. Production retry
    // receives only the immutable read witness and never repairs/replays bytes.
    std::fs::write(&path, &case.expected).unwrap();
    let Response::Opened {
        document_revision: fresh,
        queries,
        ..
    } = request(&worker, Command::OpenQueryCreated { witness }).unwrap()
    else {
        panic!("expected explicit read-only retry");
    };
    assert!(fresh > document_revision);
    assert!(queries.iter().any(|query| query.name == "CreatedUpdate"));
    assert!(std::fs::read(path).unwrap() == case.expected);
    assert_eq!(clock.0.load(Ordering::SeqCst), 1);
    assert!(saves.poll().is_none());
    assert!(!bundle.exists());
}
