//! Same saved Design identity moves into and out of real joined native metadata.
use super::{Desktop, edit, image, query_clock};
use crate::workspace::{
    query_design::tests::{design, run},
    test_support::{finish_reads, finish_schema_save},
};
use egui::{Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use std::time::{Duration, Instant};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    relational_select as relations, replacement::definition as raw, select,
};
use tablecraft_ui::{ObjectKind, ObjectTarget};

const JOINED: &str = "SELECT [l].[Id] AS [Key], [r].[Score] AS [Amount] FROM [Items] AS [l] INNER JOIN [Changes] AS [r] ON [l].[Id] = [r].[Id];";
const CONSTANT: &str = "SELECT -17 AS [Answer];";
const PARKED: &str = "SELECT 99 AS [Parked]; -- preserve this editor\n";

fn sql_view(harness: &mut Harness<'_, Desktop>) {
    harness
        .get_by_role_and_label(Role::Button, "View")
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "SQL View")
        .click_accesskit();
    harness.run_steps(2);
    finish_reads(harness);
}

#[test]
fn saved_design_single_to_joined_to_constant_preserves_identity_and_explicit_run() {
    let source = relations::source(relations::Case::DistinctTables);
    let date = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let previous = [select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let before = select::after(
        &source.before,
        source.native_query_id,
        select::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &previous,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
        },
    );
    let tables = [
        relations::Table {
            name: "Items",
            alias: Some("l"),
        },
        relations::Table {
            name: "Changes",
            alias: Some("r"),
        },
    ];
    let joins = [relations::Join {
        left: "l",
        right: "r",
        kind: 1,
        condition: "([l].[Id] = [r].[Id])",
    }];
    let columns = [
        select::Projection {
            expression: "[l].[Id]",
            alias: Some("Key"),
        },
        select::Projection {
            expression: "[r].[Score]",
            alias: Some("Amount"),
        },
    ];
    let joined = raw::after(
        &before,
        source.native_query_id,
        raw::Body::RelationalSelect(relations::Request {
            destination: "Target",
            tables: &tables,
            joins: &joins,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &columns,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: date,
        }),
        date,
    );
    let constant = raw::after(
        &joined,
        source.native_query_id,
        raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: date,
        },
        date,
    );
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let (_directory, path, clock, mut harness) = query_clock::opened(&before, reading);
    let revision = harness
        .state()
        .state
        .database
        .as_ref()
        .unwrap()
        .document_revision;
    harness.state_mut().open_object(ObjectTarget {
        document_revision: revision,
        kind: ObjectKind::Sql,
    });
    harness.run_steps(2);
    harness.state_mut().state.sql = PARKED.into();
    let parked = harness.state().state.active_object().unwrap();
    let query_id = harness
        .state()
        .state
        .database
        .as_ref()
        .unwrap()
        .queries
        .iter()
        .find(|query| query.name == "Target")
        .unwrap()
        .object_id;
    harness.state_mut().open_saved_query_sql(ObjectTarget {
        document_revision: revision,
        kind: ObjectKind::SavedQuery {
            object_id: query_id,
            name: "Target".into(),
        },
    });
    finish_reads(&mut harness);
    let original = harness.state().state.active_object().unwrap();
    edit(&mut harness, JOINED);
    let stale = harness
        .state()
        .state
        .saved_query_sql_review_request()
        .unwrap();
    design(&mut harness);
    let draft = harness.state().state.query_design_draft().unwrap().clone();
    assert_eq!(draft.sources.len(), 2);
    assert_eq!(draft.joins.len(), 1);

    // Cancel actual Save As naming before either native review or a clock call.
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
    harness.run_steps(2);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !harness.state().state.query_creation_name_open() {
        assert!(Instant::now() < deadline, "Save As naming did not open");
        harness.run_steps(1);
        std::thread::yield_now();
    }
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    assert_eq!(clock.calls(), 0);
    image(&path, &before);

    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(1);
    finish_schema_save(&mut harness);
    image(&path, &joined);
    assert_eq!(clock.calls(), 1);
    assert!(!journal_path(&path).exists());
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, original.id);
    assert_eq!(fresh.target.kind, original.target.kind);
    assert!(fresh.target.document_revision > revision);
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    assert!(harness.state().state.query_data.is_none());
    assert!(!harness.state().state.query_action_dialog_open());

    // The obsolete pre-Save owner cannot initiate another review or overwrite.
    harness.state_mut().save_query_definition(stale);
    harness.run_steps(2);
    assert!(!harness.state().editing.has_save());
    assert_eq!(clock.calls(), 1);
    image(&path, &joined);
    run(&mut harness);
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(
        data.columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>(),
        ["Key", "Amount"]
    );
    assert_eq!(
        data.rows
            .iter()
            .map(|row| row
                .iter()
                .map(|cell| cell.text.as_str())
                .collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [vec!["1", "100"], vec!["3", "300"]]
    );
    image(&path, &joined);
    assert_eq!(clock.calls(), 1);

    sql_view(&mut harness);
    edit(&mut harness, CONSTANT);
    design(&mut harness);
    assert!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .sources
            .is_empty()
    );
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(1);
    finish_schema_save(&mut harness);
    image(&path, &constant);
    assert_eq!(clock.calls(), 2);
    let final_tab = harness.state().state.active_object().unwrap();
    assert_eq!(final_tab.id, original.id);
    assert_eq!(final_tab.target.kind, original.target.kind);
    assert!(final_tab.target.document_revision > fresh.target.document_revision);
    assert!(harness.state().state.query_data.is_none());
    run(&mut harness);
    assert_eq!(harness.state().state.selected_cell_text(), Some("-17"));
    image(&path, &constant);
    assert_eq!(clock.calls(), 2);
    let parked = harness
        .state()
        .state
        .object_tabs()
        .into_iter()
        .find(|tab| tab.id == parked.id)
        .unwrap();
    harness.state_mut().activate_object(parked);
    finish_reads(&mut harness);
    assert_eq!(harness.state().state.sql, PARKED);
    image(&path, &constant);
    assert!(!journal_path(&path).exists());
}
