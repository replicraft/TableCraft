//! Two additional body-family journeys reuse the actual existing desktop Save path.
use super::{Case, LegacyDateTime, SavedQueryBodyKind, replacement, save_journey};
use tablecraft_testkit::fixtures::access::saved_queries::creation::delete;

const DELETE_SQL: &str =
    " delete [Items].* from [Items] where NeverRunMe([Id]); -- authored delete\n";
const CONSTANT_SQL: &str = " select -17 as [Answer]; -- authored constant\n";

fn deleted<'a>() -> delete::Request<'a> {
    delete::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets: None,
        distinct_row: false,
        selection: None,
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

#[test]
fn actual_source_free_constant_to_delete_save_retains_native_identity_without_running_sql() {
    let targets = ["[Items].*"];
    let source = replacement::source(
        Case::Ordinary,
        replacement::Body::Constant {
            destination: "Target",
            alias: "Before",
            value: 42,
            captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
        },
        replacement::Body::Delete(delete::Request {
            targets: Some(&targets),
            selection: Some("NeverRunMe([Id])"),
            ..deleted()
        }),
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    save_journey(
        &source.before,
        &source.expected,
        DELETE_SQL,
        true,
        Some((source.native_query_id, SavedQueryBodyKind::Delete)),
    );
}

#[test]
fn actual_delete_to_constant_save_reacquires_read_eligibility_and_keeps_parked_owner() {
    let source = replacement::source(
        Case::Ordinary,
        replacement::Body::Delete(deleted()),
        replacement::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
        },
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    save_journey(
        &source.before,
        &source.expected,
        CONSTANT_SQL,
        false,
        Some((source.native_query_id, SavedQueryBodyKind::Read)),
    );
}
