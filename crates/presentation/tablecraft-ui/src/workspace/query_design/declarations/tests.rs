//! Declaration widgets use the checked model and never mint backend authority.
use super::*;
use crate::{
    preview::{Preview, Scene},
    workspace::{Action, ObjectKind, ObjectTarget, QueryDesignCompletion},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use tablecraft_builders::query::{build, parse_parameters};

fn harness(mock: bool) -> Harness<'static, (State, Vec<Action>)> {
    let mut preview = Preview::new(Scene::QueryDesign);
    let mut state = std::mem::take(preview.state_mut());
    state.mock_preview = mock;
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1280.0, 820.0))
        .build_ui_state(
            |ui, state: &mut (State, Vec<Action>)| state.1.extend(state.0.show(ui)),
            (state, Vec::new()),
        );
    crate::configure(&harness.ctx);
    harness.run_steps(3);
    harness.state_mut().1.clear();
    harness
}

fn open(harness: &mut Harness<'_, (State, Vec<Action>)>) {
    harness
        .get_by_role_and_label(Role::Button, "Parameters")
        .click();
    harness.run_steps(3);
    assert!(harness.state().0.query_design_declarations_open());
}

fn name(harness: &mut Harness<'_, (State, Vec<Action>)>, index: usize, text: &str) {
    harness
        .get_by_role_and_label(Role::TextInput, &format!("Parameter {index}"))
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(text.into()));
    harness.run_steps(3);
}

fn long(harness: &mut Harness<'_, (State, Vec<Action>)>, index: usize) {
    harness
        .get_by_role_and_label(Role::ComboBox, &format!("Data Type {index}"))
        .click();
    harness.run_steps(2);
    harness.get_by_label("Long Integer").click();
    harness.run_steps(3);
    assert!(!egui::Popup::is_any_open(&harness.ctx));
}

fn raw(state: &State) -> &Editor {
    state
        .query_design
        .session
        .as_ref()
        .unwrap()
        .declarations
        .as_ref()
        .unwrap()
}

#[test]
fn actual_declaration_rows_in_both_hosts_commit_only_parameters_and_feed_real_build_action() {
    for mock in [true, false] {
        let mut harness = harness(mock);
        // NO_CLONE: This independent expected model detects any unintended source,
        // column, criterion, totals or predicate changes during modal editing.
        let mut expected = harness.state().0.query_design_draft().unwrap().clone();
        open(&mut harness);
        assert!(raw(&harness.state().0).rows.is_empty());
        name(&mut harness, 1, "minimum value");
        assert!(
            harness
                .state()
                .0
                .query_design_draft()
                .unwrap()
                .parameters
                .is_empty()
        );
        harness.get_by_role_and_label(Role::Button, "OK").click();
        harness.run_steps(2);
        assert!(harness.state().0.query_design_declarations_open());
        long(&mut harness, 1);
        harness.get_by_role_and_label(Role::Button, "OK").click();
        harness.run_steps(3);
        assert!(!harness.state().0.query_design_declarations_open());
        expected.parameters = parse_parameters("PARAMETERS [minimum value] LONG;").unwrap();
        assert_eq!(harness.state().0.query_design_draft(), Some(&expected));
        assert!(harness.state().1.is_empty());
        harness
            .get_all_by_role_and_label(Role::Button, "Run query")
            .next()
            .unwrap()
            .click();
        harness.run_steps(2);
        let Action::BuildQueryDesign {
            draft, completion, ..
        } = harness.state_mut().1.pop().unwrap()
        else {
            panic!("real Run must request the checked builder");
        };
        assert_eq!(completion, QueryDesignCompletion::Run);
        let metadata = &harness
            .state()
            .0
            .query_design
            .session
            .as_ref()
            .unwrap()
            .metadata;
        let built = build(&draft, metadata).unwrap();
        assert!(built.sql.starts_with("PARAMETERS [minimum value] LONG;"));
    }
}

#[test]
fn invalid_raw_blocks_old_actions_and_survives_parking_and_stale_preferences_until_cancel() {
    let mut harness = harness(false);
    let old_request = harness.state().0.query_design_request().unwrap();
    // NO_CLONE: An earlier immutable Build request must remain independent while
    // the live user types a newer incomplete declaration into the real dialog.
    let old_draft = Arc::new(harness.state().0.query_design_draft().unwrap().clone());
    let tab = harness.state().0.active_object().unwrap();
    open(&mut harness);
    name(&mut harness, 1, "[Unfinished");
    long(&mut harness, 1);
    harness.get_by_role_and_label(Role::Button, "OK").click();
    harness.run_steps(2);
    assert_eq!(raw(&harness.state().0).rows[0].name.as_str(), "[Unfinished");
    assert_eq!(
        harness.state().0.query_design_draft(),
        Some(old_draft.as_ref())
    );
    assert!(!harness.state_mut().0.begin_query_design_build(
        old_request,
        old_draft,
        QueryDesignCompletion::Run,
        801
    ));
    assert!(harness.state_mut().0.show_query_design_sql().is_none());
    assert!(!harness.state().0.can_restart_for_update());
    assert!(!harness.state_mut().0.close_object(&tab));
    // NO_CLONE: The table-open action owns a name across registry mutation;
    // its original selector remains inside the independently retained QBE model.
    let table = harness.state().0.query_design_draft().unwrap().sources[0]
        .table
        .clone();
    let table = harness
        .state_mut()
        .0
        .prepare_object_open(ObjectTarget {
            document_revision: tab.target.document_revision,
            kind: ObjectKind::Table { name: table },
        })
        .unwrap()
        .tab;
    assert!(harness.state().0.has_unresolved_query_design_edits());
    assert!(harness.state_mut().0.activate_object(&tab));
    assert_eq!(raw(&harness.state().0).rows[0].name.as_str(), "[Unfinished");
    assert!(harness.state_mut().0.activate_object(&table));
    assert!(harness.state_mut().0.activate_object(&tab));
    let preferences = harness.state().0.query_design.preferences().unwrap();
    // Explicitly source-neutral restoration tests comparison/currentness only;
    // it is not a fabricated native reopen receipt or a successful backend reply.
    harness.state_mut().0.query_design = super::super::QueryDesign::from_preferences(preferences);
    harness.run_steps(3);
    assert!(raw(&harness.state().0).owner.is_none());
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "OK")
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(
        harness
            .get_by_role_and_label(Role::TextInput, "Parameter 1")
            .value()
            .as_deref(),
        Some("[Unfinished")
    );
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state().0.has_unresolved_query_design_edits());
    assert!(
        harness
            .state()
            .0
            .query_design_draft()
            .unwrap()
            .parameters
            .is_empty()
    );
    assert!(harness.state().1.is_empty());
}

#[test]
fn whole_input_budget_refusal_preserves_prior_raw_model_epoch_and_cancel_semantics() {
    let mut harness = harness(false);
    open(&mut harness);
    name(&mut harness, 1, "Kept");
    long(&mut harness, 1);
    let request = harness.state().0.query_design_request().unwrap();
    let retained = harness.state().0.query_design.retained_bytes().unwrap();
    let before = harness
        .state()
        .0
        .query_design_draft()
        .unwrap()
        .parameters
        .len();
    let large = "x".repeat(MAX_DESIGN_TEXT_BYTES + 1);
    name(&mut harness, 1, &large);
    assert_eq!(raw(&harness.state().0).rows[0].name.as_str(), "Kept");
    assert_eq!(harness.state().0.query_design_request(), Some(request));
    assert_eq!(
        harness
            .state()
            .0
            .query_design_draft()
            .unwrap()
            .parameters
            .len(),
        before
    );
    assert!(matches!(
        raw(&harness.state().0).problem,
        Some(Problem::Limit)
    ));
    assert_eq!(
        harness.state().0.query_design.retained_bytes(),
        Some(retained)
    );
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click();
    harness.run_steps(2);
    assert!(!harness.state().0.query_design_declarations_open());
    assert_eq!(
        harness
            .state()
            .0
            .query_design_draft()
            .unwrap()
            .parameters
            .len(),
        before
    );
    assert!(harness.state().1.is_empty());
}

#[test]
fn opening_frame_escape_and_unchanged_type_alias_size_preserve_checked_declarations() {
    let mut harness = harness(false);
    let session = harness.state_mut().0.query_design.session.as_mut().unwrap();
    session.draft.parameters =
        parse_parameters("PARAMETERS [Original] INTEGER, [Prefix] TEXT(20);").unwrap();
    open(&mut harness);
    name(&mut harness, 1, "Renamed");
    harness.get_by_role_and_label(Role::Button, "OK").click();
    harness.run_steps(2);
    let parameters = &harness.state().0.query_design_draft().unwrap().parameters;
    assert_eq!(parameters[0].name.as_str(), "Renamed");
    assert_eq!(parameters[0].data_type.name, "INTEGER");
    assert_eq!(parameters[1].data_type.arguments, [20]);
    assert!(harness.state_mut().0.begin_query_design_declarations());
    // This real owned modal has not rendered yet; Escape must cancel only it.
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!harness.state().0.query_design_declarations_open());
    assert_eq!(
        harness.state().0.query_design_draft().unwrap().parameters[0]
            .name
            .as_str(),
        "Renamed"
    );
    assert!(harness.state().1.is_empty());
}
