//! Actual DELETE Save/Save As is inert; explicit Run acquires a separate action.
use super::{
    accept_name, failures,
    local_select::{Expected, assert_result},
    name, opened_source, raw, saved, scratch, sql,
};
use crate::workspace::{
    Desktop,
    test_support::{finish_reads, finish_schema_save},
};
use egui::{Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use std::{fs, path::Path};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::{SavedQueryBodyKind, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as delete_raw, local_select::Case, select,
};
use tablecraft_ui::{ObjectKind, ObjectTarget, SavedQuerySqlEligibility};

const AUTHORED: &str = " PARAMETERS [Floor] LONG;\n DELETE [Items].* FROM [Items] \
    WHERE [Items].[Id] >= [Floor]; -- retain authored spelling\n";
const PARAMETERS: &[select::Parameter<'_>] = &[select::Parameter {
    name: "Floor",
    native_type: 4,
    length: None,
}];
const TARGETS: &[&str] = &["[Items].*"];

fn request(destination: &str, date: f64) -> delete_raw::Request<'_> {
    delete_raw::Request {
        destination,
        table: "Items",
        source_alias: None,
        parameters: PARAMETERS,
        targets: Some(TARGETS),
        distinct_row: false,
        selection: Some("([Items].[Id] >= [Floor])"),
        captured_at: LegacyDateTime::from_ole_days(date).unwrap(),
    }
}

fn source(case: Case) -> raw::Source {
    let source = delete_raw::source(case, request("Created", 45000.5));
    raw::Source {
        before: source.before,
        expected: source.expected,
        native_query_id: source.native_query_id,
    }
}

fn image(path: &Path, expected: &[u8]) {
    let actual = fs::read(path).unwrap();
    assert_eq!(actual.len(), expected.len(), "full native image length");
    let first = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(first.is_none(), "first differing native byte {first:?}");
    assert!(!journal_path(path).exists());
}

fn assert_saved_delete(harness: &Harness<'_, Desktop>, authored: &str) {
    let state = &harness.state().state;
    let target = state.selected_saved_target().unwrap();
    assert_eq!(target.name, "Created");
    let (baseline, proposed, _, eligibility) = state.saved_query_sql().unwrap();
    assert_eq!((baseline, proposed), (authored, authored));
    assert_eq!(eligibility, SavedQuerySqlEligibility::QualifiedQueryBody);
    assert!(state.saved_query_uses_inert_sql_view(target));
    assert!(!state.can_run_saved_query(target, &[]));
    assert!(state.can_edit_saved_query_sql());
    assert!(!state.saved_query_sql_dirty());
    assert!(!state.query_action_dialog_open());
    assert!(!state.parameter_prompt_open());
    assert!(!harness.state().editing.has_save());
}

fn decline_run(harness: &mut Harness<'_, Desktop>) {
    let epoch = harness.state().state.saved_query_sql().unwrap().2;
    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(harness);
    assert!(harness.state().state.parameter_prompt_open());
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().editing.has_save());
    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(harness);
    harness
        .get_by_role_and_label(Role::TextInput, "Floor")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(egui::Event::Text("2".into()));
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Button, "OK")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(harness);
    assert!(harness.state().state.query_action_dialog_open());
    let declined = harness
        .state()
        .editing
        .query_action_review
        .as_ref()
        .unwrap()
        .0;
    harness
        .get_by_role_and_label(Role::Button, "No")
        .click_accesskit();
    harness.run_steps(2);
    harness.state_mut().apply_query_action(declined);
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().editing.has_save());
    assert_eq!(harness.state().state.saved_query_sql().unwrap().2, epoch);
}

#[test]
fn scratch_delete_name_cancel_then_real_capability_save_and_run_cancel_no_keep_rows() {
    for case in [Case::Ordinary, Case::MissingStorage] {
        let (_directory, path, source, clock, mut harness) = opened_source(source(case));
        scratch(&mut harness);
        sql(&mut harness, AUTHORED);
        let scratch_tab = harness.state().state.active_object().unwrap();
        name(&mut harness, false);
        harness
            .get_by_role_and_label(Role::Button, "Cancel")
            .click_accesskit();
        harness.run_steps(2);
        assert_eq!(harness.state().state.sql, AUTHORED);
        assert_eq!(clock.calls(), 0);
        image(&path, &source.before);
        name(&mut harness, false);
        failures::begin_review(&mut harness);
        let (generation, review, capability) = failures::review(&harness);
        assert_eq!(review.body_kind, SavedQueryBodyKind::Delete);
        assert_eq!(review.native_id, source.native_query_id);
        assert_eq!(
            capability.reopen_witness().body_kind(),
            SavedQueryBodyKind::Delete
        );
        assert_eq!(
            capability.reopen_witness().native_query_id(),
            source.native_query_id
        );
        harness
            .state_mut()
            .start_reviewed_query_creation(generation, review, capability);
        finish_schema_save(&mut harness);
        assert_saved_delete(&harness, AUTHORED);
        let created = harness.state().state.active_object().unwrap();
        assert_eq!(created.id, scratch_tab.id);
        assert!(created.target.document_revision > scratch_tab.target.document_revision);
        image(&path, &source.expected);
        assert_eq!(clock.calls(), 1);
        decline_run(&mut harness);
        image(&path, &source.expected);
        assert_eq!(clock.calls(), 1);
        harness.state_mut().open_object(ObjectTarget {
            document_revision: created.target.document_revision,
            kind: ObjectKind::Table {
                name: "Items".into(),
            },
        });
        finish_reads(&mut harness);
        let rows = if matches!(case, Case::MissingStorage) {
            &[&[Some("1"), Some("10")][..]][..]
        } else {
            &[
                &[Some("1"), Some("10")][..],
                &[Some("2"), Some("20")][..],
                &[Some("3"), Some("30")][..],
            ][..]
        };
        assert_result(
            &mut harness,
            &Expected {
                columns: &["Id", "Score"],
                rows,
            },
        );
    }
}

#[test]
fn saved_read_save_as_delete_retains_parked_dirty_original_owner_and_authored_epoch() {
    let (_directory, path, source, clock, mut harness) = opened_source(source(Case::Ordinary));
    saved(&mut harness, "Saved");
    sql(&mut harness, AUTHORED);
    let old = harness.state().state.active_object().unwrap();
    let epoch = harness.state().state.saved_query_sql().unwrap().2;
    name(&mut harness, true);
    accept_name(&mut harness);
    finish_schema_save(&mut harness);
    assert_saved_delete(&harness, AUTHORED);
    assert_ne!(harness.state().state.active_object().unwrap().id, old.id);
    image(&path, &source.expected);
    decline_run(&mut harness);
    image(&path, &source.expected);
    let parked = harness
        .state()
        .state
        .object_tabs()
        .into_iter()
        .find(|tab| tab.id == old.id)
        .unwrap();
    harness.state_mut().activate_object(parked);
    finish_reads(&mut harness);
    let (_, proposed, actual_epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!((proposed, actual_epoch), (AUTHORED, epoch));
    assert!(harness.state().state.saved_query_sql_dirty());
    assert_eq!(clock.calls(), 1);
}

#[test]
fn stored_delete_save_as_uses_actual_metadata_and_new_identity_without_running_source() {
    let old = delete_raw::source(Case::Ordinary, request("StoredDelete", -2.5));
    let expected_id = old.native_query_id + 1;
    let expected = delete_raw::after(&old.expected, expected_id, request("Created", 45000.5));
    let (_directory, path, source, clock, mut harness) = opened_source(raw::Source {
        before: old.expected,
        expected,
        native_query_id: expected_id,
    });
    let database = harness.state().state.database.as_ref().unwrap();
    let stored = database
        .queries
        .iter()
        .find(|query| query.name == "StoredDelete")
        .unwrap();
    let target = ObjectTarget {
        document_revision: database.document_revision,
        kind: ObjectKind::SavedQuery {
            object_id: stored.object_id,
            name: stored.name.clone(),
        },
    };
    harness.state_mut().open_saved_query_sql(target);
    finish_reads(&mut harness);
    let old_tab = harness.state().state.active_object().unwrap();
    let authored = harness
        .state()
        .state
        .saved_query_sql()
        .unwrap()
        .1
        .to_owned();
    let epoch = harness.state().state.saved_query_sql().unwrap().2;
    name(&mut harness, true);
    accept_name(&mut harness);
    finish_schema_save(&mut harness);
    assert_saved_delete(&harness, &authored);
    let created = harness.state().state.active_object().unwrap();
    assert_ne!(created.id, old_tab.id);
    image(&path, &source.expected);
    assert_eq!(clock.calls(), 1);
    let parked = harness
        .state()
        .state
        .object_tabs()
        .into_iter()
        .find(|tab| tab.id == old_tab.id)
        .unwrap();
    harness.state_mut().activate_object(parked);
    finish_reads(&mut harness);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, authored);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().2, epoch);
    assert!(!harness.state().state.saved_query_sql_dirty());
    image(&path, &source.expected);
}
