//! Existing public tools persist UPDATE metadata through the real stdio binary.
use super::{POLL_INTERVAL, Peer};
use serde_json::{Value, json};
use std::{
    thread,
    time::{Duration, Instant},
};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, update as raw,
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
const SAVE_TIMEOUT: Duration = Duration::from_secs(30);

fn date(review: &Value) -> LegacyDateTime {
    let bits = review["captured_at"]["ole_bits"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    LegacyDateTime::from_bits(bits).unwrap()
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

fn terminal(peer: &mut Peer, id: u64) -> Value {
    let deadline = Instant::now() + SAVE_TIMEOUT;
    loop {
        let report = peer.successful_tool("save_status", json!({ "save_id": id }));
        if report["status"] == "terminal" {
            assert_eq!(report["outcome"]["kind"], "saved", "{report}");
            assert_eq!(report["outcome"]["receipt"]["query_change"], "Created");
            assert!(report["outcome"]["receipt"]["matched_rows"].is_null());
            assert!(report["outcome"]["receipt"]["changed_rows"].is_null());
            return report;
        }
        assert!(
            Instant::now() < deadline,
            "real UPDATE creation actor stalled"
        );
        thread::sleep(POLL_INTERVAL);
    }
}

fn arguments(catalog: &Value, name: &str) -> Value {
    let query = catalog["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|query| query["name"] == name)
        .unwrap();
    json!({
        "document_revision": catalog["document_revision"],
        "object_id": query["object_id"],
        "name": name,
    })
}

#[test]
fn readonly_stdio_then_application_only_update_creation_copy_ack_and_inert_inspection() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("update.accdb");
    let before = raw::before(Case::Ordinary);
    std::fs::write(&path, &before).unwrap();
    let mut readonly = Peer::start(directory.path(), &[]);
    readonly.initialize();
    let opened = readonly.successful_tool("open_database", json!({ "path": path }));
    let review = readonly.successful_tool(
        "review_query_creation",
        json!({
            "document_revision": opened["catalog"]["document_revision"],
            "draft_revision": 17,
            "sql": SQL,
            "destination": "CreatedUpdate",
        }),
    );
    let denied = readonly.tool(
        "apply_query_creation",
        json!({ "review_id": review["review_id"] }),
    );
    assert_eq!(denied["isError"], true);
    assert!(
        denied["structuredContent"]["error"]
            .as_str()
            .unwrap()
            .contains("--allow-application-write")
    );
    assert!(std::fs::read(&path).unwrap() == before);
    assert!(!journal_path(&path).exists());
    drop(readonly);

    let mut peer = Peer::start(directory.path(), &["--allow-application-write"]);
    peer.initialize();
    let listed = peer.request("tools/list", json!({}));
    let tools = listed["tools"].as_array().unwrap();
    assert!(
        tools
            .iter()
            .any(|tool| tool["name"] == "apply_query_creation")
    );
    assert!(
        !tools
            .iter()
            .any(|tool| tool["name"] == "apply_query_update")
    );
    let opened = peer.successful_tool("open_database", json!({ "path": path }));
    let original_revision = opened["catalog"]["document_revision"].as_u64().unwrap();
    let review = peer.successful_tool(
        "review_query_creation",
        json!({
            "document_revision": original_revision,
            "draft_revision": 18,
            "sql": SQL,
            "destination": "CreatedUpdate",
        }),
    );
    let expected = raw::source(Case::Ordinary, body("CreatedUpdate", date(&review)));
    assert_eq!(review["native_id"], expected.native_query_id);
    assert!(review.get("query_id").is_none());
    assert!(review.get("matched_rows").is_none());
    assert!(std::fs::read(&path).unwrap() == before);
    // Permission denial must not consume the distinct creation capability.
    let denied = peer.tool(
        "apply_query_update",
        json!({ "review_id": review["review_id"] }),
    );
    assert_eq!(denied["isError"], true);
    assert!(
        denied["structuredContent"]["error"]
            .as_str()
            .unwrap()
            .contains("--allow-data-write")
    );
    let started = peer.successful_tool(
        "apply_query_creation",
        json!({ "review_id": review["review_id"] }),
    );
    let id = started["save_id"].as_u64().unwrap();
    terminal(&mut peer, id);
    assert!(std::fs::read(&path).unwrap() == expected.expected);
    let completed = peer.successful_tool("acknowledge_save", json!({ "save_id": id }));
    assert_eq!(completed["reopened"], true);
    let catalog = &completed["result"]["catalog"];
    assert!(catalog["document_revision"].as_u64().unwrap() > original_revision);
    let args = arguments(catalog, "CreatedUpdate");
    let inspected = peer.successful_tool("inspect_query_sql", args.clone());
    assert!(
        inspected["sql"]
            .as_str()
            .unwrap()
            .contains("UPDATE [Items]")
    );
    assert_eq!(inspected["eligibility"], "QualifiedDefinition");
    assert_eq!(peer.tool("run_saved_query", args.clone())["isError"], true);
    assert_eq!(
        peer.tool(
            "apply_query_creation",
            json!({ "review_id": review["review_id"] })
        )["isError"],
        true
    );
    let rows = peer.successful_tool(
        "read_rows",
        json!({
            "document_revision": catalog["document_revision"], "table": "Items", "offset": 0,
        }),
    );
    assert_eq!(rows["rows"][0][1]["text"], "10");
    assert_eq!(rows["rows"][1][1]["text"], "20");
    assert_eq!(rows["rows"][2][1]["text"], "30");
    assert!(std::fs::read(&path).unwrap() == expected.expected);

    let mut args = args;
    args.as_object_mut()
        .unwrap()
        .insert("destination".into(), json!("CopiedUpdate"));
    let review = peer.successful_tool("review_stored_query_copy", args);
    assert_eq!(review["origin"]["kind"], "stored");
    assert_eq!(review["origin"]["name"], "CreatedUpdate");
    let copied = raw::after(
        &expected.expected,
        expected.native_query_id + 1,
        body("CopiedUpdate", date(&review)),
    );
    let started = peer.successful_tool(
        "apply_query_creation",
        json!({ "review_id": review["review_id"] }),
    );
    let id = started["save_id"].as_u64().unwrap();
    terminal(&mut peer, id);
    let completed = peer.successful_tool("acknowledge_save", json!({ "save_id": id }));
    assert_eq!(completed["reopened"], true);
    let args = arguments(&completed["result"]["catalog"], "CopiedUpdate");
    assert!(
        peer.successful_tool("inspect_query_sql", args.clone())["sql"]
            .as_str()
            .unwrap()
            .contains("UPDATE [Items]")
    );
    assert_eq!(peer.tool("run_saved_query", args)["isError"], true);
    assert!(std::fs::read(&path).unwrap() == copied);
    assert!(!journal_path(&path).exists());
    let status = peer.successful_tool("session_status", json!({}));
    assert!(status["active_save_id"].is_null());
    assert_eq!(status["source_uncertain"], false);
}
