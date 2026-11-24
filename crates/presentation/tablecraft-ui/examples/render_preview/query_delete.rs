//! Render the existing designer after real DELETE Field/role interactions.
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use tablecraft_builders::query::{
    DesignDeleteRole, DesignDeleteTargetMode, DesignExpression, DesignOperation,
};
use tablecraft_ui::preview::Preview;

const SETTLE_STEPS: usize = 3;

pub(super) fn prepare(harness: &mut Harness<'_, Preview>) {
    let label = harness
        .state()
        .state()
        .localizer
        .text("ribbon-query-delete");
    harness
        .get_by_role_and_label(Role::Button, &label)
        .click_accesskit();
    harness.run_steps(SETTLE_STEPS);

    let label = harness.state().state().localizer.text("qbe-field-input");
    harness
        .get_all_by_role_and_label(Role::TextInput, &label)
        .next()
        .expect("existing first Field editor")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste("*".into()));
    harness.run_steps(SETTLE_STEPS);

    let label = format!("{} 1", harness.state().state().localizer.text("qbe-delete"));
    harness.get_by_label(&label).click_accesskit();
    harness.run_steps(SETTLE_STEPS);
    let label = harness.state().state().localizer.text("qbe-delete-from");
    harness.get_by_label(&label).click_accesskit();
    harness.run_steps(SETTLE_STEPS);

    let draft = harness
        .state()
        .state()
        .query_design_draft()
        .expect("existing designer owns the edited draft");
    assert_eq!(draft.operation, DesignOperation::Delete);
    assert_eq!(draft.delete_target_mode, DesignDeleteTargetMode::Explicit);
    assert_eq!(draft.columns[0].delete_role, DesignDeleteRole::From);
    assert_eq!(
        draft.columns[0].expression,
        DesignExpression::AllFields(Some(1))
    );
    assert_eq!(draft.columns[1].delete_role, DesignDeleteRole::Where);
    assert_eq!(draft.columns[1].criteria, ["Like \"A*\"".to_string()]);
    assert!(!egui::Popup::is_any_open(&harness.ctx));

    harness.remove_cursor();
    harness.run_steps(SETTLE_STEPS);
}
