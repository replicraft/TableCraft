//! Issued schema SQL uses the real Session save worker and independent native images.
use crate::{
    actor::Actor,
    permissions::Permissions,
    session::{
        Session,
        tests::{acknowledge, opened, save, terminal},
    },
};
use serde_json::{Value, json};
use std::fs;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::{
    canonical_retained_add_table::{
        field_changes, fields, populated, typed_fields, unadorned_fields,
    },
    canonical_table_drop,
    secondary_index::normal::{self as indexes, Population, dropping},
};

fn inspected(session: &mut Session, sql: &str) -> Value {
    session
        .execute(
            "inspect_query",
            json!({
                "document_revision": session.revision.unwrap(),
                "sql": sql
            }),
        )
        .unwrap()
}

fn reviewed(session: &mut Session, query: &Value, parameters: Value) -> Value {
    session
        .execute(
            "review_schema_sql",
            json!({
                "document_revision": session.revision.unwrap(),
                "query_id": query["query_id"],
                "parameters": parameters
            }),
        )
        .unwrap()
}

#[test]
fn binary_sql_review_saves_exact_schema_and_retains_guarded_reopen_for_retry() {
    let source = fields::source(fields::Case::FirstNumber);
    let expected = unadorned_fields::binary_after(&source.bytes, source.definition, "Payload", 37);
    let (_directory, path, mut session) = opened(&source.bytes);
    let revision = session.revision.unwrap();
    let query = inspected(
        &mut session,
        "ALTER TABLE Table1 ADD COLUMN Payload BINARY(37)",
    );
    let review = reviewed(&mut session, &query, json!([]));
    assert_eq!(review["operation"], "add_column");
    assert_eq!(review["apply_operation"], "apply_field_addition");
    assert_eq!(
        review["origin"],
        json!({"kind": "sql_binary", "max_binary_bytes": 37})
    );
    assert_eq!(fs::read(&path).unwrap(), source.bytes);
    assert!(!journal_path(&path).exists());
    assert!(
        session
            .execute(
                "apply_table_creation",
                json!({"review_id": review["review_id"]})
            )
            .is_err()
    );

    let id = save(&mut session, "apply_field_addition", review);
    let report = terminal(&mut session, id);
    assert_eq!(report["outcome"]["receipt"]["schema_change"], "ColumnAdded");
    assert!(report["outcome"]["receipt"]["matched_rows"].is_null());
    assert!(report["outcome"]["receipt"]["changed_rows"].is_null());
    assert_eq!(session.revision, Some(revision));
    assert_eq!(fs::read(&path).unwrap(), expected);

    let mut altered = expected.clone();
    *altered.last_mut().unwrap() ^= 1;
    fs::write(&path, altered).unwrap();
    assert!(
        session
            .execute("acknowledge_save", json!({"save_id": id}))
            .is_err()
    );
    assert_eq!(session.revision, Some(revision));
    assert!(session.active_save.is_some());
    fs::write(&path, &expected).unwrap();
    acknowledge(&mut session, id, &path);
    assert_ne!(session.revision, Some(revision));
    assert!(
        session
            .execute(
                "review_schema_sql",
                json!({
                    "document_revision": revision, "query_id": query["query_id"], "parameters": []
                })
            )
            .is_err()
    );
    let metadata = session
        .execute(
            "describe_table",
            json!({
                "document_revision": session.revision.unwrap(), "table": "Table1"
            }),
        )
        .unwrap();
    let payload = metadata["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|field| field["name"] == "Payload")
        .unwrap();
    assert_eq!(payload["storage_bytes"], 37);
    assert_eq!(payload["native_number"], 2);
    let rows = session
        .execute(
            "read_rows",
            json!({
                "document_revision": session.revision.unwrap(), "table": "Table1", "offset": 0
            }),
        )
        .unwrap();
    let rows = rows["rows"].as_array().unwrap();
    assert!(!rows.is_empty());
    for row in rows {
        assert_eq!(row[2]["semantics"]["is_null"], true);
    }
    assert_eq!(fs::read(&path).unwrap(), expected);
}

#[test]
fn parameterized_joined_make_table_saves_the_independent_selected_rows() {
    let source = populated::joined_sources::source();
    let expected = populated::numbers(&source.before, "Archive", &[Some(3)]);
    let (_directory, path, mut session) = opened(&source.before);
    let query = inspected(
        &mut session,
        "PARAMETERS minimum LONG; SELECT l.CopiedScore INTO Archive FROM LeftValues AS l INNER JOIN RightValues AS r ON l.CopiedScore = r.CopiedScore WHERE l.CopiedScore >= minimum ORDER BY l.CopiedScore DESC",
    );
    let review = reviewed(
        &mut session,
        &query,
        json!([{
            "name": "minimum", "kind": "int32", "text": "2", "is_null": false
        }]),
    );
    assert_eq!(review["operation"], "make_table");
    assert_eq!(review["apply_operation"], "apply_table_creation");
    assert_eq!(review["columns"], 1);
    assert_eq!(review["inserted_rows"], 1);
    assert!(review["draft_revision"].is_null());
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());

    let id = save(&mut session, "apply_table_creation", review);
    assert_eq!(fs::read(&path).unwrap(), expected);
    acknowledge(&mut session, id, &path);
    let rows = session
        .execute(
            "read_rows",
            json!({
                "document_revision": session.revision.unwrap(), "table": "Archive", "offset": 0
            }),
        )
        .unwrap();
    assert_eq!(rows["rows"].as_array().unwrap().len(), 1);
    assert_eq!(rows["rows"][0][0]["text"], "3");
    assert_eq!(fs::read(&path).unwrap(), expected);
}

#[test]
fn sql_index_create_and_drop_use_actual_index_reviews_and_complete_images() {
    let source = indexes::source(Population::NullableDuplicate, false);
    let dropped = dropping::after(&source);
    let (_directory, path, mut session) = opened(&source.before);
    let sql = format!(
        "CREATE INDEX [{}] ON [{}] ([{}] ASC)",
        source.index_name, source.table, source.column
    );
    let query = inspected(&mut session, &sql);
    let review = reviewed(&mut session, &query, json!([]));
    assert_eq!(review["operation"], "create_index");
    assert_eq!(review["apply_operation"], "apply_index_creation");
    assert_eq!(review["definition_page"], source.target_definition);
    assert_eq!(review["native_number"], 0);
    assert_eq!(review["column_id"], 0);
    assert_eq!(review["indexed_rows"], source.rows.len());
    assert_eq!(review["descending"], false);
    assert_eq!(review["unique"], false);
    let id = save(&mut session, "apply_index_creation", review);
    assert_eq!(
        terminal(&mut session, id)["outcome"]["receipt"]["schema_change"],
        "IndexCreated"
    );
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    acknowledge(&mut session, id, &path);

    let sql = format!("DROP INDEX [{}] ON [{}]", source.index_name, source.table);
    let query = inspected(&mut session, &sql);
    let review = reviewed(&mut session, &query, json!([]));
    assert_eq!(review["operation"], "drop_index");
    assert_eq!(review["apply_operation"], "apply_index_drop");
    assert_eq!(review["definition_page"], source.target_definition);
    let id = save(&mut session, "apply_index_drop", review);
    assert_eq!(
        terminal(&mut session, id)["outcome"]["receipt"]["schema_change"],
        "IndexDropped"
    );
    assert_eq!(fs::read(&path).unwrap(), dropped);
    acknowledge(&mut session, id, &path);
    let rows = session
        .execute(
            "read_rows",
            json!({
                "document_revision": session.revision.unwrap(), "table": source.table, "offset": 0
            }),
        )
        .unwrap();
    let actual = rows["rows"].as_array().unwrap();
    assert_eq!(actual.len(), source.rows.len());
    for (row, original) in actual.iter().zip(&source.rows) {
        assert_eq!(row[0]["semantics"]["is_null"], original.score.is_none());
        if let Some(score) = original.score {
            assert_eq!(row[0]["text"], score.to_string());
        }
    }
    assert_eq!(fs::read(&path).unwrap(), dropped);
}

#[tokio::test(flavor = "current_thread")]
async fn actor_sql_schema_review_cannot_grant_schema_write_through_arguments() {
    let source = fields::source(fields::Case::FirstNumber);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("readonly.accdb");
    fs::write(&path, &source.bytes).unwrap();
    let actor = Actor::start(directory.path().to_path_buf(), Permissions::default()).unwrap();
    let opened = actor
        .execute(
            "open_database".into(),
            json!({"path": path}),
            std::future::pending(),
        )
        .await
        .unwrap();
    let revision = &opened["catalog"]["document_revision"];
    let arguments = json!({
        "document_revision": revision,
        "sql": "ALTER TABLE Table1 ADD COLUMN Payload BINARY(37)"
    });
    let query = actor
        .execute("inspect_query".into(), arguments, std::future::pending())
        .await
        .unwrap();
    let review = actor
        .execute(
            "review_schema_sql".into(),
            json!({
                "document_revision": revision, "query_id": query["query_id"], "parameters": []
            }),
            std::future::pending(),
        )
        .await
        .unwrap();
    assert_eq!(review["apply_operation"], "apply_field_addition");
    let forged = actor
        .execute(
            "apply_field_addition".into(),
            json!({
                "review_id": review["review_id"], "allow_schema_write": true
            }),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        forged,
        "unknown field `allow_schema_write`, expected `review_id`"
    );
    let denied = actor
        .execute(
            "apply_field_addition".into(),
            json!({
                "review_id": review["review_id"]
            }),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        denied,
        "This operation requires the trusted startup grant --allow-schema-write; tool arguments cannot enable it"
    );
    assert_eq!(fs::read(&path).unwrap(), source.bytes);
    assert!(!journal_path(&path).exists());
}

#[tokio::test(flavor = "current_thread")]
async fn schema_only_actor_can_apply_issued_binary_sql_and_publish_guarded_reopen() {
    let source = fields::source(fields::Case::FirstNumber);
    let expected = unadorned_fields::binary_after(&source.bytes, source.definition, "Payload", 37);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("schema.accdb");
    fs::write(&path, &source.bytes).unwrap();
    let actor = Actor::start(
        directory.path().to_path_buf(),
        Permissions {
            schema_write: true,
            ..Permissions::default()
        },
    )
    .unwrap();
    let opened = actor
        .execute(
            "open_database".into(),
            json!({"path": path}),
            std::future::pending(),
        )
        .await
        .unwrap();
    let revision = &opened["catalog"]["document_revision"];
    let arguments = json!({
        "document_revision": revision,
        "sql": "ALTER TABLE Table1 ADD COLUMN Payload BINARY(37)"
    });
    let query = actor
        .execute("inspect_query".into(), arguments, std::future::pending())
        .await
        .unwrap();
    let review = actor
        .execute(
            "review_schema_sql".into(),
            json!({
                "document_revision": revision, "query_id": query["query_id"], "parameters": []
            }),
            std::future::pending(),
        )
        .await
        .unwrap();
    let started = actor
        .execute(
            "apply_field_addition".into(),
            json!({
                "review_id": review["review_id"]
            }),
            std::future::pending(),
        )
        .await
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let report = actor
            .execute(
                "save_status".into(),
                json!({
                    "save_id": started["save_id"]
                }),
                std::future::pending(),
            )
            .await
            .unwrap();
        if report["status"] == "terminal" {
            assert_eq!(report["outcome"]["kind"], "saved", "{report}");
            assert_eq!(report["outcome"]["receipt"]["schema_change"], "ColumnAdded");
            break;
        }
        assert!(std::time::Instant::now() < deadline);
        tokio::task::yield_now().await;
    }
    assert_eq!(fs::read(&path).unwrap(), expected);
    let acknowledged = actor
        .execute(
            "acknowledge_save".into(),
            json!({
                "save_id": started["save_id"]
            }),
            std::future::pending(),
        )
        .await
        .unwrap();
    assert_eq!(acknowledged["reopened"], true);
    assert_eq!(fs::read(&path).unwrap(), expected);
}

#[test]
fn sql_drop_table_uses_captured_identity_without_bypassing_direct_drop_inspection() {
    let source = canonical_table_drop::unindexed(6, "Items", false);
    let (_directory, path, mut session) = opened(&source.before);
    let revision = session.revision.unwrap();
    let refused = session
        .execute(
            "review_table_drop",
            json!({
                "document_revision": revision, "table": "Items"
            }),
        )
        .unwrap_err();
    assert_eq!(
        refused,
        "Inspect and admit this exact table before destructive review"
    );
    let query = inspected(&mut session, "DROP TABLE Items");
    let review = reviewed(&mut session, &query, json!([]));
    assert_eq!(review["operation"], "drop_table");
    assert_eq!(review["apply_operation"], "apply_table_drop");
    assert_eq!(review["declared_rows"], 0);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    let id = save(&mut session, "apply_table_drop", review);
    assert_eq!(fs::read(&path).unwrap(), source.after);
    acknowledge(&mut session, id, &path);
    assert!(
        !session.catalog["tables"]
            .as_array()
            .unwrap()
            .iter()
            .any(|table| table["name"] == "Items")
    );
    assert_eq!(fs::read(&path).unwrap(), source.after);
}

#[test]
fn sql_drop_column_reopens_existing_numeric_survivors_and_exact_retirement_bytes() {
    let source = fields::source(fields::Case::FirstNumber);
    let before = typed_fields::after(
        &source.bytes,
        source.definition,
        source.catalog_root,
        "Amount",
        typed_fields::Kind::Currency,
    );
    let expected =
        field_changes::drop_field(&before, source.definition, source.catalog_root, "Score");
    let (_directory, path, mut session) = opened(&before);
    let original = session
        .execute(
            "read_rows",
            json!({
                "document_revision": session.revision.unwrap(), "table": "Table1", "offset": 0
            }),
        )
        .unwrap();
    let query = inspected(&mut session, "ALTER TABLE Table1 DROP COLUMN Score");
    let review = reviewed(&mut session, &query, json!([]));
    assert_eq!(review["operation"], "drop_column");
    assert_eq!(review["apply_operation"], "apply_field_drop");
    assert_eq!(review["column"], "Score");
    assert_eq!(review["native_number"], 1);
    assert_eq!(fs::read(&path).unwrap(), before);
    let id = save(&mut session, "apply_field_drop", review);
    assert_eq!(
        terminal(&mut session, id)["outcome"]["receipt"]["schema_change"],
        "ColumnDropped"
    );
    assert_eq!(fs::read(&path).unwrap(), expected);
    acknowledge(&mut session, id, &path);
    let rows = session
        .execute(
            "read_rows",
            json!({
                "document_revision": session.revision.unwrap(), "table": "Table1", "offset": 0
            }),
        )
        .unwrap();
    assert_eq!(rows["columns"].as_array().unwrap().len(), 2);
    assert_eq!(rows["columns"][1]["name"], "Amount");
    assert_eq!(rows["columns"][1]["native_number"], 2);
    for (actual, prior) in rows["rows"]
        .as_array()
        .unwrap()
        .iter()
        .zip(original["rows"].as_array().unwrap())
    {
        assert_eq!(actual[0], prior[0]);
        assert_eq!(actual[1], prior[2]);
    }
    assert_eq!(
        rows["rows"].as_array().unwrap().len(),
        original["rows"].as_array().unwrap().len()
    );
    assert_eq!(fs::read(&path).unwrap(), expected);
}
