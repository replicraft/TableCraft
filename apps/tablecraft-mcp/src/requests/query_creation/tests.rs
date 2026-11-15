//! Wire closure and owned input transfer precede any native operation.
use super::{command, validate};
use serde_json::{Value, json};
use tablecraft_runtime::Command;

#[test]
fn authored_sql_and_source_name_move_into_the_actual_command_without_payload_copy() {
    let mut sql = String::with_capacity(4096);
    sql.push_str("SELECT 99 AS Answer;");
    let sql_pointer = sql.as_ptr();
    let sql_capacity = sql.capacity();
    let mut name = String::with_capacity(128);
    name.push_str("Saved");
    let name_pointer = name.as_ptr();
    let mut input = json!({
        "document_revision": 7,
        "draft_revision": 12,
        "destination": "Created",
        "source": {
            "object_id": "90",
        },
    });
    input["sql"] = Value::String(sql);
    input["source"]["name"] = Value::String(name);
    validate("review_query_creation", &input).unwrap();
    let request = command("review_query_creation", input, 7).unwrap();
    let Command::ReviewQueryCreation {
        target,
        sql,
        destination,
    } = &request
    else {
        panic!("actual authored command");
    };
    assert_eq!(sql.as_ptr(), sql_pointer);
    assert_eq!(sql.capacity(), sql_capacity);
    assert_eq!(target.draft_revision, 12);
    assert_eq!(target.source.as_ref().unwrap().name.as_ptr(), name_pointer);
    assert_eq!(destination, "Created");
}

#[test]
fn closed_requests_refuse_native_authority_paths_wrong_sources_and_stored_sql_overrides() {
    for field in [
        "native_id",
        "intent",
        "after_bytes",
        "captured_at",
        "bundle",
        "path",
        "overwrite",
        "allow_application_write",
    ] {
        let mut input = json!({
            "document_revision": 7,
            "draft_revision": 1,
            "sql": "SELECT 99 AS Answer",
            "destination": "Created",
        });
        input[field] = json!("untrusted");
        assert!(
            validate("review_query_creation", &input).is_err(),
            "{field}"
        );
    }
    let nested = json!({
        "document_revision": 7,
        "draft_revision": 1,
        "sql": "SELECT 99 AS Answer",
        "destination": "Created",
        "source": {
            "object_id": "90",
            "name": "Saved",
            "document_revision": 6,
        },
    });
    assert!(validate("review_query_creation", &nested).is_err());
    assert!(
        validate(
            "review_stored_query_copy",
            &json!({
                "document_revision": 7,
                "object_id": "90",
                "name": "Saved",
                "destination": "Copy",
                "sql": "SELECT 1",
            })
        )
        .is_err()
    );
    assert!(
        command(
            "review_query_creation",
            json!({
                "document_revision": 6,
                "draft_revision": 1,
                "sql": "not parsed",
                "destination": "Created",
            }),
            7
        )
        .is_err()
    );
    assert!(
        command(
            "review_query_creation",
            json!({
                "document_revision": 7,
                "draft_revision": 1,
                "sql": "not parsed",
                "destination": "Created",
                "source": {
                    "object_id": "not an ID",
                    "name": "Saved",
                },
            }),
            7
        )
        .is_err()
    );
}
