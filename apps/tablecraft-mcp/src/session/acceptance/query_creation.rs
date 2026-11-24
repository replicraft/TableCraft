//! Real MCP requests retain native capabilities, actors and exact Created witnesses.
mod delete;
mod update;
use crate::session::{
    Session,
    tests::{acknowledge, opened, save, terminal},
};
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::{Worker, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    self as raw, local_select as local,
};
use tablecraft_testkit::support::expressions::clock::CountingClock;

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn opened_with_clock(before: &[u8]) -> (tempfile::TempDir, PathBuf, Session, Arc<CountingClock>) {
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

fn date(review: &Value) -> LegacyDateTime {
    let bits = review["captured_at"]["ole_bits"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    LegacyDateTime::from_bits(bits).unwrap()
}

fn authored(session: &mut Session, sql: &str, source: Value) -> Value {
    session
        .execute(
            "review_query_creation",
            json!({
                "document_revision": session.revision.unwrap(),
                "draft_revision": 17,
                "sql": sql,
                "destination": "Created",
                "source": source,
            }),
        )
        .unwrap()
}

#[test]
fn authored_scratch_and_dirty_saved_copy_apply_tcqc1_with_exact_raw_after_and_fresh_run() {
    for saved in [false, true] {
        let source = raw::source(
            "Created",
            "Answer",
            99,
            LegacyDateTime::from_ole_days(45000.5).unwrap(),
        );
        let (_directory, path, mut session) = opened(&source.before);
        let revision = session.revision.unwrap();
        let origin = if saved {
            let query = session.catalog["queries"]
                .as_array()
                .unwrap()
                .iter()
                .find(|query| query["name"] == "Saved")
                .unwrap();
            json!({
                "object_id": query["object_id"],
                "name": "Saved",
            })
        } else {
            Value::Null
        };
        let review = authored(&mut session, "SELECT 99 AS Answer;", origin);
        assert_eq!(review["origin"]["kind"], "authored");
        assert_eq!(review["origin"]["draft_revision"], 17);
        let expected = raw::source("Created", "Answer", 99, date(&review));
        assert_eq!(std::fs::read(&path).unwrap(), expected.before);
        assert!(!journal_path(&path).exists());
        assert!(
            session
                .execute(
                    "apply_query_sql",
                    json!({
                        "review_id": review["review_id"],
                    })
                )
                .is_err()
        );
        let id = save(&mut session, "apply_query_creation", review);
        assert_eq!(std::fs::read(&path).unwrap(), expected.expected);
        acknowledge(&mut session, id, &path);
        let fresh = session.revision.unwrap();
        assert!(fresh > revision);
        for (name, value) in [("Created", "99"), ("Saved", "42")] {
            let query = session.catalog["queries"]
                .as_array()
                .unwrap()
                .iter()
                .find(|query| query["name"] == name)
                .unwrap();
            let args = json!({
                "document_revision": fresh,
                "object_id": query["object_id"],
                "name": name,
            });
            let result = session.execute("run_saved_query", args).unwrap();
            assert_eq!(result["rows"][0][0]["text"], value);
        }
        assert_eq!(std::fs::read(path).unwrap(), expected.expected);
    }
}

#[test]
fn initialized_dynamic_local_query_and_actual_stored_copy_use_full_raw_images() {
    let projections = &[local::Projection {
        expression: "[Items].*",
        alias: None,
    }];
    let source = local::source(
        local::Case::MissingStorage,
        local::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            projections,
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let (_directory, path, mut session) = opened(&source.before);
    assert!(
        !session.catalog["tables"]
            .as_array()
            .unwrap()
            .iter()
            .any(|table| table["name"] == "MSysQueries")
    );
    let review = authored(&mut session, "SELECT Items.* FROM Items", Value::Null);
    let expected = local::source(
        local::Case::MissingStorage,
        local::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            projections,
            captured_at: date(&review),
        },
    );
    let id = save(&mut session, "apply_query_creation", review);
    acknowledge(&mut session, id, &path);
    assert_eq!(std::fs::read(&path).unwrap(), expected.expected);
    assert_eq!(
        session.catalog["tables"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|table| table["name"] == "MSysQueries")
            .count(),
        1
    );
    let query = session.catalog["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|query| query["name"] == "Created")
        .unwrap();
    let review = session
        .execute(
            "review_stored_query_copy",
            json!({
                "document_revision": session.revision.unwrap(),
                "object_id": query["object_id"],
                "name": "Created",
                "destination": "Copied",
            }),
        )
        .unwrap();
    assert_eq!(review["origin"]["kind"], "stored");
    assert_eq!(review["origin"]["name"], "Created");
    let copied = local::after(
        &expected.expected,
        expected.native_query_id.checked_add(1).unwrap(),
        local::Request {
            destination: "Copied",
            table: "Items",
            source_alias: None,
            projections,
            captured_at: date(&review),
        },
    );
    let id = save(&mut session, "apply_query_creation", review);
    acknowledge(&mut session, id, &path);
    for name in ["Created", "Copied"] {
        let query = session.catalog["queries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|query| query["name"] == name)
            .unwrap();
        let result = session
            .execute(
                "run_saved_query",
                json!({
                    "document_revision": session.revision.unwrap(),
                    "object_id": query["object_id"],
                    "name": name,
                }),
            )
            .unwrap();
        assert_eq!(result["rows"][0][0]["text"], "1");
        assert_eq!(result["rows"][0][1]["text"], "10");
    }
    assert_eq!(std::fs::read(path).unwrap(), copied);
}

#[test]
fn source_changed_creation_retains_actual_actor_until_release_without_retry_or_partial_write() {
    let source = raw::source(
        "Created",
        "Answer",
        99,
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    let (_directory, path, mut session) = opened(&source.before);
    let review = authored(&mut session, "SELECT 99 AS Answer", Value::Null);
    let foreign = raw::source("Foreign", "Answer", 77, date(&review)).expected;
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
            .execute(
                "acknowledge_save",
                json!({
                    "save_id": id,
                })
            )
            .is_err()
    );
    assert!(
        session
            .execute(
                "review_stored_query_copy",
                json!({
                    "document_revision": session.revision.unwrap(),
                    "object_id": "1",
                    "name": "Saved",
                    "destination": "Other",
                })
            )
            .is_err()
    );
    let released = session
        .execute(
            "release_save",
            json!({
                "save_id": id,
            }),
        )
        .unwrap();
    let next = released["save_id"].as_u64().unwrap();
    assert_eq!(terminal(&mut session, next)["outcome"]["kind"], "released");
    let complete = session
        .execute(
            "acknowledge_save",
            json!({
                "save_id": next,
            }),
        )
        .unwrap();
    assert_eq!(complete["reopened"], false);
    assert!(session.active_save.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), foreign);
    assert!(!journal_path(&path).exists());
}

#[test]
fn failed_created_reopen_retains_exact_acknowledged_witness_for_readonly_retry() {
    let source = raw::source(
        "Created",
        "Answer",
        99,
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    let (_directory, path, mut session) = opened(&source.before);
    let original_revision = session.revision;
    let review = authored(&mut session, "SELECT 99 AS Answer", Value::Null);
    let expected = raw::source("Created", "Answer", 99, date(&review));
    let id = save(&mut session, "apply_query_creation", review);
    std::fs::write(&path, &expected.before).unwrap();
    assert!(
        session
            .execute(
                "acknowledge_save",
                json!({
                    "save_id": id,
                })
            )
            .is_err()
    );
    assert!(session.active_save.as_ref().unwrap().acknowledged);
    assert!(!session.saves.is_busy());
    assert_eq!(session.revision, original_revision);
    assert!(
        session
            .execute(
                "apply_query_creation",
                json!({
                    "review_id": 1,
                })
            )
            .is_err()
    );
    // External restoration is explicit test setup, not a production repair/retry.
    std::fs::write(&path, &expected.expected).unwrap();
    acknowledge(&mut session, id, &path);
    let query = session.catalog["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|query| query["name"] == "Created")
        .unwrap();
    let result = session
        .execute(
            "run_saved_query",
            json!({
                "document_revision": session.revision.unwrap(),
                "object_id": query["object_id"],
                "name": "Created",
            }),
        )
        .unwrap();
    assert_eq!(result["rows"][0][0]["text"], "99");
    assert_eq!(std::fs::read(&path).unwrap(), expected.expected);
    assert!(!journal_path(&path).exists());
}

#[test]
fn superseded_and_reopened_review_handles_cannot_create_an_unreviewed_definition() {
    let source = raw::source(
        "Created",
        "Answer",
        99,
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    let (_directory, path, mut session) = opened(&source.before);
    let first = authored(&mut session, "SELECT 99 AS Answer", Value::Null);
    let second = authored(&mut session, "SELECT 98 AS Answer", Value::Null);
    assert!(
        session
            .execute(
                "apply_query_creation",
                json!({
                    "review_id": first["review_id"],
                })
            )
            .is_err()
    );
    session
        .execute(
            "open_database",
            json!({
                "path": path,
            }),
        )
        .unwrap();
    assert!(
        session
            .execute(
                "apply_query_creation",
                json!({
                    "review_id": second["review_id"],
                })
            )
            .is_err()
    );
    assert!(
        session
            .execute(
                "review_query_creation",
                json!({
                    "document_revision": session.revision.unwrap(),
                    "draft_revision": 1,
                    "sql": "not parsed before source identity",
                    "destination": "Created",
                    "source": {
                        "object_id": u128::MAX.to_string(),
                        "name": "Saved",
                    },
                })
            )
            .is_err()
    );
    assert!(session.active_save.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
}
