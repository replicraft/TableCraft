//! DELETE definition saves remain separate from executing row deletion.
use super::super::saved_query_support::{at, opened_with_clock, saved_arguments};
use super::date;
use crate::{
    actor::Actor,
    permissions::Permissions,
    session::{
        Session,
        save::Reopen,
        tests::{acknowledge, save},
    },
};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::{SavedQueryBodyKind, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as raw, local_select::Case, replacement::bystanders, select::Parameter,
};

const BYSTANDER_QUERY_COUNT: i32 = 7;
const SQL: &str = "PARAMETERS Floor LONG; DELETE FROM Items WHERE Id>=Floor";
const PARAMETERS: [Parameter<'static>; 1] = [Parameter {
    name: "Floor",
    native_type: 4,
    length: None,
}];

fn body(destination: &str, captured_at: LegacyDateTime) -> raw::Request<'_> {
    raw::Request {
        destination,
        table: "Items",
        source_alias: None,
        parameters: &PARAMETERS,
        targets: None,
        distinct_row: false,
        selection: Some("([Id] >= [Floor])"),
        captured_at,
    }
}

fn created_witness(session: &Session, native_id: i32) {
    let Some(Reopen::QueryCreation(witness)) = session
        .active_save
        .as_ref()
        .and_then(|active| active.witness.as_ref())
    else {
        panic!("actual completed creation retains its matching reopen witness");
    };
    assert_eq!(witness.native_query_id(), native_id);
    assert_eq!(witness.body_kind(), SavedQueryBodyKind::Delete);
}

#[test]
fn saved_delete_creation_and_stored_copy_preserve_inert_images_clock_and_guarded_reopen() {
    for (case, mixed) in [
        (Case::Ordinary, false),
        (Case::MissingStorage, false),
        (Case::Ordinary, true),
    ] {
        let mut source = raw::source(case, body("CreatedDelete", at()));
        if mixed {
            let before = bystanders::known_cohort(
                &source.before,
                source.native_query_id,
                &"Literal stored bystander SQL; never execute it. ".repeat(130),
            );
            source.native_query_id = source
                .native_query_id
                .checked_add(BYSTANDER_QUERY_COUNT)
                .unwrap();
            source.expected =
                raw::after(&before, source.native_query_id, body("CreatedDelete", at()));
            source.before = before;
        }
        let (_directory, path, mut session, clock) = opened_with_clock(&source.before);
        let revision = session.revision.unwrap();
        let review = session
            .execute(
                "review_query_creation",
                json!({
                    "document_revision": revision,
                    "draft_revision": 93,
                    "sql": SQL,
                    "destination": "CreatedDelete",
                }),
            )
            .unwrap();
        assert_eq!(review["native_id"], source.native_query_id);
        assert_eq!(review["origin"]["kind"], "authored");
        assert_eq!(review["origin"]["draft_revision"], 93);
        assert_eq!(date(&review), at());
        assert_eq!(clock.calls(), 1);
        assert!(
            session.query.is_none(),
            "saving never inspects an executable action"
        );
        assert_eq!(std::fs::read(&path).unwrap(), source.before);
        assert!(!journal_path(&path).exists());

        let id = save(&mut session, "apply_query_creation", review);
        created_witness(&session, source.native_query_id);
        assert_eq!(std::fs::read(&path).unwrap(), source.expected);
        assert_eq!(session.revision, Some(revision));
        // An actual external image change blocks publication after ACK. Restoring
        // the independent expected image permits only the retained read-only retry.
        let mut foreign = source.expected.clone();
        *foreign.last_mut().unwrap() ^= 1;
        std::fs::write(&path, &foreign).unwrap();
        assert!(
            session
                .execute("acknowledge_save", json!({ "save_id": id }))
                .is_err()
        );
        assert!(session.active_save.as_ref().unwrap().acknowledged);
        created_witness(&session, source.native_query_id);
        assert_eq!(session.revision, Some(revision));
        assert_eq!(std::fs::read(&path).unwrap(), foreign);
        assert_eq!(clock.calls(), 1);
        std::fs::write(&path, &source.expected).unwrap();
        acknowledge(&mut session, id, &path);
        assert!(session.revision.unwrap() > revision);
        assert_eq!(clock.calls(), 1);

        let arguments = saved_arguments(&session, "CreatedDelete");
        let inspected = session
            .execute("inspect_query_sql", arguments.clone())
            .unwrap();
        assert!(inspected["sql"].as_str().unwrap().contains("DELETE"));
        assert_eq!(inspected["eligibility"], "QualifiedQueryBody");
        assert_eq!(clock.calls(), 1);
        let mut edit = arguments.clone();
        edit["original_sql"] = inspected["sql"].clone();
        edit["proposed_sql"] = json!("DELETE FROM [unauthorized.accdb].Items");
        assert!(session.execute("review_query_sql", edit).is_err());
        assert!(session.execute("run_saved_query", arguments).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), source.expected);
        // The explicit rejected write review captured its own DATE; inspection
        // and the guarded read-only reopen did not sample the clock.
        assert_eq!(clock.calls(), 2);

        let mut arguments = saved_arguments(&session, "CreatedDelete");
        arguments["destination"] = json!("CopiedDelete");
        let review = session
            .execute("review_stored_query_copy", arguments)
            .unwrap();
        let copied_id = source.native_query_id.checked_add(1).unwrap();
        assert_eq!(review["native_id"], copied_id);
        assert_eq!(review["origin"]["kind"], "stored");
        assert_eq!(review["origin"]["name"], "CreatedDelete");
        assert_eq!(date(&review), at());
        assert_eq!(clock.calls(), 3);
        let expected = raw::after(&source.expected, copied_id, body("CopiedDelete", at()));
        let id = save(&mut session, "apply_query_creation", review);
        created_witness(&session, copied_id);
        acknowledge(&mut session, id, &path);
        for name in ["CreatedDelete", "CopiedDelete"] {
            let arguments = saved_arguments(&session, name);
            let inspected = session.execute("inspect_query_sql", arguments).unwrap();
            assert!(inspected["sql"].as_str().unwrap().contains("DELETE"));
            assert_eq!(inspected["eligibility"], "QualifiedQueryBody");
        }
        assert!(session.query.is_none());
        assert_eq!(clock.calls(), 3);
        assert_eq!(std::fs::read(&path).unwrap(), expected);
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
async fn application_only_actor_saves_delete_definition_without_granting_row_deletion() {
    let source = raw::source(Case::Ordinary, body("CreatedDelete", at()));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("delete.accdb");
    std::fs::write(&path, &source.before).unwrap();
    let actor = Actor::start(
        directory.path().to_path_buf(),
        Permissions {
            application_write: true,
            ..Permissions::default()
        },
    )
    .unwrap();
    let opened = call(&actor, "open_database", json!({ "path": path })).await;
    let revision = opened["catalog"]["document_revision"].as_u64().unwrap();
    let review = call(
        &actor,
        "review_query_creation",
        json!({
            "document_revision": revision,
            "draft_revision": 1,
            "sql": SQL,
            "destination": "CreatedDelete",
        }),
    )
    .await;
    assert_eq!(review["native_id"], source.native_query_id);
    let denied = actor
        .execute(
            "apply_query_delete".into(),
            json!({ "review_id": review["review_id"] }),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert!(denied.contains("--allow-data-write"));
    assert_eq!(std::fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
    let expected = raw::source(Case::Ordinary, body("CreatedDelete", date(&review))).expected;
    let started = call(
        &actor,
        "apply_query_creation",
        json!({ "review_id": review["review_id"] }),
    )
    .await;
    let id = started["save_id"].as_u64().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = call(&actor, "save_status", json!({ "save_id": id })).await;
        if report["status"] == "terminal" {
            assert_eq!(report["outcome"]["kind"], "saved", "{report}");
            let receipt = &report["outcome"]["receipt"];
            assert_eq!(receipt["query_change"], "Created");
            assert!(receipt["matched_rows"].is_null());
            assert!(receipt["changed_rows"].is_null());
            break;
        }
        assert!(Instant::now() < deadline);
        tokio::task::yield_now().await;
    }
    assert_eq!(std::fs::read(&path).unwrap(), expected);
    let completed = call(&actor, "acknowledge_save", json!({ "save_id": id })).await;
    assert_eq!(completed["reopened"], true);
    assert_eq!(std::fs::read(&path).unwrap(), expected);
    assert!(!journal_path(&path).exists());
}
