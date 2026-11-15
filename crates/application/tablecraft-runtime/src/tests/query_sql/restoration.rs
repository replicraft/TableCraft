//! Actual immutable native metadata observation, not a manufactured eligibility fact.
use super::{Command, Error, Response, SavedQueryTarget, Worker, opened, request};
use std::sync::Arc;
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::{Clock, ClockReading};
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{local_select::Case, select as raw},
    support::expressions::clock::CountingClock,
};

#[test]
fn actual_refresh_normalizes_parameter_aliases_without_clock_plan_scan_or_file_changes() {
    let parameters = [raw::Parameter {
        name: "Minimum",
        native_type: 4,
        length: None,
    }];
    let projections = [raw::Projection {
        expression: "[Id]",
        alias: Some("Result"),
    }];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            // The real source already retains Saved and Empty; append a distinct
            // QueryDef so metadata observation has one unambiguous native owner.
            destination: "RestoredCanonical",
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &parameters,
            projections: &projections,
            selection: Some("[Id] >= [Minimum]"),
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("actual.accdb");
    std::fs::write(&path, &source.expected).unwrap();
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let clock = Arc::new(CountingClock::new(reading));
    // NO_CLONE: The real Worker and independent assertion share one clock provider.
    let worker = Worker::with_query_clock(|| {}, Arc::clone(&clock) as Arc<dyn Clock>);
    let Response::Opened {
        document_revision,
        queries,
        ..
    } = request(
        &worker,
        Command::Open {
            path: path.clone(),
            password: String::new(),
        },
    )
    .unwrap()
    else {
        panic!("actual native source");
    };
    let query = queries
        .into_iter()
        .find(|query| query.name == "RestoredCanonical")
        .unwrap();
    let target = SavedQueryTarget {
        document_revision,
        object_id: query.object_id,
        name: query.name,
    };
    for (original, expected) in [
        (
            "PARAMETERS [Minimum] INT; SELECT [Id] AS [Result] FROM [Items] WHERE [Id] >= [Minimum]",
            true,
        ),
        (
            "PARAMETERS [Minimum] LONG; SELECT [Id] AS [Result] FROM [Items] WHERE [Id] > [Minimum]",
            false,
        ),
        (
            "PARAMETERS [Minimum] DOUBLE; SELECT [Id] AS [Result] FROM [Items] WHERE [Id] >= [Minimum]",
            false,
        ),
    ] {
        let Response::RestoredQuerySqlDraft {
            draft,
            baseline_matches,
        } = request(
            &worker,
            Command::InspectRestoredQuerySqlDraft {
                target: target.clone(),
                original_sql: original.into(),
            },
        )
        .unwrap()
        else {
            panic!("real metadata-only semantic observation");
        };
        assert_eq!(baseline_matches, expected);
        assert_eq!(draft.target, target);
        assert!(draft.sql.unwrap().contains("LONG"));
        assert_eq!(clock.calls(), 0);
        assert_eq!(std::fs::read(&path).unwrap(), source.expected);
        assert!(!crate::journal_path(&path).exists());
    }
    let mut stale = target;
    stale.document_revision += 1;
    assert!(matches!(
        request(
            &worker,
            Command::InspectRestoredQuerySqlDraft {
                target: stale,
                original_sql: "SELECT 1".into(),
            }
        ),
        Err(Error::StaleSavedQuery)
    ));
    assert_eq!(clock.calls(), 0);
}

#[test]
fn malformed_authored_original_is_not_replaced_with_actual_stored_sql() {
    let source = tablecraft_testkit::fixtures::access::saved_queries::creation::source(
        "Created",
        "Answer",
        99,
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    let (_directory, path, worker, target) = opened(&source.before);
    assert!(
        request(
            &worker,
            Command::InspectRestoredQuerySqlDraft {
                target,
                original_sql: "SELECT IIf(".into(),
            }
        )
        .is_err()
    );
    assert_eq!(std::fs::read(&path).unwrap(), source.before);
    assert!(!crate::journal_path(&path).exists());
}
