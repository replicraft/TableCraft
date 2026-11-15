//! Real Ribbon edits retain predicates and unresolved input without worker authority.
use super::*;
use crate::{
    preview::{Preview, Scene},
    workspace::{Action, ObjectKind, ObjectTarget, QueryDesignCompletion},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use tablecraft_builders::query::build;

fn harness() -> Harness<'static, (State, Vec<Action>)> {
    let mut preview = Preview::new(Scene::QueryDesign);
    let state = std::mem::take(preview.state_mut());
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .build_ui_state(
            |ui, value: &mut (State, Vec<Action>)| {
                value.1.extend(value.0.show(ui));
            },
            (state, Vec::new()),
        );
    crate::configure(&harness.ctx);
    harness.run_steps(3);
    harness
}

fn edit(harness: &mut Harness<'_, (State, Vec<Action>)>, text: &str) {
    harness
        .get_by_role_and_label(Role::TextInput, "Return values")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(text.into()));
    harness.run_steps(3);
}

#[test]
fn custom_percentage_and_real_unique_properties_reach_the_checked_build_action() {
    let mut harness = harness();
    edit(&mut harness, "17%");
    assert_eq!(
        return_values(harness.state().0.query_design_draft().unwrap().predicate),
        Some((17, true))
    );
    harness
        .get_by_role_and_label(Role::Button, "Property Sheet")
        .click();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::CheckBox, "Unique Values")
        .click();
    harness.run_steps(3);
    assert!(unique_values(
        harness.state().0.query_design_draft().unwrap().predicate
    ));
    harness
        .get_by_role_and_label(Role::CheckBox, "Unique Records")
        .click();
    harness.run_steps(3);
    let predicate = harness.state().0.query_design_draft().unwrap().predicate;
    assert!(unique_records(predicate));
    assert!(!unique_values(predicate));
    assert_eq!(return_values(predicate), Some((17, true)));
    harness
        .get_all_by_role_and_label(Role::Button, "Run query")
        .next()
        .unwrap()
        .click();
    harness.run_steps(3);
    let action = harness.state_mut().1.pop().unwrap();
    let Action::BuildQueryDesign {
        request,
        draft,
        completion,
    } = action
    else {
        panic!("actual checked Build");
    };
    assert_eq!(completion, QueryDesignCompletion::Run);
    assert_eq!(draft.predicate, predicate);
    let metadata = &harness
        .state()
        .0
        .query_design
        .session
        .as_ref()
        .unwrap()
        .metadata;
    let built = build(&draft, metadata).unwrap();
    assert!(built.sql.starts_with("SELECT DISTINCTROW TOP 17 PERCENT "));
    assert!(
        harness
            .state_mut()
            .0
            .begin_query_design_build(request, draft, completion, 741)
    );
}

#[test]
fn incomplete_return_blocks_stale_actions_and_survives_parking_and_preferences() {
    let mut harness = harness();
    let old_request = harness.state().0.query_design_request().unwrap();
    // NO_CLONE: The delayed worker owns an immutable earlier draft independently
    // of the still-editable UI, proving stale Build admission fails.
    let old_draft = Arc::new(harness.state().0.query_design_draft().unwrap().clone());
    edit(&mut harness, "0%");
    let tab = harness.state().0.active_object().unwrap();
    assert!(harness.state().0.has_unresolved_query_design_edits());
    assert!(!harness.state().0.can_close_object(&tab));
    assert!(!harness.state_mut().0.begin_query_design_build(
        old_request,
        old_draft,
        QueryDesignCompletion::Run,
        742
    ));
    assert!(harness.state_mut().0.query_design_run_action().is_none());
    assert!(harness.state_mut().0.show_query_design_sql().is_none());
    let source = &harness.state().0.query_design_draft().unwrap().sources[0].table;
    // NO_CLONE: A table-open intent owns its selector while the SQL draft is
    // retained independently in the real object registry.
    let source = source.to_owned();
    let table = harness
        .state_mut()
        .0
        .prepare_object_open(ObjectTarget {
            document_revision: tab.target.document_revision,
            kind: ObjectKind::Table { name: source },
        })
        .unwrap()
        .tab;
    assert!(harness.state().0.has_unresolved_query_design_edits());
    assert!(harness.state_mut().0.activate_object(&tab));
    assert_eq!(
        harness
            .state()
            .0
            .query_design
            .session
            .as_ref()
            .unwrap()
            .return_input
            .edit
            .as_ref()
            .unwrap()
            .text
            .as_str(),
        "0%"
    );
    assert!(harness.state_mut().0.activate_object(&table));
    assert!(harness.state_mut().0.activate_object(&tab));
    let preferences = harness.state().0.query_design.preferences().unwrap();
    let restored = super::super::QueryDesign::from_preferences(preferences);
    assert!(restored.has_unresolved_field_inputs());
    assert_eq!(
        restored
            .session
            .as_ref()
            .unwrap()
            .return_input
            .edit
            .as_ref()
            .unwrap()
            .text
            .as_str(),
        "0%"
    );
    assert!(restored.retained_bytes().unwrap() > size_of_val(&restored));
    assert!(!harness.state_mut().0.close_object(&tab));
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!harness.state().0.has_unresolved_query_design_edits());
    assert_eq!(
        harness.state().0.query_design_draft().unwrap().predicate,
        SelectPredicate::All
    );
    assert!(harness.state().1.is_empty());
}

#[test]
fn localized_all_is_presentation_and_does_not_change_the_typed_draft() {
    let mut harness = harness();
    let before = harness.state().0.query_design_request().unwrap();
    harness.state_mut().0.localizer = crate::Localizer::new(crate::Locale::De).unwrap();
    harness.run_steps(3);
    assert_eq!(harness.state().0.query_design_request(), Some(before));
    assert_eq!(
        harness.state().0.query_design_draft().unwrap().predicate,
        SelectPredicate::All
    );
    assert!(
        harness
            .state()
            .0
            .query_design
            .session
            .as_ref()
            .unwrap()
            .return_input
            .edit
            .is_none()
    );
    assert!(harness.state().1.is_empty());
}

mod pending;
