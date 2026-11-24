//! Actual MCP Session/clock and saved-target glue shared by saved-query journeys.
use crate::session::Session;
use serde_json::{Value, json};
use std::{path::PathBuf, sync::Arc};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::Worker;
use tablecraft_testkit::support::expressions::clock::CountingClock;

pub(super) fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

pub(super) fn opened_with_clock(
    before: &[u8],
) -> (tempfile::TempDir, PathBuf, Session, Arc<CountingClock>) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("update.accdb");
    std::fs::write(&path, before).unwrap();
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let clock = Arc::new(CountingClock::new(reading));
    // The real service's clock dependency is installed before any document,
    // review, actor or native resource exists. No response/capability is injected.
    let mut session = Session::new().unwrap();
    // NO_CLONE: The real worker and independent observer share one actual provider.
    let provider = Arc::clone(&clock);
    session.worker = Worker::with_query_clock(|| {}, provider);
    session
        .execute("open_database", json!({ "path": path }))
        .unwrap();
    assert_eq!(clock.calls(), 0);
    (directory, path, session, clock)
}

pub(super) fn saved_arguments(session: &Session, name: &str) -> Value {
    let query = session.catalog["queries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|query| query["name"] == name)
        .unwrap();
    json!({
        "document_revision": session.revision.unwrap(),
        "object_id": query["object_id"],
        "name": name,
    })
}
