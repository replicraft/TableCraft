//! Real Return/property widgets flow through checked Build and Runtime Run.
use super::{design, opened, run, scratch, sql};
use crate::workspace::Desktop;
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::fs;
use tablecraft_testkit::fixtures::access::mutation_fixture;
use tablecraft_ui::Action;

fn edit_return(harness: &mut Harness<'_, Desktop>, value: &str) {
    harness
        .get_by_role_and_label(Role::TextInput, "Return values")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(value.into()));
    harness.run_steps(3);
}

#[test]
fn return_one_preserves_real_ties_and_unique_values_changes_actual_results() {
    let bytes =
        mutation_fixture::with_rows_and_sort_order(&[(1, 10), (2, 20), (3, 20)], [9, 4, 0, 0]);
    let (_directory, path, original, mut harness) = opened(bytes);
    scratch(&mut harness);
    sql(&mut harness, "SELECT Score FROM Items ORDER BY Score DESC");
    run(&mut harness);
    design(&mut harness);
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    edit_return(&mut harness, "1");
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
    run(&mut harness);
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(
        data.rows
            .iter()
            .map(|row| row[0].text.as_str())
            .collect::<Vec<_>>(),
        ["20", "20"]
    );
    assert!(data.source_revision.is_none());
    assert!(data.row_ordinals.is_none());

    design(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, "Property Sheet")
        .click_accesskit();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::CheckBox, "Unique Values")
        .click_accesskit();
    harness.run_steps(3);
    run(&mut harness);
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(data.rows.len(), 1);
    assert_eq!(data.rows[0][0].text, "20");
    assert!(!harness.state().state.query_results_previous());
    assert!(!harness.state().editing.has_save());
    assert!(!tablecraft_runtime::journal_path(&path).exists());
    assert_eq!(fs::read(&path).unwrap(), original);
}

#[test]
fn comment_tail_raw_input_blocks_a_real_queued_build_and_close_until_escape() {
    let bytes =
        mutation_fixture::with_rows_and_sort_order(&[(1, 10), (2, 20), (3, 20)], [9, 4, 0, 0]);
    let (_directory, path, original, mut harness) = opened(bytes);
    scratch(&mut harness);
    sql(&mut harness, "SELECT Score FROM Items ORDER BY Score DESC");
    design(&mut harness);
    edit_return(&mut harness, "1");
    run(&mut harness);
    design(&mut harness);
    let owner = harness.state().state.active_object().unwrap();
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    let generation = harness.state().generation;
    // Capture the actual UI-issued action before later authoring. The host's
    // normal Build consumer must recheck it rather than execute the older draft.
    let delayed = harness.state_mut().state.query_design_run_action().unwrap();
    edit_return(&mut harness, "1 1 --");
    assert!(harness.state().state.has_unresolved_query_design_edits());
    let Action::BuildQueryDesign {
        request,
        draft,
        completion,
    } = delayed
    else {
        panic!("actual Design Run action");
    };
    assert!(
        !harness
            .state_mut()
            .build_query_design(request, draft, completion)
    );
    assert_eq!(harness.state().generation, generation);
    assert!(!harness.state().state.busy);
    assert!(
        harness
            .get_all_by_role_and_label(Role::Button, "Run query")
            .next()
            .unwrap()
            .accesskit_node()
            .is_disabled()
    );
    harness.key_press_modifiers(Modifiers::COMMAND, Key::W);
    harness.run_steps(3);
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&owner));
    assert!(harness.state().state.has_unresolved_query_design_edits());
    assert_eq!(
        harness
            .get_by_role_and_label(Role::TextInput, "Return values")
            .accesskit_node()
            .value()
            .as_deref(),
        Some("1 1 --")
    );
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
    assert_eq!(harness.state().generation, generation);
    assert!(!harness.state().editing.has_save());
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(!tablecraft_runtime::journal_path(&path).exists());

    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state().state.has_unresolved_query_design_edits());
    assert_eq!(
        harness
            .get_by_role_and_label(Role::TextInput, "Return values")
            .accesskit_node()
            .value()
            .as_deref(),
        Some("1")
    );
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
    run(&mut harness);
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(
        data.rows
            .iter()
            .map(|row| row[0].text.as_str())
            .collect::<Vec<_>>(),
        ["20", "20"]
    );
    assert_eq!(fs::read(&path).unwrap(), original);
    assert!(!tablecraft_runtime::journal_path(&path).exists());
}
