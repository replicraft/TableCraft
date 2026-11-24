//! Real protocol metadata journeys preserve DELETE facts through typed JSON.
use crate::{requests, session::tests::opened};
use serde_json::json;
use tablecraft_testkit::fixtures::access::mutation_fixture;

const GLOBAL: &str = "DELETE FROM [Items] WHERE [Items].[Id] IS NULL";
const GLOBAL_CANONICAL: &str = "DELETE FROM [Items] WHERE ([Items].[Id] IS NULL);";
const EXPLICIT: &str = "PARAMETERS [Floor] LONG; DELETE DISTINCTROW [b].*, [a].* \
    FROM [Items] AS [a] INNER JOIN [Items] AS [b] ON [a].[Id] = [b].[Id] \
    WHERE [a].[Score] > [Floor]";
const EXPLICIT_CANONICAL: &str = "PARAMETERS [Floor] LONG; DELETE DISTINCTROW [b].*, [a].* \
    FROM ([Items] AS [a] INNER JOIN [Items] AS [b] ON ([a].[Id] = [b].[Id])) \
    WHERE ([a].[Score] > [Floor]);";

#[test]
fn actual_import_json_schema_build_and_rebuild_preserve_global_and_ordered_delete_models() {
    let mut before = mutation_fixture::database();
    before[12 * 4096] = 0xff;
    let (_directory, path, mut session) = opened(&before);
    let revision = session.revision.unwrap();
    for (sql, expected, explicit) in [
        (GLOBAL, GLOBAL_CANONICAL, false),
        (EXPLICIT, EXPLICIT_CANONICAL, true),
    ] {
        let arguments = json!({"document_revision": revision, "sql": sql});
        requests::validate("import_query_design", &arguments).unwrap();
        let imported = session.execute("import_query_design", arguments).unwrap();
        assert_eq!(imported["sql"], expected);
        let draft = &imported["draft"];
        assert_eq!(draft["operation"], "delete");
        assert_eq!(
            draft["delete_target_mode"],
            if explicit { "explicit" } else { "global" }
        );
        assert_eq!(draft["delete_distinct_row"], explicit);
        if explicit {
            assert_eq!(draft["parameters_sql"], "PARAMETERS [Floor] LONG;");
            assert_eq!(draft["sources"][0]["alias"], "a");
            assert_eq!(draft["sources"][1]["alias"], "b");
            assert_eq!(draft["columns"][0]["delete_role"], "from");
            assert_eq!(
                draft["columns"][0]["expression"],
                json!({"kind": "all_fields", "source_id": 2})
            );
            assert_eq!(draft["columns"][1]["delete_role"], "from");
            assert_eq!(
                draft["columns"][1]["expression"],
                json!({"kind": "all_fields", "source_id": 1})
            );
            assert!(
                draft["columns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .skip(2)
                    .all(|column| column["delete_role"] == "where")
            );
        } else {
            assert!(
                draft["columns"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|column| column["delete_role"] == "where")
            );
        }
        let arguments = json!({"document_revision": revision, "draft": draft});
        requests::validate("build_query_design", &arguments).unwrap();
        let built = session.execute("build_query_design", arguments).unwrap();
        assert_eq!(built["sql"], expected);
        assert_eq!(built["draft"], imported["draft"]);
        let arguments = json!({"document_revision": revision, "design_id": built["design_id"]});
        requests::validate("rebuild_query_design", &arguments).unwrap();
        let rebuilt = session.execute("rebuild_query_design", arguments).unwrap();
        assert_eq!(rebuilt["sql"], expected);
        assert_eq!(rebuilt["draft"], imported["draft"]);
        assert!(session.query.is_none());
        assert!(!session.saves.is_busy());
        assert!(session.active_save.is_none());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
}

#[test]
fn malformed_wire_or_invalid_from_role_keeps_last_real_design_handle_and_file() {
    let before = mutation_fixture::database();
    let (_directory, path, mut session) = opened(&before);
    let revision = session.revision.unwrap();
    let imported = session
        .execute(
            "import_query_design",
            json!({"document_revision": revision, "sql": GLOBAL}),
        )
        .unwrap();
    let id = imported["design_id"].as_u64().unwrap();
    for fault in 0..4 {
        let mut draft = imported["draft"].clone();
        match fault {
            0 => draft["operation"] = json!("erase"),
            1 => draft["delete_target_mode"] = json!("first_table"),
            2 => draft["columns"][0]["delete_role"] = json!("erase"),
            3 => draft["delete_distinct_row"] = json!("yes"),
            _ => unreachable!(),
        }
        let arguments = json!({"document_revision": revision, "draft": draft});
        assert!(requests::validate("build_query_design", &arguments).is_err());
        assert!(session.execute("build_query_design", arguments).is_err());
        assert_eq!(session.design_state.draft.as_ref().unwrap().0, id);
    }
    let mut draft = imported["draft"].clone();
    draft["delete_target_mode"] = json!("explicit");
    draft["columns"][0]["delete_role"] = json!("from");
    let arguments = json!({"document_revision": revision, "draft": draft});
    requests::validate("build_query_design", &arguments).unwrap();
    assert!(session.execute("build_query_design", arguments).is_err());
    assert_eq!(session.design_state.draft.as_ref().unwrap().0, id);
    let rebuilt = session
        .execute(
            "rebuild_query_design",
            json!({"document_revision": revision, "design_id": id}),
        )
        .unwrap();
    assert_eq!(rebuilt["sql"], GLOBAL_CANONICAL);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn actual_update_json_remains_accepted_by_the_same_typed_request_schema() {
    let before = mutation_fixture::database();
    let (_directory, path, mut session) = opened(&before);
    let revision = session.revision.unwrap();
    let imported = session
        .execute(
            "import_query_design",
            json!({
                "document_revision": revision,
                "sql": "UPDATE [Items] SET [Score] = [Score] + 7 WHERE [Id] >= 2",
            }),
        )
        .unwrap();
    assert_eq!(imported["draft"]["operation"], "update");
    assert!(
        !imported["draft"]["columns"][0]["update_to"]
            .as_str()
            .unwrap()
            .is_empty()
    );
    let arguments = json!({"document_revision": revision, "draft": imported["draft"]});
    requests::validate("build_query_design", &arguments).unwrap();
    let built = session.execute("build_query_design", arguments).unwrap();
    assert_eq!(built["sql"], imported["sql"]);
    assert_eq!(built["draft"], imported["draft"]);
    assert!(session.query.is_none());
    assert!(session.active_save.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), before);
}
