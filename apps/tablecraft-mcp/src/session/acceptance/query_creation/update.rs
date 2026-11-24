//! Existing MCP handles consume real UPDATE creation without action execution.
use super::date;
use crate::session::{
    Session,
    tests::{acknowledge, save, terminal},
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::{Worker, journal_path};
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{local_select::Case, update as raw},
    support::expressions::clock::CountingClock,
};

const SQL: &str = "PARAMETERS Floor LONG; UPDATE Items SET Score=Score+7 WHERE Id>=Floor";
const PARAMETERS: [raw::Parameter<'static>; 1] = [raw::Parameter {
    name: "Floor",
    native_type: 4,
    length: None,
}];
const ASSIGNMENTS: [raw::Assignment<'static>; 1] = [raw::Assignment {
    target: "[Score]",
    expression: "([Score] + 7)",
}];

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn body(destination: &str, captured_at: LegacyDateTime) -> raw::Request<'_> {
    raw::Request {
        destination,
        table: "Items",
        source_alias: None,
        parameters: &PARAMETERS,
        assignments: &ASSIGNMENTS,
        selection: Some("([Id] >= [Floor])"),
        captured_at,
    }
}

fn opened(before: &[u8]) -> (tempfile::TempDir, PathBuf, Session, Arc<CountingClock>) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("update.accdb");
    std::fs::write(&path, before).unwrap();
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let clock = Arc::new(CountingClock::new(reading));
    // The real service's clock dependency is installed before any document,
    // review, actor or native resource exists. No response/capability is injected.
    let mut session = Session::new().unwrap();
    // NO_CLONE: The real worker and independent observer share one actual provider.
    let provider = Arc::clone(&clock);
    session.worker = Worker::with_query_clock(|| {}, provider);
    session
        .execute("open_database", json!({ "path": path }))
        .unwrap();
    assert_eq!(clock.calls(), 0);
    (directory, path, session, clock)
}

fn authored(session: &mut Session) -> Value {
    session
        .execute(
            "review_query_creation",
            json!({
                "document_revision": session.revision.unwrap(),
                "draft_revision": 71,
                "sql": SQL,
                "destination": "CreatedUpdate",
            }),
        )
        .unwrap()
}

fn unchanged(path: &Path, expected: &[u8]) {
    assert!(
        std::fs::read(path).unwrap() == expected,
        "independent full native image"
    );
    assert!(!journal_path(path).exists());
}

fn saved_arguments(session: &Session, name: &str) -> Value {
    let query = session.catalog["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|query| query["name"] == name)
        .unwrap();
    json!({
        "document_revision": session.revision.unwrap(),
        "object_id": query["object_id"],
        "name": name,
    })
}

#[test]
fn actual_session_update_creation_and_stored_copy_keep_clock_and_native_owners() {
    for kind in [Case::Ordinary, Case::MissingStorage] {
        let source = raw::source(kind, body("CreatedUpdate", at()));
        let (_directory, path, mut session, clock) = opened(&source.before);
        let revision = session.revision.unwrap();
        let review = authored(&mut session);
        assert_eq!(review["origin"]["kind"], "authored");
        assert_eq!(review["origin"]["draft_revision"], 71);
        assert_eq!(review["native_id"], source.native_query_id);
        assert_eq!(date(&review), at());
        assert_eq!(clock.calls(), 1);
        assert!(session.query.is_none());
        unchanged(&path, &source.before);
        let id = save(&mut session, "apply_query_creation", review);
        unchanged(&path, &source.expected);
        let report = terminal(&mut session, id);
        let receipt = &report["outcome"]["receipt"];
        assert_eq!(receipt["query_change"], "Created");
        assert!(receipt["matched_rows"].is_null());
        assert!(receipt["changed_rows"].is_null());
        acknowledge(&mut session, id, &path);
        assert!(session.revision.unwrap() > revision);
        assert_eq!(clock.calls(), 1);
        let args = saved_arguments(&session, "CreatedUpdate");
        let inspected = session.execute("inspect_query_sql", args.clone()).unwrap();
        assert!(
            inspected["sql"]
                .as_str()
                .unwrap()
                .contains("UPDATE [Items]")
        );
        assert_eq!(inspected["eligibility"], "QualifiedDefinition");
        assert!(session.execute("run_saved_query", args).is_err());
        assert!(session.active_save.is_none());
        assert_eq!(clock.calls(), 1);
        unchanged(&path, &source.expected);

        let mut args = saved_arguments(&session, "CreatedUpdate");
        args.as_object_mut()
            .unwrap()
            .insert("destination".into(), json!("CopiedUpdate"));
        let review = session.execute("review_stored_query_copy", args).unwrap();
        assert_eq!(review["origin"]["kind"], "stored");
        assert_eq!(review["origin"]["name"], "CreatedUpdate");
        assert_eq!(date(&review), at());
        assert_eq!(clock.calls(), 2);
        let expected = raw::after(
            &source.expected,
            source.native_query_id + 1,
            body("CopiedUpdate", at()),
        );
        let id = save(&mut session, "apply_query_creation", review);
        acknowledge(&mut session, id, &path);
        assert_eq!(clock.calls(), 2);
        let args = saved_arguments(&session, "CopiedUpdate");
        assert!(session.execute("inspect_query_sql", args.clone()).is_ok());
        assert!(session.execute("run_saved_query", args).is_err());
        assert_eq!(clock.calls(), 2);
        unchanged(&path, &expected);
    }
}

#[test]
fn actual_update_source_change_retains_actor_until_explicit_release_and_ack() {
    let source = raw::source(Case::Ordinary, body("CreatedUpdate", at()));
    let (_directory, path, mut session, clock) = opened(&source.before);
    let review = authored(&mut session);
    let mut foreign = source.before;
    *foreign.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &foreign).unwrap();
    let started = session
        .execute(
            "apply_query_creation",
            json!({
                "review_id": review["review_id"],
            }),
        )
        .unwrap();
    let id = started["save_id"].as_u64().unwrap();
    let report = terminal(&mut session, id);
    assert_eq!(report["outcome"]["reason"], "SourceChanged");
    assert_eq!(report["outcome"]["can_release"], true);
    assert_eq!(report["outcome"]["can_recover"], false);
    assert!(
        session
            .execute("acknowledge_save", json!({ "save_id": id }))
            .is_err()
    );
    assert!(
        session
            .execute("recover_save", json!({ "save_id": id }))
            .is_err()
    );
    assert!(session.active_save.is_some());
    assert!(std::fs::read(&path).unwrap() == foreign);
    let released = session
        .execute("release_save", json!({ "save_id": id }))
        .unwrap();
    let release = released["save_id"].as_u64().unwrap();
    assert_eq!(
        terminal(&mut session, release)["outcome"]["kind"],
        "released"
    );
    let acknowledged = session
        .execute("acknowledge_save", json!({ "save_id": release }))
        .unwrap();
    assert_eq!(acknowledged["reopened"], false);
    assert!(session.active_save.is_none());
    assert_eq!(clock.calls(), 1);
    unchanged(&path, &foreign);
}

#[test]
fn acknowledged_update_reopen_failure_retains_the_same_witness_for_readonly_retry() {
    let source = raw::source(Case::MissingStorage, body("CreatedUpdate", at()));
    let (_directory, path, mut session, clock) = opened(&source.before);
    let original_revision = session.revision;
    let review = authored(&mut session);
    let id = save(&mut session, "apply_query_creation", review);
    let mut foreign = source.expected.clone();
    *foreign.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &foreign).unwrap();
    assert!(
        session
            .execute("acknowledge_save", json!({ "save_id": id }))
            .is_err()
    );
    assert!(session.active_save.as_ref().unwrap().acknowledged);
    assert!(!session.saves.is_busy());
    assert_eq!(session.revision, original_revision);
    assert_eq!(clock.calls(), 1);
    assert!(std::fs::read(&path).unwrap() == foreign);
    assert!(
        session
            .execute("apply_query_creation", json!({ "review_id": 1 }))
            .is_err()
    );
    // Explicit external restoration is test setup. The retained retry performs
    // only its real guarded read, with no native write or original replay.
    std::fs::write(&path, &source.expected).unwrap();
    acknowledge(&mut session, id, &path);
    let args = saved_arguments(&session, "CreatedUpdate");
    assert!(session.execute("inspect_query_sql", args).is_ok());
    assert_eq!(clock.calls(), 1);
    unchanged(&path, &source.expected);
}
