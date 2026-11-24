//! Real protocol selectors retain metadata-only semantics and native identity.
use super::saved_query_support::{opened_with_clock, saved_arguments};
use serde_json::json;
use std::fs;
use tablecraft_core::values::LegacyDateTime;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{local_select::Case, select};

#[test]
fn named_metadata_import_and_explicit_run_use_the_actual_saved_source() {
    let projections = [
        select::Projection {
            expression: "[Id]",
            alias: Some("Key"),
        },
        select::Projection {
            expression: "([Id] + 1)",
            alias: Some("Next"),
        },
    ];
    let source = select::source(
        Case::Ordinary,
        select::Request {
            destination: "Schema",
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &projections,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let (_directory, path, mut session, clock) = opened_with_clock(&source.expected);
    let revision = session.revision.unwrap();
    let table = session
        .execute(
            "describe_query_design",
            json!({"document_revision": revision, "table": "Items"}),
        )
        .unwrap();
    assert_eq!(table["available"], true);
    assert_eq!(table["source"]["kind"], "table");
    assert_eq!(table["metadata"]["fields"][0]["name"], "Id");

    let arguments = saved_arguments(&session, "Schema");
    let description = session
        .execute("describe_query_design", arguments.clone())
        .unwrap();
    assert_eq!(description["available"], true);
    assert_eq!(description["source"]["kind"], "saved_query");
    assert_eq!(description["source"]["object_id"], arguments["object_id"]);
    assert_eq!(description["source"]["name"], "Schema");
    assert_eq!(description["metadata"]["table"], "Schema");
    assert_eq!(description["metadata"]["fields"][0]["name"], "Key");
    assert_eq!(description["metadata"]["fields"][0]["scalar_type"], "Int32");
    assert_eq!(description["metadata"]["fields"][1]["name"], "Next");
    assert!(session.query.is_none());
    assert_eq!(clock.calls(), 0);
    assert_eq!(fs::read(&path).unwrap(), source.expected);

    let mut stale = arguments;
    stale["object_id"] = json!(u128::MAX.to_string());
    assert!(session.execute("describe_query_design", stale).is_err());

    let imported = session
        .execute(
            "import_query_design",
            json!({
                "document_revision": revision,
                "sql": "SELECT S.[Key] FROM [Schema] AS S ORDER BY S.[Key]",
            }),
        )
        .unwrap();
    assert_eq!(imported["draft"]["sources"][0]["table"], "Schema");
    let unavailable = session
        .execute("describe_query_design", saved_arguments(&session, "Saved"))
        .unwrap();
    assert_eq!(unavailable["available"], false);
    assert_eq!(unavailable["reason"], "parameters");
    assert!(unavailable.get("metadata").is_none());
    assert!(session.query.is_none());
    assert_eq!(clock.calls(), 0);
    assert_eq!(fs::read(&path).unwrap(), source.expected);

    let rebuilt = session
        .execute(
            "rebuild_query_design",
            json!({"document_revision": revision, "design_id": imported["design_id"]}),
        )
        .unwrap();
    let inspected = session
        .execute(
            "inspect_query",
            json!({"document_revision": revision, "sql": rebuilt["sql"]}),
        )
        .unwrap();
    let result = session
        .execute(
            "run_query",
            json!({"document_revision": revision, "query_id": inspected["query_id"]}),
        )
        .unwrap();
    let rows = result["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for (row, expected) in rows.iter().zip(["1", "2", "3"]) {
        assert_eq!(row[0]["text"], expected);
    }
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!session.saves.is_busy());
}

#[test]
fn published_input_contract_accepts_exactly_one_source_selector() {
    let validate = |value| crate::requests::validate("describe_query_design", &value);
    assert!(validate(json!({"document_revision": 1, "table": "Items"})).is_ok());
    assert!(
        validate(json!({
            "document_revision": 1,
            "object_id": "7",
            "name": "Saved",
        }))
        .is_ok()
    );

    for invalid in [
        json!({"document_revision": 1}),
        json!({"document_revision": 1, "object_id": "7"}),
        json!({"document_revision": 1, "name": "Saved"}),
        json!({"document_revision": 1, "object_id": 7, "name": "Saved"}),
        json!({"document_revision": 1, "table": "Items", "object_id": "7", "name": "Saved"}),
        json!({"document_revision": 1, "table": "Items", "extra": true}),
    ] {
        assert!(validate(invalid).is_err());
    }
}
