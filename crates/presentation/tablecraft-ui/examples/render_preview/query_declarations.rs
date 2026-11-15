//! Open the real declaration widgets through their public accessibility actions.
use egui::{Event, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use tablecraft_ui::preview::Preview;

const SETTLE_STEPS: usize = 3;
const PROMPT: &str = "[Customer's last name?]";

pub(super) fn is_mode(mode: &str) -> bool {
    matches!(mode, "none" | "dialog" | "types")
}

pub(super) fn prepare(harness: &mut Harness<'_, Preview>, mode: &str) {
    let parameters = harness.state().state().localizer.text("qbe-parameters");
    harness
        .get_by_role_and_label(Role::Button, &parameters)
        .click_accesskit();
    harness.run_steps(SETTLE_STEPS);

    let name = format!(
        "{} 1",
        harness.state().state().localizer.text("qbe-parameter-name")
    );
    harness
        .get_by_role_and_label(Role::TextInput, &name)
        .focus();
    harness.run_steps(1);
    harness.event(Event::Paste(PROMPT.into()));
    harness.run_steps(SETTLE_STEPS);

    let data_type = format!(
        "{} 1",
        harness
            .state()
            .state()
            .localizer
            .text("qbe-parameter-data-type")
    );
    harness
        .get_by_role_and_label(Role::ComboBox, &data_type)
        .click_accesskit();
    harness.run_steps(SETTLE_STEPS);
    let short_text = harness.state().state().localizer.text("qbe-parameter-text");
    harness.get_by_label(&short_text).click_accesskit();
    harness.run_steps(SETTLE_STEPS);
    assert!(!egui::Popup::is_any_open(&harness.ctx));

    if mode == "types" {
        harness
            .get_by_role_and_label(Role::ComboBox, &data_type)
            .click_accesskit();
        harness.run_steps(SETTLE_STEPS);
        assert!(egui::Popup::is_any_open(&harness.ctx));
    }
    // Remove the pointer so a tooltip cannot obscure the declaration/menu.
    harness.remove_cursor();
    harness.run_steps(SETTLE_STEPS);
}
