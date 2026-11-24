//! A real declined/accepted mixed SET save retains authored and parked owners.
use super::{PARKED, assert_image, park_saved_sql, reviewed, run};
use crate::workspace::{
    query_design::tests::scratch,
    test_support::{finish_reads, finish_save, opened},
};
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use tablecraft_runtime::{SaveOutcome, journal_path};
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::multi_column_updates::{
    self as raw, Assignment::Set, Change,
};

#[test]
fn mixed_original_frame_set_no_yes_ack_reopens_without_losing_parked_sql() {
    let source = raw::source();
    let expected = raw::after(
        &source,
        &[Change {
            root: 0,
            score: Set(Some(18)),
            amount: Set(Some(170_000)),
        }],
    );
    let (_directory, path, before, mut harness) = opened(source.before);
    let (parked_id, parked_epoch) = park_saved_sql(&mut harness);
    scratch(&mut harness);
    run(&mut harness, "SELECT 99 AS Previous");
    let owner = harness.state().state.active_object().unwrap();
    let authored =
        " UPDATE Table1 SET Score=Score+1, Amount=CCur(Score) WHERE ID=1; -- original frame\n";
    let declined = reviewed(&mut harness, authored);
    assert_image(&std::fs::read(&path).unwrap(), &before);
    assert!(!journal_path(&path).exists());
    harness
        .get_by_role_and_label(Role::Button, "No")
        .click_accesskit();
    harness.run_steps(2);
    harness.state_mut().apply_query_action(declined);
    assert!(!harness.state().editing.has_save());
    assert!(harness.state().editing.query_action_review.is_none());
    assert_eq!(harness.state().state.sql, authored);
    assert_image(&std::fs::read(&path).unwrap(), &before);

    reviewed(&mut harness, authored);
    harness
        .get_by_role_and_label(Role::Button, "Yes")
        .click_accesskit();
    harness.run_steps(1);
    let report = finish_save(&mut harness);
    assert!(matches!(report.outcome, SaveOutcome::Saved { receipt }
        if receipt.matched_rows == Some(1) && receipt.changed_rows == Some(1)
            && receipt.schema_change.is_none()));
    assert!(harness.state().editing.has_save());
    harness
        .get_by_role_and_label(Role::Button, "Close")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    assert!(!harness.state().editing.has_save());
    assert_eq!(harness.state().state.sql, authored);
    assert!(harness.state().state.query_data.is_none());
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, owner.id);
    assert!(fresh.target.document_revision > owner.target.document_revision);
    assert_image(&std::fs::read(&path).unwrap(), &expected);
    assert!(!journal_path(&path).exists());
    run(
        &mut harness,
        "SELECT Score,CLng(Amount*10000) AS ScaledAmount FROM Table1 WHERE ID=1",
    );
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(data.rows[0][0].text, "18");
    assert_eq!(data.rows[0][1].text, "170000");

    let parked = harness
        .state()
        .state
        .object_tabs()
        .into_iter()
        .find(|tab| tab.id == parked_id)
        .unwrap();
    harness.state_mut().activate_object(parked);
    finish_reads(&mut harness);
    let (_, proposed, epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!((proposed, epoch), (PARKED, parked_epoch));
    assert!(harness.state().state.saved_query_sql_dirty());
    assert_image(&std::fs::read(&path).unwrap(), &expected);
}
