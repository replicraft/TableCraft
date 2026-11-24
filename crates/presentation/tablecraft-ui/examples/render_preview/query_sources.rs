//! Select an existing source-kind tab through its localized accessibility action.
use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use tablecraft_ui::preview::Preview;

const SETTLE_STEPS: usize = 3;

pub(super) fn is_mode(mode: &str) -> bool {
    matches!(mode, "none" | "queries" | "both")
}

pub(super) fn prepare(harness: &mut Harness<'_, Preview>, mode: &str) {
    let key = match mode {
        "queries" => "qbe-queries",
        "both" => "qbe-both",
        _ => unreachable!("preview setting is validated before scene preparation"),
    };
    let label = harness.state().state().localizer.text(key);
    let request = harness.state().state().query_design_request();
    let previous_rows = harness
        .state()
        .state()
        .query_data
        .as_ref()
        .map(|data| data.rows.as_ptr());
    harness
        .get_all_by_role_and_label(Role::Button, &label)
        .find(|node| node.accesskit_node().toggled().is_some())
        .expect("real selectable source-kind tab")
        .click_accesskit();
    harness.run_steps(SETTLE_STEPS);
    assert_eq!(harness.state().state().query_design_request(), request);
    assert_eq!(
        harness
            .state()
            .state()
            .query_data
            .as_ref()
            .map(|data| data.rows.as_ptr()),
        previous_rows
    );
    assert_eq!(harness.state().state().query_design_request_id(), None);
    harness.remove_cursor();
    harness.run_steps(SETTLE_STEPS);
}
