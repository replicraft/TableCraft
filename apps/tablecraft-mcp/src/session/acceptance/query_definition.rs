//! Ordinary MCP saved-SQL reviews cross DELETE/constant without executing rows.
mod relational;

use super::saved_query_support::{at, opened_with_clock, saved_arguments};
use crate::{
    actor::Actor,
    permissions::Permissions,
    session::{
        Session,
        save::Reopen,
        tests::{acknowledge, save, terminal},
    },
};
use serde_json::{Value, json};
use std::{
    fs,
    time::{Duration, Instant},
};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::{SavedQueryBodyKind, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete, local_select::Case, replacement, replacement::definition as raw,
};

fn body(delete: bool) -> raw::Body<'static> {
    let created = LegacyDateTime::from_ole_days(-2.5).unwrap();
    if delete {
        raw::Body::Delete(delete::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: None,
            distinct_row: false,
            selection: None,
            captured_at: created,
        })
    } else {
        raw::Body::Constant {
            destination: "Target",
            alias: "Before",
            value: 42,
            captured_at: created,
        }
    }
}

fn proposed(delete: bool) -> &'static str {
    if delete {
        "DELETE FROM [Items]"
    } else {
        "SELECT 42 AS [Before]"
    }
}

fn source(delete: bool) -> replacement::Source {
    raw::source(Case::Ordinary, body(!delete), body(delete), at())
}

fn witness(session: &Session, native_id: i32, delete: bool) {
    let Some(Reopen::QueryExpression(actual)) = session
        .active_save
        .as_ref()
        .and_then(|active| active.witness.as_ref())
    else {
        panic!("actual completed SQL Save retains its matching normal reopen witness");
    };
    assert_eq!(actual.native_id(), native_id);
    assert_eq!(actual.query_name(), "Target");
    assert_eq!(
        actual.body_kind(),
        if delete {
            SavedQueryBodyKind::Delete
        } else {
            SavedQueryBodyKind::Read
        }
    );
}

#[test]
fn normal_delete_constant_reviews_save_same_identity_with_one_clock_and_guarded_ack_reopen() {
    for delete in [false, true] {
        let source = source(delete);
        let (_directory, path, mut session, clock) = opened_with_clock(&source.before);
        let revision = session.revision.unwrap();
        let arguments = saved_arguments(&session, "Target");
        let draft = session
            .execute("inspect_query_sql", arguments.clone())
            .unwrap();
        assert_ne!(draft["eligibility"], "Unavailable");
        assert_eq!(clock.calls(), 0);
        let mut arguments = arguments;
        arguments["original_sql"] = draft["sql"].clone();
        arguments["proposed_sql"] = json!(proposed(delete));
        let review = session.execute("review_query_sql", arguments).unwrap();
        assert_eq!(review["native_id"], source.native_query_id);
        assert_eq!(review["changed"], true);
        assert_eq!(clock.calls(), 1);
        assert!(session.query.is_none());
        assert_eq!(fs::read(&path).unwrap(), source.before);
        assert!(!journal_path(&path).exists());
        let id = save(&mut session, "apply_query_sql", review);
        let report = terminal(&mut session, id);
        let receipt = &report["outcome"]["receipt"];
        assert_eq!(receipt["query_change"], "ExpressionSaved");
        assert!(receipt["matched_rows"].is_null());
        assert!(receipt["changed_rows"].is_null());
        assert!(receipt["schema_change"].is_null());
        witness(&session, source.native_query_id, delete);
        assert_eq!(fs::read(&path).unwrap(), source.expected);
        assert_eq!(session.revision, Some(revision));
        let mut foreign = source.expected.clone();
        *foreign.last_mut().unwrap() ^= 1;
        fs::write(&path, &foreign).unwrap();
        assert!(
            session
                .execute("acknowledge_save", json!({"save_id": id}))
                .is_err()
        );
        assert!(session.active_save.as_ref().unwrap().acknowledged);
        witness(&session, source.native_query_id, delete);
        assert_eq!(session.revision, Some(revision));
        assert_eq!(fs::read(&path).unwrap(), foreign);
        assert_eq!(clock.calls(), 1);
        fs::write(&path, &source.expected).unwrap();
        acknowledge(&mut session, id, &path);
        assert!(session.revision.unwrap() > revision);
        let arguments = saved_arguments(&session, "Target");
        let inspected = session.execute("inspect_query_sql", arguments).unwrap();
        assert_ne!(inspected["eligibility"], "Unavailable");
        assert_eq!(
            inspected["sql"].as_str().unwrap().contains("DELETE"),
            delete
        );
        assert_eq!(clock.calls(), 1);
        assert!(session.query.is_none());
        assert_eq!(fs::read(&path).unwrap(), source.expected);
        assert!(!journal_path(&path).exists());
    }
}

async fn call(actor: &Actor, operation: &str, arguments: Value) -> Value {
    actor
        .execute(operation.into(), arguments, std::future::pending())
        .await
        .unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn application_only_actor_applies_normal_delete_definition_but_cannot_grant_row_deletion() {
    let source = source(true);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("normal.accdb");
    fs::write(&path, &source.before).unwrap();
    let actor = Actor::start(
        directory.path().to_path_buf(),
        Permissions {
            application_write: true,
            ..Permissions::default()
        },
    )
    .unwrap();
    let opened = call(&actor, "open_database", json!({"path": path})).await;
    let revision = opened["catalog"]["document_revision"].as_u64().unwrap();
    let rows = call(
        &actor,
        "read_rows",
        json!({"document_revision": revision, "table": "Items", "offset": 0}),
    )
    .await;
    assert!(!rows["rows"].as_array().unwrap().is_empty());
    let query = opened["catalog"]["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|query| query["name"] == "Target")
        .unwrap();
    let target =
        json!({"document_revision": revision, "object_id": query["object_id"], "name": "Target"});
    let draft = call(&actor, "inspect_query_sql", target.clone()).await;
    let mut arguments = target;
    arguments["original_sql"] = draft["sql"].clone();
    arguments["proposed_sql"] = json!(proposed(true));
    let review = call(&actor, "review_query_sql", arguments).await;
    assert_eq!(review["native_id"], source.native_query_id);
    // This deliberately tests the process grant before Session dispatch; the
    // SQL definition handle grants no issued row-deletion capability.
    let denied = actor
        .execute(
            "apply_query_delete".into(),
            json!({"review_id": review["review_id"]}),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert!(denied.contains("--allow-data-write"));
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
    let started = call(
        &actor,
        "apply_query_sql",
        json!({"review_id": review["review_id"]}),
    )
    .await;
    let id = started["save_id"].as_u64().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = call(&actor, "save_status", json!({"save_id": id})).await;
        if report["status"] == "terminal" {
            assert_eq!(report["outcome"]["kind"], "saved", "{report}");
            assert_eq!(
                report["outcome"]["receipt"]["query_change"],
                "ExpressionSaved"
            );
            assert!(report["outcome"]["receipt"]["matched_rows"].is_null());
            assert!(report["outcome"]["receipt"]["changed_rows"].is_null());
            break;
        }
        assert!(Instant::now() < deadline);
        tokio::task::yield_now().await;
    }
    let completed = call(&actor, "acknowledge_save", json!({"save_id": id})).await;
    assert_eq!(completed["reopened"], true);
    let fresh = completed["result"]["catalog"]["document_revision"]
        .as_u64()
        .unwrap();
    let after_rows = call(
        &actor,
        "read_rows",
        json!({"document_revision": fresh, "table": "Items", "offset": 0}),
    )
    .await;
    assert_eq!(after_rows["rows"], rows["rows"]);
    let query = completed["result"]["catalog"]["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|query| query["name"] == "Target")
        .unwrap();
    let inspected = call(
        &actor,
        "inspect_query_sql",
        json!({"document_revision": fresh, "object_id": query["object_id"], "name": "Target"}),
    )
    .await;
    assert!(inspected["sql"].as_str().unwrap().contains("DELETE"));
    assert!(!journal_path(&path).exists());
}
