//! Trusted startup grants gate a real creation actor, not its inert review.
use crate::{actor::Actor, permissions::Permissions, tools};
use serde_json::{Value, json};
use std::time::{Duration, Instant};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::saved_queries::creation as raw;

async fn call(actor: &Actor, operation: &str, arguments: Value) -> Value {
    actor
        .execute(operation.into(), arguments, std::future::pending())
        .await
        .unwrap()
}

#[tokio::test(flavor = "current_thread")]
async fn readonly_review_cannot_apply_and_application_grant_does_not_grant_schema_writes() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("queries.accdb");
    let before = raw::source(
        "Created",
        "Answer",
        99,
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    )
    .before;
    std::fs::write(&path, &before).unwrap();
    let readonly = Actor::start(directory.path().to_path_buf(), Permissions::default()).unwrap();
    let catalog = call(
        &readonly,
        "open_database",
        json!({
            "path": path,
        }),
    )
    .await;
    let revision = catalog["catalog"]["document_revision"].as_u64().unwrap();
    let review = call(
        &readonly,
        "review_query_creation",
        json!({
            "document_revision": revision,
            "draft_revision": 1,
            "sql": "SELECT 99 AS Answer",
            "destination": "Created",
        }),
    )
    .await;
    let denied = readonly
        .execute(
            "apply_query_creation".into(),
            json!({
                "review_id": review["review_id"],
            }),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert!(denied.contains("--allow-application-write"));
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!journal_path(&path).exists());
    assert!(tools::definition("review_query_creation", Permissions::default()).is_some());
    assert!(tools::definition("review_stored_query_copy", Permissions::default()).is_some());
    assert!(tools::definition("apply_query_creation", Permissions::default()).is_none());

    let permissions = Permissions {
        application_write: true,
        ..Permissions::default()
    };
    let actor = Actor::start(directory.path().to_path_buf(), permissions).unwrap();
    assert!(tools::definition("apply_query_creation", permissions).is_some());
    let catalog = call(
        &actor,
        "open_database",
        json!({
            "path": path,
        }),
    )
    .await;
    let revision = catalog["catalog"]["document_revision"].as_u64().unwrap();
    assert!(
        actor
            .execute(
                "apply_query_creation".into(),
                json!({
                    "review_id": review["review_id"],
                }),
                std::future::pending()
            )
            .await
            .is_err(),
        "another session without the actual capability cannot import a numeric handle"
    );
    let forbidden = directory.path().join("forbidden.accdb");
    let denied = actor
        .execute(
            "create_database".into(),
            json!({
                "path": forbidden,
            }),
            std::future::pending(),
        )
        .await
        .unwrap_err();
    assert!(denied.contains("--allow-schema-write"));
    assert!(!forbidden.exists());
    let review = call(
        &actor,
        "review_query_creation",
        json!({
            "document_revision": revision,
            "draft_revision": 2,
            "sql": "SELECT 99 AS Answer",
            "destination": "Created",
        }),
    )
    .await;
    let bits = review["captured_at"]["ole_bits"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    let expected = raw::source(
        "Created",
        "Answer",
        99,
        LegacyDateTime::from_bits(bits).unwrap(),
    );
    let started = call(
        &actor,
        "apply_query_creation",
        json!({
            "review_id": review["review_id"],
        }),
    )
    .await;
    let id = started["save_id"].as_u64().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let report = call(
            &actor,
            "save_status",
            json!({
                "save_id": id,
            }),
        )
        .await;
        if report["status"] == "terminal" {
            assert_eq!(report["outcome"]["kind"], "saved", "{report}");
            assert_eq!(report["outcome"]["receipt"]["query_change"], "Created");
            break;
        }
        assert!(Instant::now() < deadline);
        tokio::task::yield_now().await;
    }
    let completed = call(
        &actor,
        "acknowledge_save",
        json!({
            "save_id": id,
        }),
    )
    .await;
    assert_eq!(completed["reopened"], true);
    assert_eq!(std::fs::read(&path).unwrap(), expected.expected);
    assert!(!journal_path(&path).exists());
}
