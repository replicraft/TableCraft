//! Real declaration widgets feed existing inspection, prompts and execution.
use super::{criterion, design, opened, run, scratch, source, sql};
use crate::workspace::test_support::finish_reads;
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::kittest::Queryable;
use std::fs;

#[test]
fn declaration_editor_builds_a_typed_prompt_and_cancel_keeps_prior_rows_and_source() {
    let (_directory, path, original, mut harness) = opened(source());
    scratch(&mut harness);
    sql(&mut harness, "SELECT 99 AS Previous");
    run(&mut harness);
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    sql(&mut harness, "SELECT Id, Score FROM Items ORDER BY Id");
    design(&mut harness);
    let generation = harness.state().generation;
    harness
        .get_by_role_and_label(Role::Button, "Parameters")
        .click_accesskit();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::TextInput, "Parameter 1")
        .focus();
    harness.run_steps(1);
    harness.event(Event::Paste("minimum score".into()));
    harness.run_steps(2);
    // A new declaration has no invented datatype and cannot be committed yet.
    harness
        .get_by_role_and_label(Role::Button, "OK")
        .click_accesskit();
    harness.run_steps(2);
    assert!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .parameters
            .is_empty()
    );
    harness
        .get_by_role_and_label(Role::ComboBox, "Data Type 1")
        .click_accesskit();
    harness.run_steps(2);
    harness.get_by_label("Long Integer").click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "OK")
        .click_accesskit();
    harness.run_steps(3);
    assert_eq!(harness.state().generation, generation);
    let parameters = &harness
        .state()
        .state
        .query_design_draft()
        .unwrap()
        .parameters;
    assert_eq!(parameters.len(), 1);
    assert_eq!(parameters[0].name.as_str(), "minimum score");
    assert_eq!(parameters[0].data_type.name, "LONG");
    criterion(&mut harness, 1, ">= [minimum score]");
    run(&mut harness);
    assert!(harness.state().query_parameters.is_some());
    harness.get_by_role_and_label(Role::TextInput, "minimum score");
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
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(harness.state().query_parameters.is_none());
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
    assert_eq!(fs::read(&path).unwrap(), original);
    run(&mut harness);
    harness
        .get_by_role_and_label(Role::TextInput, "minimum score")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Text("1".into()));
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Button, "OK")
        .click_accesskit();
    harness.run_steps(2);
    finish_reads(&mut harness);
    assert!(harness.state().query_parameters.is_none());
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(data.rows.len(), 103);
    assert_eq!(data.rows[0][0].text, "1");
    assert_eq!(data.rows[102][0].text, "205");
    assert!(data.rows.iter().all(|row| row[1].text == "1"));
    assert!(data.source_revision.is_none());
    assert!(data.row_ordinals.is_none());
    assert!(!harness.state().state.query_results_previous());
    assert_eq!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .parameters[0]
            .name
            .as_str(),
        "minimum score"
    );
    assert!(!harness.state().editing.has_save());
    assert!(!tablecraft_runtime::journal_path(&path).exists());
    assert_eq!(fs::read(path).unwrap(), original);
}
