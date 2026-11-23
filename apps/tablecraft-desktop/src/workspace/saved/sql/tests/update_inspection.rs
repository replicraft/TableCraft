//! Real Navigation SQL View → Worker inspection; no action run or save authority.
use crate::workspace::test_support::{finish_reads, query_clock};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::journal_path;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::{
    creation::{local_select::Case, update as raw},
    fitting_select::storage_pair,
};
use tablecraft_ui::{ObjectKind, ObjectTarget, SavedQuerySqlEligibility};

#[test]
fn actual_saved_update_navigation_sql_view_displays_inert_name2_and_parameter_syntax() {
    let parameters = [raw::Parameter {
        name: "User Name",
        native_type: 10,
        length: None,
    }];
    let assignments = [
        raw::Assignment {
            target: "[Items].[Id]",
            expression: "'foo'",
        },
        raw::Assignment {
            target: "[Table2].[col1]",
            expression: "[User Name]",
        },
    ];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "StoredUpdate",
            table: "Items",
            source_alias: None,
            parameters: &parameters,
            assignments: &assignments,
            selection: Some("[Table2].[col1] IS NOT NULL"),
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let (_directory, path, clock, mut harness) = query_clock::opened(&source.expected, reading);
    let initial = harness.state().state.active_object().unwrap();
    assert!(matches!(&initial.target.kind, ObjectKind::Table { name } if name == "Items"));
    harness
        .get_by_role_and_label(Role::Button, "StoredUpdate")
        .click_secondary();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "SQL View")
        .click();
    harness.run_steps(2);
    finish_reads(&mut harness);
    let state = &harness.state().state;
    let tab = state.active_object().unwrap();
    assert_ne!(tab.id, initial.id);
    assert!(state.object_tab_is_current(&initial));
    assert!(
        matches!(tab.target.kind, ObjectKind::SavedQuery { ref name, .. } if name == "StoredUpdate")
    );
    let (original, proposed, _, eligibility) = state.saved_query_sql().unwrap();
    assert_eq!(original, proposed);
    assert_eq!(eligibility, SavedQuerySqlEligibility::QualifiedDefinition);
    assert!(state.can_edit_saved_query_sql());
    assert!(!state.can_review_saved_query_sql());
    assert!(!state.has_modified_saved_query_sql());
    let expected = parse_query(
        "PARAMETERS [User Name] TEXT; UPDATE [Items] SET [Items].[Id] = 'foo', \
         [Table2].[col1] = [User Name] WHERE [Table2].[col1] IS NOT NULL;",
        ParseLimits::default(),
    )
    .unwrap();
    assert_eq!(
        parse_query(proposed, ParseLimits::default())
            .unwrap()
            .query(),
        expected.query()
    );
    let editor = harness.get_by_role_and_label(Role::MultilineTextInput, "SQL query");
    assert_eq!(editor.accesskit_node().value().as_deref(), Some(proposed));
    assert!(!editor.accesskit_node().is_read_only());
    assert!(!harness.state().editing.has_save());
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
}

#[test]
fn explicit_sql_view_of_current_saved_owner_preserves_dirty_text_and_epoch() {
    let [before, _] = storage_pair();
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let (_directory, path, clock, mut harness) = query_clock::opened(&before, reading);
    let database = harness.state().state.database.as_ref().unwrap();
    let query = database
        .queries
        .iter()
        .find(|query| query.name == "Saved")
        .unwrap();
    // NO_CLONE: The dispatched native opening owns its name independently of the
    // live database catalog and later context-menu lookup.
    let target = ObjectTarget {
        document_revision: database.document_revision,
        kind: ObjectKind::SavedQuery {
            object_id: query.object_id,
            name: query.name.clone(),
        },
    };
    harness.state_mut().open_object(target);
    finish_reads(&mut harness);
    assert!(
        harness
            .state_mut()
            .state
            .set_saved_query_sql_text("SELECT 77 AS [Answer];".into())
    );
    let tab = harness.state().state.active_object().unwrap();
    let epoch = harness.state().state.saved_query_sql().unwrap().2;
    harness
        .get_by_role_and_label(Role::Button, "Saved")
        .click_secondary();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "SQL View")
        .click();
    harness.run_steps(2);
    finish_reads(&mut harness);
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&tab));
    let (original, proposed, actual_epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(original, "SELECT 42 AS [Answer];");
    assert_eq!(proposed, "SELECT 77 AS [Answer];");
    assert_eq!(actual_epoch, epoch);
    assert!(harness.state().state.has_modified_saved_query_sql());

    // Enter real Design, edit its Field cell, then use the same Navigation
    // SQL View command. It must build88 rather than inspect older stored42.
    crate::workspace::query_design::tests::design(&mut harness);
    harness
        .get_all_by_role_and_label(Role::TextInput, "Field expression")
        .next()
        .unwrap()
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste("IIf(".into()));
    harness.run_steps(2);
    assert!(!harness.state().state.can_open_saved_query_sql(&tab.target));
    harness
        .get_all_by_role_and_label(Role::TextInput, "Field expression")
        .next()
        .unwrap()
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste("Answer: 88".into()));
    harness.run_steps(2);
    assert!(harness.state().state.can_open_saved_query_sql(&tab.target));
    harness
        .get_by_role_and_label(Role::Button, "Saved")
        .click_secondary();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "SQL View")
        .click();
    harness.run_steps(2);
    finish_reads(&mut harness);
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&tab));
    let (original, proposed, built_epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(original, "SELECT 42 AS [Answer];");
    assert_eq!(proposed, "SELECT 88 AS [Answer];");
    assert!(built_epoch > epoch);
    assert!(harness.state().state.has_modified_saved_query_sql());
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!journal_path(&path).exists());
}
