//! Real Insert Rows widgets retain declarations and keyed raw record intent.
use super::{harness, state};
use crate::workspace::{EditInput, InsertInput, State};
use egui::{Event, Key, accesskit::Role};
use egui_kittest::kittest::Queryable;
use tablecraft_builders::table::{DraftFieldId, DraftFieldType};

fn prepared() -> (
    crate::workspace::State,
    tablecraft_builders::table::DraftFieldId,
) {
    let (mut state, first) = state();
    assert!(state.add_table_draft_field(DraftFieldType::Number));
    assert!(state.table_draft.as_mut().unwrap().commit_rename());
    let editor = state.table_draft.as_mut().unwrap();
    let last = editor.draft.fields()[2].id();
    assert!(editor.record.set_input(
        first,
        InsertInput::Value(EditInput {
            text: "Kept text".into(),
            is_null: false
        })
    ));
    assert!(editor.record.set_input(
        last,
        InsertInput::Value(EditInput {
            text: "0042".into(),
            is_null: false
        })
    ));
    assert!(state.show_table_draft_design());
    (state, last)
}

#[test]
fn insert_rows_commits_before_selected_field_without_rewriting_raw_inputs_or_identities() {
    let (state, last) = prepared();
    let original_ids = state
        .table_draft
        .as_ref()
        .unwrap()
        .draft
        .fields()
        .iter()
        .map(|field| field.id())
        .collect::<Vec<_>>();
    let mut harness = harness(state);
    harness
        .get_by_role_and_label(Role::Button, "Field2")
        .click_accesskit();
    harness.run_steps(2);
    assert!(harness.state().0.can_insert_selected_table_draft_field());
    harness
        .get_by_role_and_label(Role::Button, "Insert Rows")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(
        harness
            .state()
            .0
            .table_draft
            .as_ref()
            .unwrap()
            .new_field
            .before(),
        Some(last)
    );
    assert_eq!(
        harness
            .state()
            .0
            .table_draft
            .as_ref()
            .unwrap()
            .draft
            .fields()
            .len(),
        3
    );
    harness
        .get_by_role_and_label(Role::TextInput, "New field name")
        .focus();
    harness.run_steps(1);
    harness.event(Event::Paste("Inserted".into()));
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    let editor = harness.state().0.table_draft.as_ref().unwrap();
    assert_eq!(
        editor
            .draft
            .fields()
            .iter()
            .map(|field| field.name())
            .collect::<Vec<_>>(),
        ["ID", "Field1", "Inserted", "Field2"]
    );
    assert_eq!(
        [
            editor.draft.fields()[0].id(),
            editor.draft.fields()[1].id(),
            editor.draft.fields()[3].id()
        ],
        original_ids.as_slice()
    );
    assert_eq!(editor.draft.fields()[3].id(), last);
    let snapshot = editor.draft.snapshot("Authored").unwrap();
    assert_eq!(
        editor.record.inputs(&snapshot).unwrap(),
        [
            InsertInput::Omitted,
            InsertInput::Value(EditInput {
                text: "Kept text".into(),
                is_null: false
            }),
            InsertInput::Omitted,
            InsertInput::Value(EditInput {
                text: "0042".into(),
                is_null: false
            }),
        ]
    );
    assert!(harness.state().1.is_empty());
}

#[test]
fn invalid_inserted_name_keeps_old_model_and_escape_cancels_only_the_pending_row() {
    let (state, last) = prepared();
    let before = state
        .table_draft
        .as_ref()
        .unwrap()
        .draft
        .snapshot("Original")
        .unwrap();
    let mut harness = harness(state);
    harness
        .get_by_role_and_label(Role::Button, "Field2")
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
    harness.event(Event::Paste("Field1".into()));
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    let editor = harness.state().0.table_draft.as_ref().unwrap();
    assert!(editor.draft.snapshot("Original").unwrap() == before);
    assert_eq!(editor.new_field.name, "Field1");
    assert_eq!(editor.new_field.before(), Some(last));
    assert!(!harness.state_mut().0.show_table_draft_datasheet());
    harness
        .get_by_role_and_label(Role::TextInput, "New field name")
        .focus();
    harness.run_steps(1);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    let editor = harness.state().0.table_draft.as_ref().unwrap();
    assert!(!editor.new_field.pending());
    assert!(editor.new_field.before().is_none());
    assert!(editor.draft.snapshot("Original").unwrap() == before);
    assert!(harness.state().1.is_empty());
}

#[test]
fn generated_id_and_stale_post_frame_request_cannot_reposition_or_publish_a_field() {
    let (state, _) = prepared();
    let mut harness = harness(state);
    harness
        .get_by_role_and_label(Role::Button, "ID")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().0.can_insert_selected_table_draft_field());
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Insert Rows")
            .accesskit_node()
            .is_disabled()
    );
    harness
        .get_by_role_and_label(Role::Button, "Insert Rows")
        .click_accesskit();
    harness.run_steps(2);
    assert!(
        harness
            .state()
            .0
            .table_draft
            .as_ref()
            .unwrap()
            .new_field
            .before()
            .is_none()
    );
    harness
        .get_by_role_and_label(Role::Button, "Field2")
        .click_accesskit();
    harness.run_steps(2);
    // A real queued local request carries revisions, not native authority. An
    // intervening property edit must invalidate it without touching that data.
    assert!(
        harness
            .state_mut()
            .0
            .queue_insert_selected_table_draft_field()
    );
    let editor = harness.state_mut().0.table_draft.as_mut().unwrap();
    let request = editor.design.insert_requested.take().unwrap();
    assert!(editor.properties.record_raw_edit());
    assert!(!harness.state_mut().0.insert_table_draft_field(request));
    assert!(
        harness
            .state()
            .0
            .table_draft
            .as_ref()
            .unwrap()
            .new_field
            .before()
            .is_none()
    );
    assert_eq!(
        harness
            .state()
            .0
            .table_draft
            .as_ref()
            .unwrap()
            .draft
            .fields()
            .len(),
        3
    );
    assert!(harness.state().1.is_empty());
}

#[test]
fn actual_object_parking_and_selector_aba_cannot_revive_an_earlier_insert_request() {
    let (state, _) = prepared();
    let mut harness = harness(state);
    harness
        .get_by_role_and_label(Role::Button, "Field2")
        .click_accesskit();
    harness.run_steps(2);
    let before = harness
        .state()
        .0
        .table_draft
        .as_ref()
        .unwrap()
        .draft
        .snapshot("Original")
        .unwrap();
    assert!(
        harness
            .state_mut()
            .0
            .queue_insert_selected_table_draft_field()
    );
    let request = harness
        .state_mut()
        .0
        .table_draft
        .as_mut()
        .unwrap()
        .design
        .insert_requested
        .take()
        .unwrap();
    let original = harness.state().0.active_object().unwrap();
    let scratch = harness
        .state_mut()
        .0
        .prepare_object_open(crate::ObjectTarget {
            document_revision: original.target.document_revision,
            kind: crate::ObjectKind::Sql,
        })
        .unwrap()
        .tab;
    assert!(harness.state_mut().0.activate_object(&original));
    assert!(harness.state().0.object_tab_is_current(&scratch));
    assert!(!harness.state_mut().0.insert_table_draft_field(request));
    harness.run_steps(2);

    assert!(
        harness
            .state_mut()
            .0
            .queue_insert_selected_table_draft_field()
    );
    let request = harness
        .state_mut()
        .0
        .table_draft
        .as_mut()
        .unwrap()
        .design
        .insert_requested
        .take()
        .unwrap();
    harness
        .get_by_role_and_label(Role::Button, "Field1")
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "Field2")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state_mut().0.insert_table_draft_field(request));
    let editor = harness.state().0.table_draft.as_ref().unwrap();
    assert!(editor.new_field.before().is_none());
    assert!(editor.draft.snapshot("Original").unwrap() == before);
    assert!(harness.state().1.is_empty());
}
