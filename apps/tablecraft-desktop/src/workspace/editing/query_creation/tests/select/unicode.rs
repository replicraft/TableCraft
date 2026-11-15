//! A native-width Unicode prompt travels through real saved-query UI input.
use super::super::{
    local_select::{Expected, assert_result, complete},
    name, opened_source, scratch, sql,
};
use super::{enter_parameter, request, source};
use crate::workspace::test_support::finish_reads;
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use std::fs;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, select as native,
};

#[test]
fn native_width_unicode_parameter_saved_prompt_retains_exact_name_and_declared_long_input() {
    let prompt = "新".repeat(255);
    assert_eq!(prompt.len(), 765);
    assert_eq!(prompt.encode_utf16().count(), 255);
    let quoted = format!("[{prompt}]");
    let projections = [native::Projection {
        expression: &quoted,
        alias: Some("Answer"),
    }];
    let parameters = [native::Parameter {
        name: &prompt,
        native_type: 4,
        length: None,
    }];
    let mut expected = request(&projections);
    expected.parameters = &parameters;
    expected.selection = Some("([Id] = 1)");
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, expected));
    scratch(&mut harness);
    let authored =
        format!("PARAMETERS {quoted} LONG; SELECT {quoted} AS [Answer] FROM Items WHERE Id=1");
    sql(&mut harness, &authored);
    let old = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    complete(&mut harness, &path, &source, clock.as_ref(), &old);
    let (original, proposed, _, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(original, authored);
    assert_eq!(proposed, authored);

    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(2);
    assert!(harness.state().state.parameter_prompt_open());
    harness.get_by_role_and_label(Role::TextInput, &prompt);
    // The real shared harness is 1000x760 at scale1. The long caption must not
    // push the editable value or either decision button outside that viewport.
    for (role, label) in [
        (Role::TextInput, prompt.as_str()),
        (Role::Button, "OK"),
        (Role::Button, "Cancel"),
    ] {
        let node = harness.get_by_role_and_label(role, label);
        let bounds = node
            .accesskit_node()
            .data()
            .bounds()
            .expect("actual prompt control bounds");
        assert!(
            bounds.x0 >= 0.0 && bounds.y0 >= 0.0 && bounds.x1 <= 1000.0 && bounds.y1 <= 760.0,
            "prompt control must fit the real viewport: {bounds:?}"
        );
    }
    // LONG comes from the actual stored declaration, rather than choosing a
    // carrier from input text or NULL. VALUE's type selector must not appear.
    assert!(
        harness
            .query_by_role_and_label(Role::ComboBox, &prompt)
            .is_none()
    );
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().state.parameter_prompt_open());
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::TextInput, &prompt);
    enter_parameter(&mut harness, &prompt, "77");
    finish_reads(&mut harness);
    assert!(!harness.state().state.parameter_prompt_open());
    assert_result(
        &mut harness,
        &Expected {
            columns: &["Answer"],
            rows: &[&[Some("77")]],
        },
    );
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.expected);

    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(
        harness
            .get_by_role_and_label(Role::TextInput, &prompt)
            .value()
            .as_deref(),
        Some("77")
    );
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().state.parameter_prompt_open());
    assert_eq!(harness.state().state.selected_cell_text(), Some("77"));
    assert_eq!(clock.calls(), 1);
    assert!(!harness.state().editing.has_save());
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
}
