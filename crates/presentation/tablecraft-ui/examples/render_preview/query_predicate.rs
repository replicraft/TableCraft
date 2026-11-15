//! Source-free captures exercise the real Ribbon and property widgets.
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use tablecraft_ui::preview::Preview;

const SETTLE_STEPS: usize = 3;

pub(super) fn is_mode(mode: &str) -> bool {
    matches!(
        mode,
        "none" | "custom" | "invalid" | "properties" | "choices"
    )
}

pub(super) fn prepare(harness: &mut Harness<'_, Preview>, mode: &str) {
    let return_label = harness.state().state().localizer.text("qbe-return-input");
    if mode == "choices" {
        let label = harness.state().state().localizer.text("ribbon-return");
        harness
            .get_by_role_and_label(Role::ComboBox, &label)
            .click();
        harness.run_steps(SETTLE_STEPS);
        return;
    }

    harness
        .get_by_role_and_label(Role::TextInput, &return_label)
        .focus();
    harness.run_steps(SETTLE_STEPS);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    let text = if mode == "invalid" { "0%" } else { "17%" };
    harness.event(Event::Paste(text.into()));
    harness.run_steps(SETTLE_STEPS);

    if mode == "properties" {
        let label = harness.state().state().localizer.text("qbe-property-sheet");
        harness.get_by_role_and_label(Role::Button, &label).click();
        harness.run_steps(SETTLE_STEPS);
        let label = harness.state().state().localizer.text("qbe-unique-values");
        harness
            .get_by_role_and_label(Role::CheckBox, &label)
            .click();
        harness.run_steps(SETTLE_STEPS);
    }
    harness.remove_cursor();
    harness.run_steps(SETTLE_STEPS);
}
