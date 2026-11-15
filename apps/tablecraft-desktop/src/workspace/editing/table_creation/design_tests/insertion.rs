//! Insert Rows uses ordinary schema-save custody, then the separate real row save.
use super::view;
use crate::workspace::editing::table_creation::test_support::{
    apply_and_acknowledge, pending_record, review, save_schema_and_bind_record,
};
use crate::workspace::{
    Desktop,
    test_support::{app_harness, finish_reads},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};
use std::fs;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::canonical_blank_creation;
use tablecraft_ui::{CellKind, ObjectKind};

#[test]
fn inserted_design_field_saves_in_order_and_retains_existing_record_input_until_its_own_review() {
    let (_directory, path, mut harness) = pending_record("table-draft-number", "Score", "0042");
    let generation = harness.state().generation;
    let old_tab = harness.state().state.active_object().unwrap();
    harness
        .get_by_role_and_label(Role::Tab, "Home")
        .click_accesskit();
    harness.run_steps(2);
    view(&mut harness, "ribbon-table-design");
    harness
        .get_by_role_and_label(Role::Button, "ID")
        .click_accesskit();
    harness.run_steps(2);
    let insert = harness.get_by_role_and_label(Role::Button, "Insert Rows");
    assert!(insert.accesskit_node().is_disabled());
    insert.click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().generation, generation);

    harness
        .get_by_role_and_label(Role::Button, "Score")
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "Insert Rows")
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::TextInput, "New field name")
        .focus();
    harness.run_steps(1);
    harness.event(Event::Paste("Discarded".into()));
    harness.run_steps(1);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state().generation, generation);
    assert_eq!(fs::read(&path).unwrap(), canonical_blank_creation::source());
    assert!(!harness.state().editing.has_save());

    harness
        .get_by_role_and_label(Role::Button, "Score")
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "Insert Rows")
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::TextInput, "New field name")
        .focus();
    harness.run_steps(1);
    harness.event(Event::Paste("Caption".into()));
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::TextInput, "Table name");
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().generation, generation);
    assert!(harness.state().table_creation.is_none());
    assert_eq!(fs::read(&path).unwrap(), canonical_blank_creation::source());
    assert!(!journal_path(&path).exists());

    save_schema_and_bind_record(&mut harness, "Contacts");
    let data = harness.state().state.data.as_ref().unwrap();
    assert_eq!(
        data.columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>(),
        ["ID", "Caption", "Score"]
    );
    assert!(data.rows.is_empty());
    assert!(!harness.state().state.object_tab_is_current(&old_tab));
    assert!(
        matches!(harness.state().state.active_object().unwrap().target.kind, ObjectKind::Table { ref name } if name == "Contacts")
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::TextInput, "Score")
            .value()
            .as_deref(),
        Some("0042")
    );
    let schema_image = fs::read(&path).unwrap();
    review(&mut harness);
    assert_eq!(fs::read(&path).unwrap(), schema_image);
    apply_and_acknowledge(&mut harness);
    let data = harness.state().state.data.as_ref().unwrap();
    assert_eq!(data.rows.len(), 1);
    assert_eq!(data.rows[0][0].text, "1");
    assert!(matches!(
        data.rows[0][1].kind,
        CellKind::Scalar { is_null: true, .. }
    ));
    assert_eq!(data.rows[0][2].text, "42");
    assert!(!harness.state().editing.has_save());
    assert!(!journal_path(&path).exists());
    let saved = fs::read(&path).unwrap();
    drop(harness);

    // Ordinary Open independently reads the actual stored schema/row; insertion
    // did not qualify existing-table positional field writes.
    let mut reopened = app_harness(Desktop::new(egui::Context::default(), Some(path)));
    finish_reads(&mut reopened);
    let data = reopened.state().state.data.as_ref().unwrap();
    assert_eq!(
        data.columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>(),
        ["ID", "Caption", "Score"]
    );
    assert_eq!(data.rows[0][2].text, "42");
    reopened.state_mut().view_object_schema("Contacts".into());
    finish_reads(&mut reopened);
    let generation = reopened.state().generation;
    let insert = reopened.get_by_role_and_label(Role::Button, "Insert Rows");
    assert!(insert.accesskit_node().is_disabled());
    insert.click_accesskit();
    reopened.run_steps(2);
    assert_eq!(reopened.state().generation, generation);
    assert!(!reopened.state().state.has_unsaved_table_drafts());
    assert_eq!(
        fs::read(reopened.state().state.path.as_str()).unwrap(),
        saved
    );
}
