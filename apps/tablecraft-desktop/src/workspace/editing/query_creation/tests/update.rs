//! Actual UPDATE definition persistence is distinct from executing its action.
mod failures;
mod run;

use super::{
    accept_name,
    design::design,
    local_select::{Expected, assert_result},
    name, opened_source, raw, saved, scratch, sql,
};
use crate::workspace::{
    Desktop,
    test_support::{finish_reads, finish_schema_save},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::{fs, path::Path};
use tablecraft_builders::query::DesignOperation;
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{local_select::Case, update};
use tablecraft_ui::{ObjectKind, ObjectTab, ObjectTarget, SavedQuerySqlEligibility};

const AUTHORED: &str = " PARAMETERS [Floor] LONG;\n UPDATE [Items] SET [Items].[Id] = 77 \
    WHERE [Items].[Id] >= [Floor]; -- retain authored formatting\n";

fn source(case: Case, parameterized: bool) -> raw::Source {
    let parameters = [update::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let assignments = [update::Assignment {
        target: "[Items].[Id]",
        expression: "77",
    }];
    let source = update::source(
        case,
        update::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            parameters: if parameterized { &parameters } else { &[] },
            assignments: &assignments,
            selection: parameterized.then_some("([Items].[Id] >= [Floor])"),
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    raw::Source {
        before: source.before,
        expected: source.expected,
        native_query_id: source.native_query_id,
    }
}

fn assert_inert(harness: &mut Harness<'_, Desktop>, text: &str) -> ObjectTab {
    let state = &harness.state().state;
    let current = state.active_object().unwrap();
    assert!(
        matches!(&current.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Created")
    );
    let (original, authored, _, eligibility) = state.saved_query_sql().unwrap();
    assert_eq!(original, text);
    assert_eq!(authored, text);
    assert_eq!(eligibility, SavedQuerySqlEligibility::QualifiedDefinition);
    let target = state.selected_saved_target().unwrap();
    assert!(state.saved_query_uses_inert_sql_view(target));
    assert!(!state.can_run_saved_query(target, &[]));
    assert!(state.can_edit_saved_query_sql());
    assert!(!state.can_review_saved_query_sql());
    assert!(!state.parameter_prompt_open());
    assert!(!state.query_action_dialog_open());
    assert!(!harness.state().editing.has_save());
    let editor = harness.get_by_role_and_label(Role::MultilineTextInput, "SQL query");
    assert_eq!(editor.accesskit_node().value().as_deref(), Some(text));
    assert!(!editor.accesskit_node().is_read_only());

    // An already queued retrieval command must be inert for this exact UPDATE
    // target too; it cannot acquire action or retrieval authority from Save.
    // NO_CLONE: The independently owned queued DTO must outlive the borrowed
    // public saved owner while that owner remains installed for the guard.
    let target = target.clone();
    let generation = harness.state().generation;
    harness.state_mut().run_saved_query(target, Vec::new());
    assert_eq!(harness.state().generation, generation);
    current
}

fn original_rows(harness: &mut Harness<'_, Desktop>, saved_tab: &ObjectTab, case: Case) {
    let revision = harness
        .state()
        .state
        .database
        .as_ref()
        .unwrap()
        .document_revision;
    harness.state_mut().open_object(ObjectTarget {
        document_revision: revision,
        kind: ObjectKind::Table {
            name: "Items".into(),
        },
    });
    harness.run_steps(1);
    finish_reads(harness);
    let one = &[&[Some("1"), Some("10")][..]][..];
    let three = &[
        &[Some("1"), Some("10")][..],
        &[Some("2"), Some("20")][..],
        &[Some("3"), Some("30")][..],
    ][..];
    assert_result(
        harness,
        &Expected {
            columns: &["Id", "Score"],
            rows: if matches!(case, Case::MissingStorage) {
                one
            } else {
                three
            },
        },
    );
    let generation = harness.state().generation;
    // NO_CLONE: This dispatched activation owns its tab target independently
    // of the saved owner's retained identity used again by the assertions.
    harness.state_mut().activate_object(saved_tab.clone());
    harness.run_steps(2);
    finish_reads(harness);
    assert_eq!(harness.state().generation, generation);
    assert_eq!(
        harness.state().state.active_object().as_ref(),
        Some(saved_tab)
    );
}

fn unchanged_file(path: &Path, expected: &[u8]) {
    let actual = fs::read(path).unwrap();
    assert!(
        actual == expected,
        "complete native image differs from independent UPDATE oracle"
    );
    assert!(!journal_path(path).exists());
}

#[test]
fn authored_update_name_cancel_then_save_and_park_retains_exact_sql_without_running() {
    for case in [Case::Ordinary, Case::MissingStorage] {
        let (_directory, path, source, clock, mut harness) = opened_source(source(case, true));
        scratch(&mut harness);
        sql(&mut harness, "SELECT 7 AS Previous;");
        harness
            .get_all_by_role_and_label(Role::Button, "Run query")
            .next()
            .unwrap()
            .click_accesskit();
        harness.run_steps(1);
        finish_reads(&mut harness);
        let previous = harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr();
        sql(&mut harness, AUTHORED);
        let old = harness.state().state.active_object().unwrap();
        name(&mut harness, false);
        harness
            .get_by_role_and_label(Role::Button, "Cancel")
            .click_accesskit();
        harness.run_steps(2);
        assert_eq!(harness.state().state.sql, AUTHORED);
        assert_eq!(harness.state().state.active_object().as_ref(), Some(&old));
        assert_eq!(
            harness
                .state()
                .state
                .query_data
                .as_ref()
                .unwrap()
                .rows
                .as_ptr(),
            previous
        );
        assert_eq!(clock.calls(), 0);
        unchanged_file(&path, &source.before);

        name(&mut harness, false);
        accept_name(&mut harness);
        finish_schema_save(&mut harness);
        let created = assert_inert(&mut harness, AUTHORED);
        assert_eq!(created.id, old.id);
        assert!(created.target.document_revision > old.target.document_revision);
        assert!(!harness.state().state.object_tab_is_current(&old));
        assert_eq!(clock.calls(), 1);
        unchanged_file(&path, &source.expected);
        original_rows(&mut harness, &created, case);
        assert_inert(&mut harness, AUTHORED);
        assert_eq!(clock.calls(), 1);
        unchanged_file(&path, &source.expected);
    }
}

#[test]
fn actual_update_grid_save_keeps_accepted_model_and_shows_inert_authored_sql() {
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, false));
    scratch(&mut harness);
    sql(&mut harness, "SELECT [Items].[Id] FROM [Items];");
    design(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, "Update")
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::TextInput, "Update To 1")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste("77".into()));
    harness.run_steps(2);
    assert_eq!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .operation,
        DesignOperation::Update
    );
    let old = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    let issued = harness.state().state.query_design_request().unwrap();
    // NO_CLONE: Retain the issued Build text independently while native
    // publication and metadata inspection advance the live saved owner.
    let text = harness.state().state.query_design_sql().unwrap().to_owned();
    assert!(text.starts_with("UPDATE [Items] SET [Items].[Id] = 77"));
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(
        harness.state().state.query_design_request().unwrap(),
        issued
    );
    assert_eq!(clock.calls(), 0);
    unchanged_file(&path, &source.before);

    name(&mut harness, false);
    // NO_CLONE: Keep an independent desired typed model while actual Save moves
    // its submitted immutable snapshot into the accepted saved baseline.
    let expected = harness.state().state.query_design_draft().unwrap().clone();
    accept_name(&mut harness);
    finish_schema_save(&mut harness);
    let created = assert_inert(&mut harness, &text);
    assert_eq!(created.id, old.id);
    assert_eq!(harness.state().state.query_design_draft(), Some(&expected));
    assert!(!harness.state().state.has_modified_query_design());
    assert_eq!(clock.calls(), 1);
    unchanged_file(&path, &source.expected);
    original_rows(&mut harness, &created, Case::Ordinary);
    assert_eq!(harness.state().state.query_design_draft(), Some(&expected));
    unchanged_file(&path, &source.expected);
}

#[test]
fn dirty_saved_read_save_as_update_keeps_original_identity_and_dirty_authoring_owner() {
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, true));
    saved(&mut harness, "Saved");
    let source_tab = harness.state().state.active_object().unwrap();
    sql(&mut harness, AUTHORED);
    let old_epoch = harness.state().state.saved_query_sql().unwrap().2;
    name(&mut harness, true);
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, AUTHORED);
    assert_eq!(
        harness.state().state.saved_query_sql().unwrap().2,
        old_epoch
    );
    assert!(harness.state().state.has_modified_saved_query_sql());
    assert_eq!(clock.calls(), 0);
    unchanged_file(&path, &source.before);

    name(&mut harness, true);
    accept_name(&mut harness);
    finish_schema_save(&mut harness);
    let created = assert_inert(&mut harness, AUTHORED);
    assert_ne!(created.id, source_tab.id);
    let original = harness
        .state()
        .state
        .object_tabs()
        .into_iter()
        .find(|tab| tab.id == source_tab.id)
        .unwrap();
    assert!(
        matches!(&original.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Saved")
    );
    assert!(original.target.document_revision > source_tab.target.document_revision);
    harness.state_mut().activate_object(original);
    harness.run_steps(1);
    finish_reads(&mut harness);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, AUTHORED);
    assert_eq!(
        harness.state().state.saved_query_sql().unwrap().2,
        old_epoch
    );
    assert!(harness.state().state.saved_query_sql_dirty());
    assert_eq!(clock.calls(), 1);
    unchanged_file(&path, &source.expected);
}
