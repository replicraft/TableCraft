//! Real field owners restore baseline role/mode without erasing later targets.
use super::super::FieldInputs;
use super::{edit, harness, raw, state};
use egui::{Key, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tablecraft_builders::query::{
    DesignColumn, DesignDeleteRole as RoleChoice, DesignDeleteTargetMode as Mode, DesignExpression,
    DesignOperation, DesignSource, QueryDesignDraft, QueryDesignError, build, set_delete_role,
    set_operation,
};

fn draft() -> QueryDesignDraft {
    let mut column = DesignColumn::field(1, "CustomerID".into());
    column.alias = Some("Original heading".into());
    QueryDesignDraft {
        operation: DesignOperation::Delete,
        sources: vec![DesignSource {
            id: 1,
            table: "Customers".into(),
            alias: None,
        }],
        columns: vec![column],
        ..QueryDesignDraft::default()
    }
}

fn record(inputs: &mut FieldInputs, draft: &QueryDesignDraft) {
    inputs
        .record(
            0,
            &draft.columns[0],
            draft.delete_target_mode,
            "*".into(),
            true,
            Some(1),
        )
        .unwrap();
}

fn from(draft: &mut QueryDesignDraft, index: usize, source: u64) {
    draft.columns[index].expression = DesignExpression::AllFields(Some(source));
    set_delete_role(draft, index, RoleChoice::From).unwrap();
}

#[test]
fn shared_snapshot_cancel_restores_real_global_baseline_independently_for_each_owner() {
    let mut draft = draft();
    let expected = draft.clone();
    let mut inputs = FieldInputs::default();
    record(&mut inputs, &draft);
    from(&mut draft, 0, 1);
    let mut parked = inputs.snapshot();
    let mut parked_draft = draft.clone();
    assert!(inputs.cancel(0, &mut draft).unwrap());
    assert_eq!(draft, expected);
    assert_eq!(inputs.text(0), None);
    assert_eq!(parked.text(0), Some("*"));
    assert_eq!(parked_draft.delete_target_mode, Mode::Explicit);
    assert_eq!(parked_draft.columns[0].delete_role, RoleChoice::From);
    assert!(parked.cancel(0, &mut parked_draft).unwrap());
    assert_eq!(parked_draft, expected);
    assert_eq!(parked.text(0), None);

    let mut explicit = expected;
    explicit.delete_target_mode = Mode::Explicit;
    let mut inputs = FieldInputs::default();
    record(&mut inputs, &explicit);
    from(&mut explicit, 0, 1);
    assert!(inputs.cancel(0, &mut explicit).unwrap());
    assert_eq!(explicit.delete_target_mode, Mode::Explicit);
    assert_eq!(explicit.columns[0].delete_role, RoleChoice::Where);
}

#[test]
fn later_from_target_survives_cancel_and_conflicting_from_baseline_keeps_raw_owner() {
    let mut draft = draft();
    let mut inputs = FieldInputs::default();
    record(&mut inputs, &draft);
    from(&mut draft, 0, 1);
    draft.sources.push(DesignSource {
        id: 2,
        table: "Orders".into(),
        alias: None,
    });
    draft.columns.push(DesignColumn::field(2, "ID".into()));
    from(&mut draft, 1, 2);
    assert!(inputs.cancel(0, &mut draft).unwrap());
    assert_eq!(draft.delete_target_mode, Mode::Explicit);
    assert_eq!(draft.columns[0].delete_role, RoleChoice::Where);
    assert_eq!(draft.columns[1].delete_role, RoleChoice::From);
    assert_eq!(
        draft.columns[1].expression,
        DesignExpression::AllFields(Some(2))
    );

    let mut inputs = FieldInputs::default();
    from(&mut draft, 0, 1);
    record(&mut inputs, &draft);
    set_delete_role(&mut draft, 1, RoleChoice::Where).unwrap();
    draft.columns[0].expression = DesignExpression::AllFields(Some(2));
    draft.columns[1].expression = DesignExpression::AllFields(Some(1));
    set_delete_role(&mut draft, 1, RoleChoice::From).unwrap();
    let expected = draft.clone();
    assert!(inputs.cancel(0, &mut draft).is_err());
    assert_eq!(draft, expected);
    assert_eq!(inputs.text(0), Some("*"));
    set_delete_role(&mut draft, 1, RoleChoice::Where).unwrap();
    assert!(inputs.cancel(0, &mut draft).unwrap());
    assert_eq!(draft.columns[0].delete_role, RoleChoice::From);
    assert_eq!(
        draft.columns[0].expression,
        DesignExpression::AllFields(Some(1))
    );
}

#[test]
fn actual_field_and_role_controls_cancel_back_to_original_scalar_where_global() {
    let mut state = state();
    assert!(state.set_query_design_operation(DesignOperation::Delete));
    let baseline = state.query_design_draft().unwrap().clone();
    let sql = state.sql.clone();
    let mut harness = harness(state);
    edit(&mut harness, 0, "*");
    harness.get_by_label("Delete: 1").click();
    harness.run_steps(2);
    harness.get_by_label("From").click();
    harness.run_steps(2);
    assert_eq!(
        harness
            .state()
            .query_design_draft()
            .unwrap()
            .delete_target_mode,
        Mode::Explicit
    );
    harness
        .get_all_by_role_and_label(Role::TextInput, "Field expression")
        .next()
        .unwrap()
        .focus();
    harness.run_steps(1);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state().query_design_draft(), Some(&baseline));
    assert_eq!(raw(harness.state(), 0), None);
    assert_eq!(harness.state().sql, sql);
}

#[test]
fn scalar_text_on_from_stays_unresolved_without_replacing_actual_wildcard_or_sql() {
    let mut state = state();
    assert!(state.set_query_design_operation(DesignOperation::Delete));
    let session = state.query_design.session.as_mut().unwrap();
    from(&mut session.draft, 0, 1);
    session.revision += 1;
    let baseline = state.query_design_draft().unwrap().clone();
    let sql = state.sql.clone();
    let mut harness = harness(state);
    edit(&mut harness, 0, "CustomerID");
    assert_eq!(raw(harness.state(), 0), Some("CustomerID"));
    assert!(harness.state().has_unresolved_query_design_edits());
    assert_eq!(harness.state().query_design_draft(), Some(&baseline));
    assert_eq!(harness.state().sql, sql);
    assert!(harness.state_mut().show_query_design_sql().is_none());
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(raw(harness.state(), 0), None);
    assert_eq!(harness.state().query_design_draft(), Some(&baseline));
    assert!(!harness.state().has_unresolved_query_design_edits());
}

#[test]
fn conversion_rebases_only_live_cancel_scope_while_shared_payload_and_parked_scope_remain_independent()
 {
    let mut original = draft();
    original.operation = DesignOperation::Select;
    original.columns[0].expression = DesignExpression::AllFields(Some(1));
    let mut current = original.clone();
    let mut inputs = FieldInputs::default();
    inputs
        .record(
            0,
            &current.columns[0],
            current.delete_target_mode,
            "[Edited heading]: *".into(),
            true,
            Some(1),
        )
        .unwrap();
    current.columns[0].alias = Some("Edited heading".into());
    let mut parked_inputs = inputs.snapshot();
    let mut parked_draft = current.clone();
    set_operation(&mut current, DesignOperation::Delete).unwrap();
    inputs.convert_delete_baselines(&current);
    assert_eq!(current.columns[0].delete_role, RoleChoice::From);
    assert_eq!(current.delete_target_mode, Mode::Explicit);
    assert!(inputs.cancel(0, &mut current).unwrap());
    let mut expected = original.clone();
    expected.operation = DesignOperation::Delete;
    expected.columns[0].delete_role = RoleChoice::From;
    expected.delete_target_mode = Mode::Explicit;
    assert_eq!(current, expected);
    assert_eq!(parked_inputs.text(0), Some("[Edited heading]: *"));
    assert!(parked_inputs.cancel(0, &mut parked_draft).unwrap());
    assert_eq!(parked_draft, original);

    let mut scalar = draft();
    scalar.operation = DesignOperation::Select;
    let original = scalar.clone();
    let mut inputs = FieldInputs::default();
    record(&mut inputs, &scalar);
    scalar.columns[0].expression = DesignExpression::AllFields(Some(1));
    set_operation(&mut scalar, DesignOperation::Delete).unwrap();
    inputs.convert_delete_baselines(&scalar);
    assert!(inputs.cancel(0, &mut scalar).unwrap());
    let mut expected = original;
    expected.operation = DesignOperation::Delete;
    assert_eq!(scalar, expected);
}

#[test]
fn actual_pending_complete_wildcard_alias_conversion_cancel_restores_from_explicit_baseline() {
    let mut state = state();
    let session = state.query_design.session.as_mut().unwrap();
    session.draft.columns[0].expression = DesignExpression::AllFields(Some(1));
    session.revision += 1;
    let mut expected = state.query_design_draft().unwrap().clone();
    expected.operation = DesignOperation::Delete;
    expected.columns[0].delete_role = RoleChoice::From;
    expected.delete_target_mode = Mode::Explicit;
    let mut harness = harness(state);
    edit(&mut harness, 0, "[Edited heading]: *");
    assert!(!harness.state().has_unresolved_query_design_edits());
    harness
        .get_by_role_and_label(Role::Button, "Delete")
        .click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().query_design_draft().unwrap().operation,
        DesignOperation::Delete
    );
    assert_eq!(
        harness.state().query_design_draft().unwrap().columns[0].delete_role,
        RoleChoice::From
    );
    assert_eq!(
        harness.state().query_design_draft().unwrap().columns[0]
            .alias
            .as_deref(),
        Some("Edited heading")
    );
    harness
        .get_all_by_role_and_label(Role::TextInput, "Field expression")
        .next()
        .unwrap()
        .focus();
    harness.run_steps(1);
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert_eq!(harness.state().query_design_draft(), Some(&expected));
    assert_eq!(raw(harness.state(), 0), None);
}

#[test]
fn scalar_cancel_after_converted_target_removal_keeps_explicit_incomplete_scope() {
    let mut current = draft();
    current.operation = DesignOperation::Select;
    let mut wildcard = DesignColumn::field(1, String::new());
    wildcard.expression = DesignExpression::AllFields(Some(1));
    current.columns.push(wildcard);
    let original_scalar = current.columns[0].clone();
    let mut inputs = FieldInputs::default();
    record(&mut inputs, &current);
    current.columns[0].alias = Some("Pending scalar heading".into());

    set_operation(&mut current, DesignOperation::Delete).unwrap();
    inputs.convert_delete_baselines(&current);
    assert_eq!(current.delete_target_mode, Mode::Explicit);
    assert_eq!(current.columns[1].delete_role, RoleChoice::From);
    current.columns.remove(1);
    inputs.remove_column(1);
    assert_eq!(current.delete_target_mode, Mode::Explicit);
    assert!(inputs.cancel(0, &mut current).unwrap());
    assert_eq!(current.columns, vec![original_scalar]);
    assert_eq!(current.delete_target_mode, Mode::Explicit);
    assert_eq!(inputs.text(0), None);
    assert!(matches!(
        build(&current, &super::super::super::tests::metadata()),
        Err(QueryDesignError::NoDeleteTargets)
    ));
}
