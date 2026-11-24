//! Existing joined definitions use actual SQL reviews, same-ID saves and guarded reopening.
use super::{call, witness};
use crate::session::acceptance::saved_query_support::{at, opened_with_clock, saved_arguments};
use crate::{
    actor::Actor,
    permissions::Permissions,
    session::tests::{acknowledge, save, terminal},
};
use serde_json::json;
use std::fs;
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete, relational_select as relations, replacement,
    replacement::definition::{self as definition, Body},
    select, update,
};

const JOINED_SQL: &str = "SELECT [l].[Id] AS [Key], [r].[Score] AS [Amount] FROM [Items] AS [l] INNER JOIN [Changes] AS [r] ON [l].[Id] = [r].[Id] ORDER BY [Key] DESC";
const TABLES: &[relations::Table<'_>] = &[
    relations::Table {
        name: "Items",
        alias: Some("l"),
    },
    relations::Table {
        name: "Changes",
        alias: Some("r"),
    },
];
const JOINS: &[relations::Join<'_>] = &[relations::Join {
    left: "l",
    right: "r",
    kind: 1,
    condition: "([l].[Id] = [r].[Id])",
}];
const COLUMNS: &[select::Projection<'_>] = &[
    select::Projection {
        expression: "[l].[Id]",
        alias: Some("Key"),
    },
    select::Projection {
        expression: "[r].[Score]",
        alias: Some("Amount"),
    },
];
const SORT: &[select::Sort<'_>] = &[select::Sort {
    expression: "[Key]",
    direction: Some("D"),
}];

fn joined(created: LegacyDateTime) -> relations::Request<'static> {
    relations::Request {
        destination: "Target",
        tables: TABLES,
        joins: JOINS,
        flags: 0,
        top: None,
        parameters: &[],
        projections: COLUMNS,
        selection: None,
        group_by: &[],
        having: None,
        order_by: SORT,
        captured_at: created,
    }
}

fn proposed(delete: bool) -> &'static str {
    if delete {
        "DELETE FROM [Items]"
    } else {
        JOINED_SQL
    }
}

fn fixture(delete: bool) -> replacement::Source {
    let source = relations::source(relations::Case::DistinctTables);
    let created = LegacyDateTime::from_ole_days(-2.5).unwrap();
    let before = if delete {
        relations::after(&source.before, source.native_query_id, joined(created))
    } else {
        update::after(
            &source.before,
            source.native_query_id,
            update::Request {
                destination: "Target",
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: &[update::Assignment {
                    target: "[Score]",
                    expression: "77",
                }],
                selection: None,
                captured_at: created,
            },
        )
    };
    let body = if delete {
        Body::Delete(delete::Request {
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
        Body::RelationalSelect(joined(created))
    };
    let expected = definition::after(&before, source.native_query_id, body, at());
    replacement::Source {
        before,
        expected,
        native_query_id: source.native_query_id,
    }
}

#[test]
fn actual_existing_sql_reviews_preserve_object_and_native_identity_across_joined_body_changes() {
    for delete in [false, true] {
        let source = fixture(delete);
        let (_directory, path, mut session, clock) = opened_with_clock(&source.before);
        let revision = session.revision.unwrap();
        let target = saved_arguments(&session, "Target");
        let object_id = target["object_id"].clone();
        let draft = session
            .execute("inspect_query_sql", target.clone())
            .unwrap();
        assert_eq!(draft["eligibility"], "QualifiedQueryBody");
        assert_eq!(clock.calls(), 0);
        let mut arguments = target;
        arguments["original_sql"] = draft["sql"].clone();
        arguments["proposed_sql"] = json!(proposed(delete));
        let mut wrong = arguments.clone();
        wrong["object_id"] = saved_arguments(&session, "Saved")["object_id"].clone();
        assert_ne!(wrong["object_id"], object_id);
        assert!(session.execute("review_query_sql", wrong).is_err());
        assert_eq!(clock.calls(), 0);
        assert_eq!(fs::read(&path).unwrap(), source.before);
        assert!(!journal_path(&path).exists());

        let review = session.execute("review_query_sql", arguments).unwrap();
        assert_eq!(review["native_id"], source.native_query_id);
        assert_eq!(review["object_id"], object_id);
        assert_eq!(review["changed"], true);
        assert_eq!(clock.calls(), 1);
        assert!(
            session.query.is_none(),
            "saving a definition does not prepare a row action"
        );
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
        assert_eq!(session.revision, Some(revision));
        assert_eq!(fs::read(&path).unwrap(), source.expected);
        assert_eq!(clock.calls(), 1);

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
        fs::write(&path, &source.expected).unwrap();
        acknowledge(&mut session, id, &path);
        assert!(session.revision.unwrap() > revision);
        let fresh = saved_arguments(&session, "Target");
        assert_eq!(fresh["object_id"], object_id);
        let inspected = session.execute("inspect_query_sql", fresh.clone()).unwrap();
        assert_eq!(inspected["eligibility"], "QualifiedQueryBody");
        let mut stale = fresh.clone();
        stale["document_revision"] = json!(revision);
        stale["original_sql"] = inspected["sql"].clone();
        stale["proposed_sql"] = json!("SELECT 66 AS [Another]");
        assert!(session.execute("review_query_sql", stale).is_err());
        assert_eq!(clock.calls(), 1);
        assert!(session.query.is_none());
        assert!(!journal_path(&path).exists());
        if delete {
            assert!(session.execute("run_saved_query", fresh).is_err());
        } else {
            let result = session.execute("run_saved_query", fresh).unwrap();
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
            assert_eq!(actual, [["3", "300"], ["1", "100"]]);
        }
        assert_eq!(clock.calls(), 1);
        assert_eq!(fs::read(&path).unwrap(), source.expected);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn readonly_actor_review_cannot_grant_joined_query_writes() {
    let source = fixture(false);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("readonly.accdb");
    fs::write(&path, &source.before).unwrap();
    let actor = Actor::start(directory.path().to_path_buf(), Permissions::default()).unwrap();
    let opened = call(&actor, "open_database", json!({"path": path})).await;
    let catalog = &opened["catalog"];
    let query = catalog["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|query| query["name"] == "Target")
        .unwrap();
    let target = json!({"document_revision": catalog["document_revision"], "object_id": query["object_id"], "name": "Target"});
    let draft = call(&actor, "inspect_query_sql", target.clone()).await;
    let mut arguments = target;
    arguments["original_sql"] = draft["sql"].clone();
    arguments["proposed_sql"] = json!(JOINED_SQL);
    let review = call(&actor, "review_query_sql", arguments).await;
    assert_eq!(review["native_id"], source.native_query_id);
    let forged = actor
        .execute(
            "apply_query_sql".into(),
            json!({"review_id": review["review_id"], "allow_application_write": true}),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        forged,
        "unknown field `allow_application_write`, expected `review_id`"
    );
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
    let denied = actor
        .execute(
            "apply_query_sql".into(),
            json!({"review_id": review["review_id"]}),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        denied,
        "This operation requires the trusted startup grant --allow-application-write; tool arguments cannot enable it"
    );
    // This handle is an actual definition review. The wrong-route attempt tests
    // the trusted process grant before dispatch, not an issued row-deletion cap.
    let denied = actor
        .execute(
            "apply_query_delete".into(),
            json!({"review_id": review["review_id"]}),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert_eq!(
        denied,
        "This operation requires the trusted startup grant --allow-data-write; tool arguments cannot enable it"
    );
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
}
