//! QBE UPDATE uses actual Build, typed prompts, review and the existing save actor.
use crate::workspace::query_design::tests::{criterion, design, run, scratch, sql};
use crate::workspace::{
    Desktop,
    test_support::{finish_reads, finish_save, opened},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};
use tablecraft_builders::query::DesignOperation;
use tablecraft_runtime::{SaveOutcome, journal_path};
use tablecraft_testkit::fixtures::access::{mutation_fixture, saved_queries::writable};
use tablecraft_ui::{ObjectKind, ObjectTarget};

fn update(harness: &mut Harness<'_, Desktop>, expression: &str) {
    harness
        .get_by_role_and_label(Role::Button, "Update")
        .click_accesskit();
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
    harness
        .get_by_role_and_label(Role::TextInput, "Update To 2")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(expression.into()));
    harness.run_steps(2);
}

fn parameter(harness: &mut Harness<'_, Desktop>, name: &str, value: &str) {
    harness.get_by_role_and_label(Role::TextInput, name).focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Text(value.into()));
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Button, "OK")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(harness);
}

fn assert_image(path: &Path, expected: &[u8]) {
    let actual = fs::read(path).unwrap();
    let difference = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(
        actual.len() == expected.len() && difference.is_none(),
        "full native image lengths {} / {}, first difference {difference:?}",
        actual.len(),
        expected.len()
    );
}

fn accept_and_reopen(harness: &mut Harness<'_, Desktop>, path: &Path, expected: &[u8]) {
    assert!(harness.state().editing.query_action_review.is_some());
    harness
        .get_by_role_and_label(Role::Button, "Yes")
        .click_accesskit();
    harness.run_steps(1);
    let report = finish_save(harness);
    assert!(matches!(report.outcome, SaveOutcome::Saved { receipt }
        if receipt.matched_rows == Some(2) && receipt.changed_rows == Some(2)
            && receipt.schema_change.is_none() && receipt.query_change.is_none()));
    assert!(harness.state().editing.has_save());
    assert_image(path, expected);
    harness
        .get_by_role_and_label(Role::Button, "Close")
        .click_accesskit();
    harness.run_steps(1);
    // Row-action acknowledgment uses its ordinary fresh Open; no QueryDef
    // created/replacement witness is fabricated or claimed by this test.
    finish_reads(harness);
    harness.run_steps(3);
    assert!(!harness.state().editing.has_save());
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!journal_path(path).exists());
    assert_image(path, expected);
}

#[test]
fn scratch_update_to_criteria_no_then_yes_preserves_rows_and_mutates_only_reviewed_native_values() {
    let original = mutation_fixture::database();
    let expected = mutation_fixture::with_rows(&[(1, 10), (2, 27), (3, 37)]);
    let (_directory, path, before, mut harness) = opened(original);
    scratch(&mut harness);
    sql(&mut harness, "SELECT 99 AS Previous");
    run(&mut harness);
    let rows = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    sql(&mut harness, "SELECT Id, Score FROM Items");
    design(&mut harness);
    let original_tab = harness.state().state.active_object().unwrap();
    update(&mut harness, "[Score]+7");
    criterion(&mut harness, 0, ">=2");
    // NO_CLONE: An independent expected authoring snapshot must detect model
    // loss across both real declined and acknowledged native action lifetimes.
    let draft = harness.state().state.query_design_draft().unwrap().clone();
    run(&mut harness);
    let declined = harness
        .state()
        .editing
        .query_action_review
        .as_ref()
        .unwrap()
        .0;
    assert_image(&path, &before);
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        rows
    );
    harness
        .get_by_role_and_label(Role::Button, "No")
        .click_accesskit();
    harness.run_steps(2);
    harness.state_mut().apply_query_action(declined);
    assert!(harness.state().editing.query_action_review.is_none());
    assert!(!harness.state().editing.has_save());
    assert!(!journal_path(&path).exists());
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        rows
    );
    assert_image(&path, &before);
    run(&mut harness);
    accept_and_reopen(&mut harness, &path, &expected);
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, original_tab.id);
    assert_eq!(fresh.target.kind, ObjectKind::Sql);
    assert_ne!(
        fresh.target.document_revision,
        original_tab.target.document_revision
    );
    assert!(!harness.state().state.object_tab_is_current(&original_tab));
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    harness.get_by_role_and_label(Role::TextInput, "Update To 2");
    assert!(harness.state().state.query_data.is_none());
    assert_image(&path, &expected);
}

#[test]
fn saved_design_typed_prompt_cancel_no_yes_keeps_original_select_and_restores_dirty_update_owner() {
    let source = writable::source();
    let (_directory, path, before, mut harness) = opened(source.before);
    let database = harness.state().state.database.as_ref().unwrap();
    let query = database
        .queries
        .iter()
        .find(|query| query.name == "Saved")
        .unwrap();
    let object_id = query.object_id;
    let revision = database.document_revision;
    harness.state_mut().open_object(ObjectTarget {
        document_revision: revision,
        kind: ObjectKind::SavedQuery {
            object_id,
            name: "Saved".into(),
        },
    });
    harness.run_steps(1);
    finish_reads(&mut harness);
    design(&mut harness);
    run(&mut harness);
    parameter(&mut harness, "First minimum", "2");
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .len(),
        2
    );
    design(&mut harness);
    assert_eq!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .columns
            .len(),
        1
    );
    // The actual stored SELECT projects only Id. Add Score from its real source
    // card; never inject a field or pretend that the native body contains it.
    harness.get_by_label("Score").click();
    harness.run_steps(1);
    harness.key_press(Key::Plus);
    harness.run_steps(2);
    assert_eq!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .columns
            .len(),
        2
    );
    let original_tab = harness.state().state.active_object().unwrap();
    update(&mut harness, "[Score]+7");
    // NO_CLONE: Preserve actual authored parameters/criteria independently of
    // native review and fresh source-restoration lifetime changes.
    let draft = harness.state().state.query_design_draft().unwrap().clone();
    assert_eq!(draft.parameters[0].name.as_str(), "First minimum");
    run(&mut harness);
    assert!(harness.state().query_parameters.is_some());
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(harness.state().query_parameters.is_none());
    assert!(harness.state().editing.query_action_review.is_none());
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
    assert_image(&path, &before);
    run(&mut harness);
    parameter(&mut harness, "First minimum", "2");
    assert!(harness.state().editing.query_action_review.is_some());
    harness
        .get_by_role_and_label(Role::Button, "No")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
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
    assert_image(&path, &before);
    run(&mut harness);
    parameter(&mut harness, "First minimum", "2");
    accept_and_reopen(&mut harness, &path, &source.expected);
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, original_tab.id);
    assert_ne!(
        fresh.target.document_revision,
        original_tab.target.document_revision
    );
    assert!(
        matches!(&fresh.target.kind, ObjectKind::SavedQuery { object_id: actual, name } if *actual == object_id && name == "Saved")
    );
    assert!(!harness.state().state.object_tab_is_current(&original_tab));
    assert_eq!(
        harness.state().state.query_design_request().unwrap().tab,
        fresh
    );
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    assert!(harness.state().state.query_data.is_none());
    let (original, proposed, _, _) = harness.state().state.saved_query_sql().unwrap();
    assert!(original.contains("SELECT"));
    assert!(proposed.contains("UPDATE"));
    assert!(harness.state().state.saved_query_sql_dirty());
    harness.get_by_role_and_label(Role::TextInput, "Update To 2");
    assert_image(&path, &source.expected);
}

#[test]
fn late_update_expression_failure_has_no_partial_review_or_write_and_retains_prior_result() {
    let (_directory, path, before, mut harness) = opened(mutation_fixture::database());
    scratch(&mut harness);
    sql(&mut harness, "SELECT 99 AS Previous");
    run(&mut harness);
    let rows = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    sql(&mut harness, "SELECT Id, Score FROM Items");
    design(&mut harness);
    update(&mut harness, "CLng(10/(3-[Id]))");
    criterion(&mut harness, 0, ">=2");
    let diagnostic = harness.state().state.localizer.text("diagnostics-copy");
    harness
        .get_all_by_role_and_label(Role::Button, "Run query")
        .next()
        .unwrap()
        .click_accesskit();
    harness.run_steps(1);
    let deadline = Instant::now() + Duration::from_secs(10);
    while harness
        .query_by_role_and_label(Role::Button, &diagnostic)
        .is_none()
    {
        assert!(
            Instant::now() < deadline,
            "real UPDATE preparation must publish its late error"
        );
        harness.run_steps(1);
        std::thread::yield_now();
    }
    assert!(harness.state().editing.query_action_pending.is_none());
    assert!(harness.state().editing.query_action_review.is_none());
    assert!(!harness.state().editing.has_save());
    assert!(!journal_path(&path).exists());
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        rows
    );
    assert_eq!(
        harness.state().state.query_design_draft().unwrap().columns[1].update_to,
        "CLng(10/(3-[Id]))"
    );
    assert_image(&path, &before);
}
