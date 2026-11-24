//! Actual New Save and Save As preserve mixed native QueryDefs without running them.
use super::{failures, local_select::complete, name, opened_source, raw, saved, scratch, sql};
use crate::workspace::test_support::{finish_reads, finish_schema_save};
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use std::fs;
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::{SaveOutcome, SaveQueryChange, SavedQueryBodyKind, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete, local_select::Case, replacement::bystanders, select,
};
use tablecraft_ui::ObjectKind;

const AUTHORED_DELETE: &str = " PARAMETERS [Floor] LONG;\n DELETE [Items].* FROM [Items] \
    WHERE [Items].[Id] >= [Floor]; -- retain dirty original\n";
const PARAMETERS: &[select::Parameter<'_>] = &[select::Parameter {
    name: "Floor",
    native_type: 4,
    length: None,
}];
const TARGETS: &[&str] = &["[Items].*"];

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

#[test]
fn scratch_naming_cancel_then_actual_ok_grows_memo_and_preserves_mixed_querydefs() {
    let expression = format!("Len('{}')", "Opaque selected text ".repeat(260));
    let projections = [select::Projection {
        expression: &expression,
        alias: Some("Length"),
    }];
    let request = select::Request {
        destination: "Created",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections: &projections,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: date(),
    };
    let original = select::source(Case::Ordinary, request);
    let opaque = "SELECT [Id] FROM [Items] /* literal bystander */ ".repeat(130);
    let before = bystanders::known_cohort(&original.before, original.native_query_id, &opaque);
    // Seven literal bystander identities consume the raw fixture's next seven
    // IDs. The expected allocation is independent of every native review/receipt.
    let expected_id = original.native_query_id.checked_add(7).unwrap();
    let expected = select::after(&before, expected_id, request);
    assert!(expected.len() > before.len());
    let source = raw::Source {
        before,
        expected,
        native_query_id: expected_id,
    };
    let (_directory, path, source, clock, mut harness) = opened_source(source);
    scratch(&mut harness);
    let authored = format!(" SELECT {expression} AS [Length] FROM [Items]; -- keep authored SQL\n");
    sql(&mut harness, &authored);
    let old = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&old));
    assert_eq!(harness.state().state.sql, authored);
    assert_eq!(clock.calls(), 0);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().state.parameter_prompt_open());

    name(&mut harness, false);
    complete(&mut harness, &path, &source, &clock, &old);
    let target = harness.state().state.selected_saved_target().unwrap();
    assert_eq!(target.name, "Created");
    let (baseline, proposed, _, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!((baseline, proposed), (authored.as_str(), authored.as_str()));
    assert!(!harness.state().state.saved_query_sql_dirty());
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().state.parameter_prompt_open());
    assert!(harness.state().state.query_data.is_none());
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.expected);
}

#[test]
fn saved_delete_save_as_keeps_dirty_original_epoch_and_actual_new_identity_among_bystanders() {
    let request = delete::Request {
        destination: "Created",
        table: "Items",
        source_alias: None,
        parameters: PARAMETERS,
        targets: Some(TARGETS),
        distinct_row: false,
        selection: Some("([Items].[Id] >= [Floor])"),
        captured_at: date(),
    };
    let original = delete::source(Case::Ordinary, request);
    let opaque = "SELECT [Id] FROM [Items] /* unchanged opaque bystander */ ".repeat(130);
    let before = bystanders::known_cohort(&original.before, original.native_query_id, &opaque);
    let expected_id = original.native_query_id.checked_add(7).unwrap();
    let expected = delete::after(&before, expected_id, request);
    let source = raw::Source {
        before,
        expected,
        native_query_id: expected_id,
    };
    let (_directory, path, source, clock, mut harness) = opened_source(source);
    saved(&mut harness, "Saved");
    sql(&mut harness, AUTHORED_DELETE);
    let original_tab = harness.state().state.active_object().unwrap();
    let epoch = harness.state().state.saved_query_sql().unwrap().2;
    assert!(harness.state().state.saved_query_sql_dirty());
    name(&mut harness, true);
    failures::begin_review(&mut harness);
    let (generation, review, capability) = failures::review(&harness);
    assert_eq!(review.native_id, expected_id);
    assert_eq!(review.body_kind, SavedQueryBodyKind::Delete);
    assert_eq!(capability.reopen_witness().native_query_id(), expected_id);
    assert_eq!(
        capability.reopen_witness().body_kind(),
        SavedQueryBodyKind::Delete
    );
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().state.parameter_prompt_open());

    harness
        .state_mut()
        .start_reviewed_query_creation(generation, review, capability);
    let completed = failures::report(&harness);
    assert!(matches!(completed.outcome, SaveOutcome::Saved { receipt }
        if receipt.query_change == Some(SaveQueryChange::Created)
            && receipt.schema_change.is_none()
            && receipt.matched_rows.is_none()
            && receipt.changed_rows.is_none()));
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    harness.state_mut().poll_saves();
    finish_schema_save(&mut harness);
    let created = harness.state().state.active_object().unwrap();
    assert_ne!(created.id, original_tab.id);
    assert!(created.target.document_revision > original_tab.target.document_revision);
    assert!(
        matches!(&created.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Created")
    );
    assert!(!harness.state().state.object_tab_is_current(&original_tab));
    let target = harness.state().state.selected_saved_target().unwrap();
    assert!(
        harness
            .state()
            .state
            .saved_query_uses_inert_sql_view(target)
    );
    let (baseline, proposed, _, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!((baseline, proposed), (AUTHORED_DELETE, AUTHORED_DELETE));
    assert!(!harness.state().state.saved_query_sql_dirty());
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().state.parameter_prompt_open());
    assert!(!harness.state().editing.has_save());
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
    assert_eq!(clock.calls(), 1);

    let parked = harness
        .state()
        .state
        .object_tabs()
        .into_iter()
        .find(|tab| tab.id == original_tab.id)
        .unwrap();
    harness.state_mut().activate_object(parked);
    finish_reads(&mut harness);
    let (_, proposed, actual_epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!((proposed, actual_epoch), (AUTHORED_DELETE, epoch));
    assert!(harness.state().state.saved_query_sql_dirty());
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().state.parameter_prompt_open());
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
}
