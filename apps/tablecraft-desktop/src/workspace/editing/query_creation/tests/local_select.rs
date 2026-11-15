//! Authored SQL and real QBE selection save through the nominal native local route.
use super::{accept_name, design::design, name, opened_source, raw, scratch, sql};
use crate::workspace::{
    Desktop,
    test_support::{finish_reads, finish_schema_save},
};
use egui::{Key, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use std::path::Path;
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::journal_path;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::local_select as local,
    support::expressions::clock::CountingClock,
};
use tablecraft_ui::{ObjectKind, ObjectTab};

pub(super) struct Expected<'a> {
    pub(super) columns: &'a [&'a str],
    pub(super) rows: &'a [&'a [Option<&'a str>]],
}

fn source(
    case: local::Case,
    alias: Option<&str>,
    projections: &[local::Projection<'_>],
) -> raw::Source {
    let source = local::source(
        case,
        local::Request {
            destination: "Created",
            table: "Items",
            source_alias: alias,
            projections,
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    // The real Open helper needs only the independent immutable image pair and
    // destination identity; the local oracle's extra facts grant no authority.
    raw::Source {
        before: source.before,
        expected: source.expected,
        native_query_id: source.native_query_id,
    }
}

pub(super) fn assert_result(harness: &mut Harness<'_, Desktop>, expected: &Expected<'_>) {
    let headers = harness
        .get_all_by_role(Role::ColumnHeader)
        .filter_map(|node| node.accesskit_node().data().column_index())
        .filter(|index| *index > 0)
        .collect::<Vec<_>>();
    assert_eq!(headers, (1..=expected.columns.len()).collect::<Vec<_>>());
    for (index, name) in expected.columns.iter().enumerate() {
        let header = harness
            .get_all_by_role(Role::ColumnHeader)
            .find(|node| node.accesskit_node().data().column_index() == Some(index + 1))
            .unwrap();
        assert!(header.query_by_role_and_label(Role::Label, name).is_some());
    }
    assert_eq!(
        harness.get_all_by_role(Role::GridCell).count(),
        expected.rows.len() * expected.columns.len()
    );
    // The real saved-result owner stays private. Read every displayed row-major
    // cell through actual grid selection and its existing public text observer.
    for (row, values) in expected.rows.iter().enumerate() {
        assert_eq!(values.len(), expected.columns.len());
        for (column, text) in values.iter().enumerate() {
            harness
                .get_all_by_role(Role::GridCell)
                .nth(row * expected.columns.len() + column)
                .unwrap()
                .click();
            harness.run_steps(2);
            assert_eq!(
                harness.state().state.selected_cell_text(),
                Some(text.unwrap_or("NULL"))
            );
        }
    }
}

pub(super) fn saved_run(harness: &mut Harness<'_, Desktop>, expected: &Expected<'_>) {
    harness
        .get_by_role_and_label(Role::Button, "Run saved query")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(harness);
    assert_result(harness, expected);
}

pub(super) fn complete(
    harness: &mut Harness<'_, Desktop>,
    path: &Path,
    source: &raw::Source,
    clock: &CountingClock,
    old: &ObjectTab,
) {
    accept_name(harness);
    finish_schema_save(harness);
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, old.id);
    assert!(matches!(&fresh.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Created"));
    assert!(fresh.target.document_revision > old.target.document_revision);
    assert!(!harness.state().state.can_activate_object(old));
    assert!(!harness.state_mut().state.activate_object(old));
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&fresh));
    assert!(harness.state().state.query_creation_save_status().is_none());
    assert!(!harness.state().editing.has_save());
    assert_eq!(clock.calls(), 1);
    assert_eq!(std::fs::read(path).unwrap(), source.expected);
    assert!(!journal_path(path).exists());
}

fn authored(
    case: local::Case,
    text: &str,
    alias: Option<&str>,
    projections: &[local::Projection<'_>],
    expected: Expected<'_>,
) {
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(case, alias, projections));
    scratch(&mut harness);
    sql(&mut harness, "SELECT 7 AS Previous;");
    harness
        .get_all_by_role_and_label(Role::Button, "Run query")
        .next()
        .unwrap()
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    let previous = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    sql(&mut harness, text);
    let old = harness.state().state.active_object().unwrap();

    name(&mut harness, false);
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().state.query_creation_name_open());
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&old));
    assert_eq!(harness.state().state.sql, text);
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        previous
    );
    assert_eq!(clock.calls(), 0);
    assert!(!harness.state().editing.has_save());
    assert_eq!(std::fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());

    name(&mut harness, false);
    complete(&mut harness, &path, &source, clock.as_ref(), &old);
    let (stored, proposed, _, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(stored, text);
    assert_eq!(proposed, text);
    saved_run(&mut harness, &expected);
    assert_eq!(clock.calls(), 1);
    assert_eq!(std::fs::read(path).unwrap(), source.expected);
}

#[test]
fn authored_ordered_fields_and_result_alias_save_and_run_actual_local_rows() {
    authored(
        local::Case::Ordinary,
        "SELECT [p].[Score] AS [Amount], [Id] FROM [Items] AS [p];",
        Some("p"),
        &[
            local::Projection {
                expression: "[p].[Score]",
                alias: Some("Amount"),
            },
            local::Projection {
                expression: "[Id]",
                alias: None,
            },
        ],
        Expected {
            columns: &["Amount", "Id"],
            rows: &[
                &[Some("10"), Some("1")],
                &[Some("20"), Some("2")],
                &[Some("30"), Some("3")],
            ],
        },
    );
}

#[test]
fn authored_unqualified_wildcard_initializes_real_storage_then_runs_saved_source() {
    authored(
        local::Case::MissingStorage,
        "SELECT * FROM [Items];",
        None,
        &[local::Projection {
            expression: "*",
            alias: None,
        }],
        Expected {
            columns: &["Id", "Score"],
            rows: &[&[Some("1"), Some("10")]],
        },
    );
}

#[test]
fn authored_qualified_wildcard_keeps_membership_nulls_and_following_projection() {
    authored(
        local::Case::Nullable,
        "SELECT [p].*, [p].[Score] AS [Amount] FROM [Items] AS [p];",
        Some("p"),
        &[
            local::Projection {
                expression: "[p].*",
                alias: None,
            },
            local::Projection {
                expression: "[p].[Score]",
                alias: Some("Amount"),
            },
        ],
        Expected {
            columns: &["Id", "Score", "Amount"],
            rows: &[
                &[Some("1"), None, None],
                &[Some("2"), Some("17"), Some("17")],
            ],
        },
    );
}

fn qbe(labels: &[&str], projections: &[local::Projection<'_>], expected: Expected<'_>) {
    let source = source(local::Case::Ordinary, None, projections);
    let (_directory, path, source, clock, mut harness) = opened_source(source);
    scratch(&mut harness);
    sql(&mut harness, "");
    design(&mut harness);
    {
        let mut choices = harness
            .get_all_by_role_and_label(Role::Button, "Items")
            .filter(|node| !node.accesskit_node().is_disabled());
        let table = choices.next().expect("enabled Add Tables item");
        assert!(choices.next().is_none(), "one enabled Add Tables item");
        table.click_accesskit();
    }
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Button, "Add")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    harness
        .get_by_role_and_label(Role::Button, "Close")
        .click_accesskit();
    harness.run_steps(2);

    for &label in labels {
        harness.get_by_label(label).click();
        harness.run_steps(1);
        harness.key_press(Key::Plus);
        harness.run_steps(2);
    }
    let request = harness.state().state.query_design_request().unwrap();
    let draft = harness.state().state.query_design_draft().unwrap();
    assert_eq!(draft.sources.len(), 1);
    assert_eq!(draft.sources[0].table, "Items");
    assert_eq!(draft.columns.len(), labels.len());
    assert!(!harness.state().state.has_unresolved_query_design_edits());
    let old = harness.state().state.active_object().unwrap();

    name(&mut harness, false);
    let named = harness.state().state.query_design_request().unwrap();
    assert_eq!(named.tab, request.tab);
    assert_eq!(named.target, request.target);
    assert!(named.draft_revision > request.draft_revision);
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(harness.state().state.query_design_request().unwrap(), named);
    assert_eq!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .columns
            .len(),
        labels.len()
    );
    assert_eq!(clock.calls(), 0);
    assert_eq!(std::fs::read(&path).unwrap(), source.before);
    name(&mut harness, false);
    complete(&mut harness, &path, &source, clock.as_ref(), &old);
    assert_eq!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .columns
            .len(),
        labels.len()
    );
    assert_eq!(
        harness.state().state.query_design_request().unwrap().tab.id,
        old.id
    );

    harness
        .get_by_role_and_label(Role::Button, "View")
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "SQL View")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    saved_run(&mut harness, &expected);
    assert_eq!(clock.calls(), 1);
    assert_eq!(std::fs::read(path).unwrap(), source.expected);
}

#[test]
fn actual_add_table_and_source_field_selection_build_save_reopen_and_saved_run() {
    qbe(
        &["Score", "Id"],
        &[
            local::Projection {
                expression: "[Items].[Score]",
                alias: None,
            },
            local::Projection {
                expression: "[Items].[Id]",
                alias: None,
            },
        ],
        Expected {
            columns: &["Score", "Id"],
            rows: &[
                &[Some("10"), Some("1")],
                &[Some("20"), Some("2")],
                &[Some("30"), Some("3")],
            ],
        },
    );
}

#[test]
fn actual_source_card_wildcard_stays_dynamic_through_build_save_and_saved_run() {
    qbe(
        &["*"],
        &[local::Projection {
            expression: "[Items].*",
            alias: None,
        }],
        Expected {
            columns: &["Id", "Score"],
            rows: &[
                &[Some("1"), Some("10")],
                &[Some("2"), Some("20")],
                &[Some("3"), Some("30")],
            ],
        },
    );
}
