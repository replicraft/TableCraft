//! Existing definition Save keeps real identity and publishes only a guarded reopen.
use crate::workspace::test_support::{finish_reads, finish_schema_save, query_clock};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement as oracle, select as raw,
};
use tablecraft_ui::{ObjectKind, ObjectTarget, SavedQuerySqlEligibility};

fn request<'a>(
    projections: &'a [raw::Projection<'a>],
    parameters: &'a [raw::Parameter<'a>],
) -> raw::Request<'a> {
    raw::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters,
        projections,
        selection: Some("([Id] = 1)"),
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

#[test]
fn full_saved_sql_shortcut_replaces_modifiers_aliases_and_filter_then_runs_typed_parameters() {
    let parameters = [raw::Parameter {
        name: "wanted",
        native_type: 4,
        length: None,
    }];
    let old = [raw::Projection {
        expression: "[wanted]",
        alias: Some("Before"),
    }];
    let projections = [
        raw::Projection {
            expression: "[wanted]",
            alias: Some("After"),
        },
        raw::Projection {
            expression: "[Id]",
            alias: Some("ID"),
        },
    ];
    let order = [raw::Sort {
        expression: "[ID]",
        direction: Some("D"),
    }];
    let mut replacement = request(&projections, &parameters);
    replacement.flags = 18;
    replacement.top = Some("1");
    replacement.selection = Some("([Id] = 2)");
    replacement.order_by = &order;
    let source = oracle::source(
        Case::Ordinary,
        request(&old, &parameters),
        replacement,
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let (_directory, path, clock, mut harness) = query_clock::opened(&source.before, reading);
    let database = harness.state().state.database.as_ref().unwrap();
    let query = database
        .queries
        .iter()
        .find(|query| query.name == "Target")
        .unwrap();
    // NO_CLONE: Open owns its target name beyond the borrowed catalog lookup;
    // the live database keeps its separate immutable catalog entry.
    let target = ObjectTarget {
        document_revision: database.document_revision,
        kind: ObjectKind::SavedQuery {
            object_id: query.object_id,
            name: query.name.clone(),
        },
    };
    harness.state_mut().open_object(target);
    finish_reads(&mut harness);
    let tab = harness.state().state.active_object().unwrap();
    assert_eq!(clock.calls(), 0, "inspection must not acquire DateUpdate");
    assert_eq!(
        harness.state().state.saved_query_sql_eligibility(),
        Some(SavedQuerySqlEligibility::QualifiedQueryBody)
    );
    assert!(harness.state().state.can_edit_saved_query_sql());
    assert!(!harness.state().state.has_modified_saved_query_sql());
    assert_eq!(std::fs::read(&path).unwrap(), source.before);

    let proposed = concat!(
        "PARAMETERS [wanted] LONG; ",
        "SELECT DISTINCT TOP 1 [wanted] AS [After], [Id] AS [ID] ",
        "FROM [Items] WHERE [Id] = 2 ORDER BY [ID] DESC;",
    );
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "SQL query")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(proposed.into()));
    harness.run_steps(2);
    assert!(harness.state().state.has_modified_saved_query_sql());
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Run saved query")
            .accesskit_node()
            .is_disabled()
    );
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(2);
    finish_schema_save(&mut harness);
    assert!(!harness.state().editing.has_save());
    assert!(
        harness
            .state()
            .state
            .saved_query_sql_save_status()
            .is_none()
    );
    assert!(!harness.state().state.has_modified_saved_query_sql());
    assert!(!harness.state().state.query_creation_name_open());
    assert_eq!(clock.calls(), 1);
    let fresh_tab = harness.state().state.active_object().unwrap();
    assert_eq!(fresh_tab.id, tab.id, "ordinary Save retains the editor tab");
    assert!(fresh_tab.target.document_revision > tab.target.document_revision);
    assert!(!harness.state().state.can_activate_object(&tab));
    let (original, authored, _, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(original, proposed);
    assert_eq!(authored, proposed);
    let actual = std::fs::read(&path).unwrap();
    assert_eq!(actual.len(), source.expected.len());
    assert!(actual.iter().zip(&source.expected).all(|(a, b)| a == b));
    assert!(!journal_path(&path).exists());

    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(2);
    assert!(harness.state().state.parameter_prompt_open());
    assert!(
        harness
            .query_by_role_and_label(Role::ComboBox, "wanted")
            .is_none()
    );
    harness
        .get_by_role_and_label(Role::TextInput, "wanted")
        .focus();
    harness.run_steps(1);
    harness.event(Event::Paste("77".into()));
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Button, "OK")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    assert!(!harness.state().state.parameter_prompt_open());
    assert_eq!(harness.get_all_by_role(Role::GridCell).count(), 2);
    for (column, expected) in ["77", "2"].into_iter().enumerate() {
        harness
            .get_all_by_role(Role::GridCell)
            .nth(column)
            .unwrap()
            .click();
        harness.run_steps(2);
        assert_eq!(harness.state().state.selected_cell_text(), Some(expected));
    }
    assert_eq!(clock.calls(), 1, "Run does not acquire a save clock");
    assert_eq!(std::fs::read(&path).unwrap(), actual);
    assert!(!harness.state().editing.has_save());
}
