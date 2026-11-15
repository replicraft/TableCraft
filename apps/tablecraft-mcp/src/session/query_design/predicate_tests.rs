//! Predicate transport uses the real builder and explicit Runtime query service.
use super::*;
use crate::{requests, session::tests::opened};
use tablecraft_testkit::fixtures::access::mutation_fixture;

#[test]
fn predicate_import_returned_draft_build_and_rebuild_preserve_canonical_sql() {
    let before = mutation_fixture::database();
    let (_directory, path, mut session) = opened(&before);
    let revision = session.revision.unwrap();
    for predicate in [
        "DISTINCT",
        "DISTINCTROW",
        "TOP 1",
        "DISTINCT TOP 1",
        "DISTINCTROW TOP 100 PERCENT",
    ] {
        let sql = format!("SELECT {predicate} Id FROM Items ORDER BY Id DESC");
        let mut imported = session
            .execute(
                "import_query_design",
                json!({
                    "document_revision": revision,
                    "sql": sql,
                }),
            )
            .unwrap();
        assert_eq!(imported["draft"]["predicate_sql"], predicate);
        let draft = imported["draft"].take();
        let built = session
            .execute(
                "build_query_design",
                json!({
                    "document_revision": revision,
                    "draft": draft,
                }),
            )
            .unwrap();
        assert_eq!(built["sql"], imported["sql"]);
        assert_eq!(built["draft"]["predicate_sql"], predicate);
        let rebuilt = session
            .execute(
                "rebuild_query_design",
                json!({
                    "document_revision": revision,
                    "design_id": built["design_id"],
                }),
            )
            .unwrap();
        assert_eq!(rebuilt["sql"], built["sql"]);
        assert_eq!(rebuilt["draft"], built["draft"]);
    }
    assert!(!session.saves.is_busy());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!tablecraft_runtime::journal_path(&path).exists());
}

#[test]
fn omitted_all_and_supplied_predicate_reach_actual_execution_without_native_save() {
    let before = mutation_fixture::database();
    let (_directory, path, mut session) = opened(&before);
    let revision = session.revision.unwrap();
    let mut imported = session
        .execute(
            "import_query_design",
            json!({
                "document_revision": revision,
                "sql": "SELECT Id FROM Items ORDER BY Id DESC",
            }),
        )
        .unwrap();
    assert_eq!(imported["draft"]["predicate_sql"], "");
    let mut draft = imported["draft"].take();
    draft.as_object_mut().unwrap().remove("predicate_sql");
    let mut all = session
        .execute(
            "build_query_design",
            json!({
                "document_revision": revision,
                "draft": draft,
            }),
        )
        .unwrap();
    assert_eq!(all["draft"]["predicate_sql"], "");
    let mut draft = all["draft"].take();
    draft["predicate_sql"] = json!("distinct top 1");
    let built = session
        .execute(
            "build_query_design",
            json!({
                "document_revision": revision,
                "draft": draft,
            }),
        )
        .unwrap();
    assert_eq!(built["draft"]["predicate_sql"], "DISTINCT TOP 1");
    let inspected = session
        .execute(
            "inspect_query",
            json!({
                "document_revision": revision,
                "sql": built["sql"],
            }),
        )
        .unwrap();
    let result = session
        .execute(
            "run_query",
            json!({
                "document_revision": revision,
                "query_id": inspected["query_id"],
            }),
        )
        .unwrap();
    let rows = result["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0][0]["text"], "3");
    assert!(!session.saves.is_busy());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!tablecraft_runtime::journal_path(&path).exists());
}

#[test]
fn malformed_predicates_never_replace_the_checked_design_or_grant_native_authority() {
    let before = mutation_fixture::database();
    let (_directory, path, mut session) = opened(&before);
    let revision = session.revision.unwrap();
    let imported = session
        .execute(
            "import_query_design",
            json!({
                "document_revision": revision,
                "sql": "SELECT Id FROM Items",
            }),
        )
        .unwrap();
    for predicate in [
        "TOP 0",
        "TOP 101 PERCENT",
        "TOP 1 1 --",
        "DISTINCT DISTINCTROW",
        "TOP 1 1 FROM Items; DELETE FROM Items; SELECT",
    ] {
        let draft = json!({
            "predicate_sql": predicate,
            "sources": [{ "id": 1, "table": "Items" }],
            "joins": [],
            "columns": [{
                "expression": { "kind": "field", "source_id": 1, "column": "Id" },
            }],
        });
        let rejected = session.execute(
            "build_query_design",
            json!({
                "document_revision": revision,
                "draft": draft,
            }),
        );
        assert!(rejected.is_err(), "{predicate}");
    }
    let native_override = json!({
        "document_revision": revision,
        "draft": {
            "predicate_sql": "TOP 1",
            "native_flags": 16,
            "sources": [],
            "joins": [],
            "columns": [],
        },
    });
    assert!(requests::validate("build_query_design", &native_override).is_err());
    assert!(
        session
            .execute("build_query_design", native_override)
            .is_err()
    );
    let rebuilt = session
        .execute(
            "rebuild_query_design",
            json!({
                "document_revision": revision,
                "design_id": imported["design_id"],
            }),
        )
        .unwrap();
    assert_eq!(rebuilt["sql"], imported["sql"]);
    assert!(!session.saves.is_busy());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!tablecraft_runtime::journal_path(&path).exists());
}
