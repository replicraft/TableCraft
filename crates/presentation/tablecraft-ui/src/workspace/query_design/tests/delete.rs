//! Headless DELETE controls preserve dormant choices and never dispatch an action.
use super::super::{Session, grid::design_grid, sources::source_area};
use super::{metadata, state};
use crate::workspace::{Action, State};
use egui::{Key, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use tablecraft_builders::query::{
    DesignColumn, DesignDeleteRole as DeleteRole, DesignDeleteTargetMode as TargetMode,
    DesignExpression, DesignOperation, DesignSort, DesignSource, QueryDesignError, build,
};
use tablecraft_sql::select::SelectPredicate;

#[test]
fn real_operation_switch_preserves_dormant_assignments_alias_sort_show_and_delete_facts() {
    let mut state = state();
    let session = state.query_design.session.as_mut().unwrap();
    session.draft.columns[0].update_to = "'Updated name'".into();
    session.draft.columns[0].alias = Some("Dormant heading".into());
    session.draft.columns[0].show = false;
    session.draft.columns[0].sort = Some(DesignSort::Descending);
    session.draft.delete_distinct_row = true;
    session.revision += 1;
    let expected = state.query_design_draft().unwrap().clone();
    let request = state.query_design_request().unwrap();
    assert!(state.can_set_query_design_operation(DesignOperation::Update));
    assert!(state.can_set_query_design_operation(DesignOperation::Delete));
    assert!(state.set_query_design_operation(DesignOperation::Update));
    assert!(state.set_query_design_operation(DesignOperation::Delete));
    let mut deleted = expected.clone();
    deleted.operation = DesignOperation::Delete;
    assert_eq!(state.query_design_draft(), Some(&deleted));
    assert_ne!(state.query_design_request(), Some(request));
    assert!(state.set_query_design_operation(DesignOperation::Select));
    assert_eq!(state.query_design_draft(), Some(&expected));

    let session = state.query_design.session.as_mut().unwrap();
    session.draft.predicate = SelectPredicate::Distinct;
    session.revision += 1;
    let expected = state.query_design_draft().unwrap().clone();
    let request = state.query_design_request().unwrap();
    assert!(!state.can_set_query_design_operation(DesignOperation::Delete));
    assert!(!state.set_query_design_operation(DesignOperation::Delete));
    assert_eq!(state.query_design_request(), Some(request));
    assert_eq!(state.query_design_draft(), Some(&expected));
}

fn grid_session() -> Session {
    let mut session = Session::default();
    session.draft.operation = DesignOperation::Delete;
    session.draft.sources.push(DesignSource {
        id: 1,
        table: "Customers".into(),
        alias: None,
    });
    let mut wildcard = DesignColumn::field(1, "CustomerID".into());
    wildcard.expression = DesignExpression::AllFields(Some(1));
    let mut criteria = DesignColumn::field(1, "CustomerID".into());
    criteria.criteria.push("Is Null".into());
    session.draft.columns = vec![wildcard, criteria];
    session.metadata = metadata();
    session
}

#[test]
fn actual_delete_grid_hides_select_assignment_rows_and_role_menu_never_infers_global() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(800.0, 400.0))
        .build_ui_state(
            |ui, value: &mut (Session, bool)| value.1 |= design_grid(ui, &mut value.0),
            (grid_session(), false),
        );
    crate::configure(&harness.ctx);
    harness.run_steps(3);
    for row in ["Field:", "Table:", "Delete:", "Criteria:"] {
        assert!(harness.query_by_label(row).is_some(), "missing {row}");
    }
    for row in ["Sort:", "Show:", "Update To", "Update To 1", "Total:"] {
        assert!(harness.query_by_label(row).is_none(), "unexpected {row}");
    }
    harness.get_by_label("Delete: 1").click();
    harness.run_steps(2);
    harness.get_by_label("From").click();
    harness.run_steps(2);
    assert!(harness.state().1);
    assert_eq!(
        harness.state().0.draft.delete_target_mode,
        TargetMode::Explicit
    );
    assert_eq!(
        harness.state().0.draft.columns[0].delete_role,
        DeleteRole::From
    );
    assert!(
        build(&harness.state().0.draft, &harness.state().0.metadata)
            .unwrap()
            .sql
            .contains("[Customers].*")
    );
    harness.get_by_label("Delete: 1").click();
    harness.run_steps(2);
    harness.get_by_label("Where").click();
    harness.run_steps(2);
    assert_eq!(
        harness.state().0.draft.delete_target_mode,
        TargetMode::Explicit
    );
    assert!(matches!(
        build(&harness.state().0.draft, &harness.state().0.metadata),
        Err(QueryDesignError::NoDeleteTargets)
    ));
    harness.get_by_label("Delete: 2").click();
    harness.run_steps(2);
    assert!(harness.get_by_label("From").accesskit_node().is_disabled());
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(
        harness.state().0.draft.columns[1].delete_role,
        DeleteRole::Where
    );
}

#[test]
fn delete_ribbon_unique_records_uses_its_own_fact_without_backend_dispatch() {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .build_ui_state(
            |ui, value: &mut (State, Vec<Action>)| value.1.extend(value.0.show(ui)),
            (state(), Vec::new()),
        );
    crate::configure(&harness.ctx);
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Delete")
        .click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().0.query_design_draft().unwrap().operation,
        DesignOperation::Delete
    );
    harness
        .get_by_role_and_label(Role::Button, "Property Sheet")
        .click();
    harness.run_steps(3);
    assert!(
        harness
            .get_by_role_and_label(Role::CheckBox, "Unique Values")
            .accesskit_node()
            .is_disabled()
    );
    harness
        .get_by_role_and_label(Role::CheckBox, "Unique Records")
        .click();
    harness.run_steps(3);
    let draft = harness.state().0.query_design_draft().unwrap();
    assert!(draft.delete_distinct_row);
    assert_eq!(draft.predicate, SelectPredicate::All);
    assert!(harness.state().1.is_empty());
    assert!(
        harness
            .state_mut()
            .0
            .set_query_design_operation(DesignOperation::Select)
    );
    assert!(
        harness
            .state()
            .0
            .query_design_draft()
            .unwrap()
            .delete_distinct_row
    );
    assert_eq!(
        harness.state().0.query_design_draft().unwrap().predicate,
        SelectPredicate::All
    );
}

#[test]
fn select_wildcard_conversion_assigns_from_and_preserves_all_dormant_inputs() {
    let mut state = state();
    let session = state.query_design.session.as_mut().unwrap();
    let source = session.draft.sources[0].id;
    let mut wildcard = DesignColumn::field(source, "CustomerID".into());
    wildcard.expression = DesignExpression::AllFields(Some(source));
    wildcard.alias = Some("Dormant wildcard heading".into());
    wildcard.show = false;
    wildcard.sort = Some(DesignSort::Descending);
    wildcard.update_to = "'Dormant assignment'".into();
    session.draft.columns.insert(0, wildcard);
    session.draft.columns[1].criteria = vec!["Is Null".into()];
    session.draft.delete_distinct_row = true;
    session.revision += 1;
    let mut expected = session.draft.clone();
    expected.operation = DesignOperation::Delete;
    expected.delete_target_mode = TargetMode::Explicit;
    expected.columns[0].delete_role = DeleteRole::From;
    for column in &mut expected.columns[1..] {
        column.delete_role = DeleteRole::Where;
    }

    let mut harness = Harness::builder()
        .with_size(egui::vec2(1600.0, 900.0))
        .build_ui_state(
            |ui, value: &mut (State, Vec<Action>)| value.1.extend(value.0.show(ui)),
            (state, Vec::new()),
        );
    crate::configure(&harness.ctx);
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Delete")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().0.query_design_draft(), Some(&expected));
    assert!(harness.state().1.is_empty());
}

#[test]
fn delete_source_card_add_all_fields_sets_from_without_a_role_menu_action() {
    let mut session = Session::default();
    session.draft.operation = DesignOperation::Delete;
    session.draft.sources.push(DesignSource {
        id: 1,
        table: "Customers".into(),
        alias: None,
    });
    let mut criterion = DesignColumn::field(1, "CustomerID".into());
    criterion.criteria.push("Is Null".into());
    session.draft.columns.push(criterion);
    session.metadata = metadata();
    let original = session.draft.clone();
    let mut expected = original.clone();
    let mut wildcard = DesignColumn::field(1, String::new());
    wildcard.expression = DesignExpression::AllFields(Some(1));
    wildcard.delete_role = DeleteRole::From;
    expected.columns.push(wildcard);
    expected.delete_target_mode = TargetMode::Explicit;

    let mut harness = Harness::builder()
        .with_step_dt(1.0 / 60.0)
        .with_size(egui::vec2(600.0, 240.0))
        .build_ui_state(
            |ui, session: &mut Session| {
                source_area(ui, session, 160.0);
            },
            session,
        );
    crate::configure(&harness.ctx);
    harness.run_steps(3);
    harness.get_by_label("*").click();
    harness.run_steps(1);
    assert_eq!(harness.state().draft, original);
    harness.get_by_label("*").click();
    harness.run_steps(1);
    assert_eq!(harness.state().draft, expected);
    assert!(harness.state().error.is_none());
}
