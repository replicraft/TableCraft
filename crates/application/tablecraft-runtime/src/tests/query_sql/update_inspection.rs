//! Actual worker SQL inspection displays UPDATE without retrieval or mutation authority.
use super::{Command, Error, QuerySqlEligibility, Response, SavedQueryTarget, Worker, request};
use std::sync::Arc;
use tablecraft_access::{NativeSavedReadError, SavedReadError};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::{Clock, ClockReading};
use tablecraft_sql::{ParseLimits, parse_query, query::Statement};
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{local_select::Case, update as raw},
    support::expressions::clock::CountingClock,
};

#[test]
fn saved_update_sql_view_is_inert_source_bound_and_unavailable_for_save_or_saved_run() {
    let parameters = [raw::Parameter {
        name: "User Name",
        native_type: 10,
        length: None,
    }];
    let assignments = [
        raw::Assignment {
            target: "[Items].[Id]",
            expression: "'foo'",
        },
        raw::Assignment {
            target: "[Table2].[col1]",
            expression: "[User Name]",
        },
    ];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "StoredUpdate",
            table: "Items",
            source_alias: None,
            parameters: &parameters,
            assignments: &assignments,
            selection: Some("[Table2].[col1] IS NOT NULL"),
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let mut before = source.expected;
    // Independent raw user DATA page8 is deliberately unreadable. Definition
    // inspection must neither scan it nor try native mutation qualification.
    before[8 * 4096] = 0;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("stored-update.accdb");
    std::fs::write(&path, &before).unwrap();
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let clock = Arc::new(CountingClock::new(reading));
    // NO_CLONE: The real worker owns the clock provider while assertions retain
    // the same observer across inspection and refused retrieval requests.
    let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
    let Response::Opened {
        document_revision,
        queries,
        ..
    } = request(
        &worker,
        Command::Open {
            // NO_CLONE: The command owns its path while the test retains its file witness.
            path: path.clone(),
            password: String::new(),
        },
    )
    .unwrap()
    else {
        panic!("actual native metadata");
    };
    let query = queries
        .into_iter()
        .find(|query| query.name == "StoredUpdate")
        .unwrap();
    let target = SavedQueryTarget {
        document_revision,
        object_id: query.object_id,
        name: query.name,
    };
    let Response::QuerySqlDraft { draft } = request(
        &worker,
        Command::InspectQuerySqlDraft {
            // NO_CLONE: Each asynchronous command owns its identity; later stale/run
            // controls retain this independent source-bound target.
            target: target.clone(),
        },
    )
    .unwrap() else {
        panic!("inert UPDATE SQL draft");
    };
    assert_eq!(draft.target, target);
    assert_eq!(draft.eligibility, QuerySqlEligibility::Unavailable);
    assert_eq!(draft.body_kind, crate::SavedQueryBodyKind::Update);
    let sql = draft.sql.unwrap();
    let parsed = parse_query(&sql, ParseLimits::default()).unwrap();
    let expected = parse_query(
        "PARAMETERS [User Name] TEXT; UPDATE [Items] SET [Items].[Id] = 'foo', \
         [Table2].[col1] = [User Name] WHERE [Table2].[col1] IS NOT NULL;",
        ParseLimits::default(),
    )
    .unwrap();
    assert_eq!(parsed.query(), expected.query());
    assert!(matches!(parsed.query().statement, Statement::Update(_)));
    assert!(matches!(
        request(
            &worker,
            Command::RunSavedQuery {
                options: Default::default(),
                // NO_CLONE: The retrieval request consumes its identity; stale controls
                // and unchanged-source assertions retain the original target owner.
                target: target.clone(),
                parameters: Vec::new(),
            }
        ),
        Err(Error::Saved(NativeSavedReadError::Reconstruction(
            SavedReadError::Unsupported
        )))
    ));
    for object_stale in [false, true] {
        // NO_CLONE: Two independent refused commands require separate exact
        // identity inputs; the valid target remains the comparison witness.
        let mut stale = target.clone();
        if object_stale {
            stale.object_id += 1;
        } else {
            stale.document_revision += 1;
        }
        assert!(matches!(
            request(&worker, Command::InspectQuerySqlDraft { target: stale }),
            Err(Error::StaleSavedQuery)
        ));
    }
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!crate::journal_path(&path).exists());
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}
