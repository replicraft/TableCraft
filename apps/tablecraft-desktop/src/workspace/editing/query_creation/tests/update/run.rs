//! Save is inert; each explicit Run separately acquires parameters and review.
use super::super::{
    accept_name,
    local_select::{Expected, assert_result},
    name, opened_source, raw, saved, scratch, sql,
};
use crate::workspace::{
    Desktop,
    test_support::{finish_reads, finish_save, finish_schema_save},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::{fs, path::Path};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::{SaveOutcome, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::{
    creation::{local_select::Case, update},
    writable,
};
use tablecraft_ui::{ObjectKind, ObjectTarget};

const SQL: &str = " PARAMETERS [Floor] LONG;\n UPDATE [Items] SET [Items].[Score] = \
    [Items].[Score] + 7 WHERE [Items].[Id] >= [Floor]; -- exact authored body\n";

fn source() -> raw::Source {
    let parameters = [update::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let assignments = [update::Assignment {
        target: "[Items].[Score]",
        expression: "([Items].[Score] + 7)",
    }];
    let source = update::source(
        Case::Ordinary,
        update::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            parameters: &parameters,
            assignments: &assignments,
            selection: Some("([Items].[Id] >= [Floor])"),
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    raw::Source {
        before: source.before,
        expected: source.expected,
        native_query_id: source.native_query_id,
    }
}

fn image(path: &Path, expected: &[u8]) {
    let actual = fs::read(path).unwrap();
    let difference = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(
        actual.len() == expected.len() && difference.is_none(),
        "complete cumulative image lengths {} / {}, first difference {difference:?}",
        actual.len(),
        expected.len()
    );
}

fn run(harness: &mut Harness<'_, Desktop>) {
    let button = harness.get_by_role_and_label(Role::Button, "Run saved query");
    assert!(!button.accesskit_node().is_disabled());
    button.click_accesskit();
    harness.run_steps(1);
    finish_reads(harness);
    assert!(harness.state().state.parameter_prompt_open());
    harness.get_by_role_and_label(Role::TextInput, "Floor");
}

fn floor(harness: &mut Harness<'_, Desktop>) {
    harness
        .get_by_role_and_label(Role::TextInput, "Floor")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Text("2".into()));
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Button, "OK")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(harness);
    assert!(harness.state().state.query_action_dialog_open());
    assert!(harness.state().editing.query_action_review.is_some());
}

fn journey(saved_source: bool) {
    let (_directory, path, source, clock, mut harness) = opened_source(source());
    if saved_source {
        saved(&mut harness, "Saved");
    } else {
        scratch(&mut harness);
    }
    let source_tab = harness.state().state.active_object().unwrap();
    sql(&mut harness, SQL);
    let dirty_epoch = saved_source.then(|| harness.state().state.saved_query_sql().unwrap().2);
    name(&mut harness, saved_source);
    accept_name(&mut harness);
    finish_schema_save(&mut harness);
    let created = harness.state().state.active_object().unwrap();
    assert!(
        matches!(&created.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Created")
    );
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, SQL);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().0, SQL);
    assert!(
        harness.state().state.saved_query_uses_inert_sql_view(
            harness.state().state.selected_saved_target().unwrap()
        )
    );
    assert!(
        !harness
            .state()
            .state
            .can_run_saved_query(harness.state().state.selected_saved_target().unwrap(), &[])
    );
    let epoch = harness.state().state.saved_query_sql().unwrap().2;
    assert_eq!(clock.calls(), 1);
    image(&path, &source.expected);
    assert!(!journal_path(&path).exists());

    run(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().state.parameter_prompt_open());
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().editing.has_save());
    assert_eq!(
        harness.state().state.active_object().as_ref(),
        Some(&created)
    );
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, SQL);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().2, epoch);
    image(&path, &source.expected);
    assert_eq!(clock.calls(), 1);

    run(&mut harness);
    floor(&mut harness);
    let declined = harness
        .state()
        .editing
        .query_action_review
        .as_ref()
        .unwrap()
        .0;
    harness
        .get_by_role_and_label(Role::Button, "No")
        .click_accesskit();
    harness.run_steps(2);
    // The actual declined review cannot later be applied by a queued command.
    harness.state_mut().apply_query_action(declined);
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().editing.has_save());
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, SQL);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().2, epoch);
    image(&path, &source.expected);
    assert!(!journal_path(&path).exists());
    assert_eq!(clock.calls(), 1);

    // NO_CLONE: Keep the independently authored query-created image for Cancel
    // and No, while this distinct raw image represents the accepted row update.
    let after_rows = writable::replace_rows(source.expected.clone(), &[(1, 10), (2, 27), (3, 37)]);
    run(&mut harness);
    floor(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, "Yes")
        .click_accesskit();
    harness.run_steps(1);
    let report = finish_save(&mut harness);
    assert!(matches!(report.outcome, SaveOutcome::Saved { receipt }
        if receipt.matched_rows == Some(2) && receipt.changed_rows == Some(2)
            && receipt.schema_change.is_none() && receipt.query_change.is_none()));
    image(&path, &after_rows);
    harness
        .get_by_role_and_label(Role::Button, "Close")
        .click_accesskit();
    harness.run_steps(1);
    finish_schema_save(&mut harness);
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, created.id);
    assert!(fresh.target.document_revision > created.target.document_revision);
    assert!(!harness.state().state.object_tab_is_current(&created));
    assert_eq!(harness.state().state.saved_query_sql().unwrap().0, SQL);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, SQL);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().2, epoch);
    assert!(
        harness.state().state.saved_query_uses_inert_sql_view(
            harness.state().state.selected_saved_target().unwrap()
        )
    );
    assert!(!harness.state().editing.has_save());
    assert!(!harness.state().state.query_action_dialog_open());
    assert_eq!(clock.calls(), 1);
    image(&path, &after_rows);
    assert!(!journal_path(&path).exists());

    // Read through the actual browser owner; native stored definition/catalog,
    // captured dates and all unrelated bytes are also pinned by the full image.
    harness.state_mut().open_object(ObjectTarget {
        document_revision: fresh.target.document_revision,
        kind: ObjectKind::Table {
            name: "Items".into(),
        },
    });
    harness.run_steps(1);
    finish_reads(&mut harness);
    assert_result(
        &mut harness,
        &Expected {
            columns: &["Id", "Score"],
            rows: &[
                &[Some("1"), Some("10")],
                &[Some("2"), Some("27")],
                &[Some("3"), Some("37")],
            ],
        },
    );
    if let Some(epoch) = dirty_epoch {
        let original = harness
            .state()
            .state
            .object_tabs()
            .into_iter()
            .find(|tab| tab.id == source_tab.id)
            .unwrap();
        assert!(
            matches!(&original.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Saved")
        );
        harness.state_mut().activate_object(original);
        harness.run_steps(1);
        finish_reads(&mut harness);
        assert_eq!(harness.state().state.saved_query_sql().unwrap().1, SQL);
        assert_eq!(harness.state().state.saved_query_sql().unwrap().2, epoch);
        assert!(harness.state().state.saved_query_sql_dirty());
    }
    assert_eq!(clock.calls(), 1);
    image(&path, &after_rows);
}

#[test]
fn saved_update_explicit_run_cancel_no_yes_uses_actual_parameter_and_action_owners() {
    journey(false);
}

#[test]
fn saved_update_action_refresh_keeps_parked_dirty_saved_sql_after_save_as() {
    journey(true);
}

#[test]
fn fresh_native_update_sql_view_runs_through_observed_kind_without_creation_authority() {
    use crate::workspace::test_support::query_clock;
    use tablecraft_core::values::ExtendedDateTime;
    use tablecraft_expressions::functions::dates::clock::ClockReading;

    let source = source();
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    // This is an ordinary fresh file Open of the independently authored stored
    // UPDATE. No creation review, receipt, retained tab or witness is installed.
    let (_directory, path, clock, mut harness) = query_clock::opened(&source.expected, reading);
    harness
        .get_by_role_and_label(Role::Button, "Created")
        .click_secondary();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "SQL View")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    let tab = harness.state().state.active_object().unwrap();
    assert!(matches!(&tab.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Created"));
    let (_, text, epoch, _) = harness.state().state.saved_query_sql().unwrap();
    // NO_CLONE: Retain the observed native syntax independently while the real
    // action actor refreshes the live document and restores its authored owner.
    let text = text.to_owned();
    assert!(
        harness.state().state.saved_query_uses_inert_sql_view(
            harness.state().state.selected_saved_target().unwrap()
        )
    );
    assert!(
        !harness
            .state()
            .state
            .can_run_saved_query(harness.state().state.selected_saved_target().unwrap(), &[])
    );
    assert!(!harness.state().state.can_edit_saved_query_sql());
    assert!(harness.state().state.query_creation_save_status().is_none());
    assert_eq!(clock.calls(), 0);
    image(&path, &source.expected);

    // NO_CLONE: The expected pre-action image remains available independently
    // from the cumulative raw image whose two matching row values change.
    let expected = writable::replace_rows(source.expected.clone(), &[(1, 10), (2, 27), (3, 37)]);
    run(&mut harness);
    floor(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, "Yes")
        .click_accesskit();
    harness.run_steps(1);
    let report = finish_save(&mut harness);
    assert!(matches!(report.outcome, SaveOutcome::Saved { receipt }
        if receipt.matched_rows == Some(2) && receipt.changed_rows == Some(2)
            && receipt.schema_change.is_none() && receipt.query_change.is_none()));
    image(&path, &expected);
    harness
        .get_by_role_and_label(Role::Button, "Close")
        .click_accesskit();
    harness.run_steps(1);
    finish_schema_save(&mut harness);
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, tab.id);
    assert!(fresh.target.document_revision > tab.target.document_revision);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, text);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().2, epoch);
    assert!(!harness.state().editing.has_save());
    assert_eq!(clock.calls(), 0);
    image(&path, &expected);
    assert!(!journal_path(&path).exists());
}
