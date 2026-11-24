//! Actual MCP multi-SET save swaps old carriers and retires the issued review.
use crate::session::tests::{acknowledge, opened, save};
use serde_json::json;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::multi_column_updates::{
    self as raw, Assignment::Set, Change,
};

#[test]
fn mixed_swap_uses_original_frame_then_acknowledges_and_reads_without_reexecution() {
    let source = raw::source();
    let expected = raw::after(
        &source,
        &[Change {
            root: 0,
            score: Set(Some(25)),
            amount: Set(Some(170_000)),
        }],
    );
    let (_directory, path, mut session) = opened(&source.before);
    let revision = session.revision.unwrap();
    let inspected = session
        .execute(
            "inspect_query",
            json!({
                "document_revision": revision,
                "sql": "UPDATE Table1 SET Score=CLng(Amount),Amount=CCur(Score) WHERE ID=1"
            }),
        )
        .unwrap();
    let review = session
        .execute(
            "review_query_update",
            json!({
                "document_revision": revision,
                "query_id": inspected["query_id"]
            }),
        )
        .unwrap();
    assert_eq!(review["matched_rows"], 1);
    assert_eq!(review["changed_rows"], 1);
    assert_eq!(std::fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
    let id = save(&mut session, "apply_query_update", review);
    assert_eq!(std::fs::read(&path).unwrap(), expected);
    acknowledge(&mut session, id, &path);
    assert!(!journal_path(&path).exists());
    assert!(
        session
            .execute(
                "review_query_update",
                json!({
                    "document_revision": session.revision.unwrap(),
                    "query_id": inspected["query_id"]
                })
            )
            .is_err()
    );

    let revision = session.revision.unwrap();
    let read = session
        .execute(
            "inspect_query",
            json!({
                "document_revision": revision,
                "sql": "SELECT ID,Score,IIf(IsNull(Amount),NULL,CLng(Nz(Amount,0)*10000)) AS ScaledAmount FROM Table1 ORDER BY ID"
            }),
        )
        .unwrap();
    let rows = session
        .execute(
            "run_query",
            json!({
                "document_revision": revision, "query_id": read["query_id"]
            }),
        )
        .unwrap();
    assert_eq!(rows["rows"].as_array().unwrap().len(), 3);
    assert_eq!(rows["rows"][0][1]["text"], "25");
    assert_eq!(rows["rows"][0][2]["text"], "170000");
    assert_eq!(rows["rows"][1][1]["semantics"]["is_null"], true);
    assert_eq!(rows["rows"][1][2]["semantics"]["is_null"], true);
    assert_eq!(rows["rows"][2][1]["text"], "20");
    assert_eq!(std::fs::read(&path).unwrap(), expected);

    let late = session.execute("inspect_query", json!({
        "document_revision": revision,
        "sql": "UPDATE Table1 SET Score=Score+1,Amount=CCur(1/(Score-20)) WHERE Score IS NOT NULL"
    })).unwrap();
    let error = session
        .execute(
            "review_query_update",
            json!({
                "document_revision": revision, "query_id": late["query_id"]
            }),
        )
        .unwrap_err();
    assert!(error.contains("division by zero"), "{error}");
    assert_eq!(std::fs::read(&path).unwrap(), expected);
    assert!(!journal_path(&path).exists());
    assert!(!session.saves.is_busy());
}
