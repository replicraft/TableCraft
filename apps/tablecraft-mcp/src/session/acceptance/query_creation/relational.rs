//! Real MCP session creation and explicit joined retrieval share the normal runtime.
use super::super::saved_query_support::{at, opened_with_clock, saved_arguments};
use super::date;
use crate::session::{
    save::Reopen,
    tests::{acknowledge, save},
};
use serde_json::json;
use std::fs;
use tablecraft_runtime::{SavedQueryBodyKind, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::relational_select as raw;

#[test]
fn actual_joined_creation_ack_reopen_and_explicit_run_preserve_complete_native_data() {
    let source = raw::source(raw::Case::DistinctTables);
    let (_directory, path, mut session, clock) = opened_with_clock(&source.before);
    let revision = session.revision.unwrap();
    let review = session
        .execute(
            "review_query_creation",
            json!({
                "document_revision": revision,
                "draft_revision": 73,
                "sql": "SELECT [l].[Id] AS [Key], [r].[Score] AS [Amount] FROM [Items] AS [l] INNER JOIN [Changes] AS [r] ON [l].[Id] = [r].[Id];",
                "destination": "Created",
            }),
        )
        .unwrap();
    assert_eq!(review["native_id"], source.native_query_id);
    assert_eq!(review["origin"]["kind"], "authored");
    assert_eq!(review["origin"]["draft_revision"], 73);
    assert_eq!(date(&review), at());
    assert_eq!(clock.calls(), 1);
    assert!(
        session.query.is_none(),
        "definition Save does not inspect a row action"
    );
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());

    let expected = raw::original::expected(&source, "Created", at());
    let id = save(&mut session, "apply_query_creation", review);
    let Some(Reopen::QueryCreation(witness)) = session
        .active_save
        .as_ref()
        .and_then(|active| active.witness.as_ref())
    else {
        panic!("actual completed creation must retain its issued reopen witness");
    };
    assert_eq!(witness.native_query_id(), source.native_query_id);
    assert_eq!(witness.body_kind(), SavedQueryBodyKind::Read);
    assert_eq!(session.revision, Some(revision));
    assert_eq!(fs::read(&path).unwrap(), expected);
    assert_eq!(clock.calls(), 1);
    acknowledge(&mut session, id, &path);
    assert!(session.revision.unwrap() > revision);
    assert_eq!(clock.calls(), 1);
    assert!(session.query.is_none());
    assert!(!journal_path(&path).exists());

    let arguments = saved_arguments(&session, "Created");
    let result = session.execute("run_saved_query", arguments).unwrap();
    let actual: Vec<_> = result["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            row.as_array()
                .unwrap()
                .iter()
                .map(|cell| cell["text"].as_str().unwrap())
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(actual, [["1", "100"], ["3", "300"]]);
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), expected);
    assert!(!journal_path(&path).exists());
}
