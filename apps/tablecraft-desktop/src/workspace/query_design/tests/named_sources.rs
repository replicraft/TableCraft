//! Real named-source selection observes schema, then uses the existing read service.
use super::{criterion, design, run, scratch, sql};
use crate::workspace::test_support::{finish_reads, opened};
use egui::{Key, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{local_select::Case, select};

#[test]
fn queries_add_preserves_the_database_and_builds_over_actual_named_output_aliases() {
    let fixture = select::source(
        Case::Ordinary,
        select::Request {
            destination: "Named",
            table: "Items",
            source_alias: None,
            flags: 1,
            top: None,
            parameters: &[],
            projections: &[
                select::Projection {
                    expression: "[Id]",
                    alias: Some("Key"),
                },
                select::Projection {
                    expression: "([Score]+1)",
                    alias: Some("Adjusted"),
                },
            ],
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let (_directory, path, before, mut harness) = opened(fixture.expected);
    scratch(&mut harness);
    sql(&mut harness, " ");
    design(&mut harness);
    harness.get_by_role_and_label(Role::Button, "Add");
    let generation = harness.state().generation;
    harness
        .get_all_by_role_and_label(Role::Button, "Queries")
        .find(|node| node.accesskit_node().toggled().is_some())
        .unwrap()
        .click_accesskit();
    harness.run_steps(2);
    harness
        .get_all_by_role_and_label(Role::Button, "Named")
        .find(|node| node.accesskit_node().toggled().is_some())
        .unwrap()
        .click_accesskit();
    harness.run_steps(1);
    assert_eq!(harness.state().generation, generation);
    assert!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .sources
            .is_empty()
    );
    assert!(harness.state().state.query_data.is_none());
    assert!(harness.state().query_parameters.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), before);

    harness
        .get_by_role_and_label(Role::Button, "Add")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    let draft = harness.state().state.query_design_draft().unwrap();
    assert_eq!(draft.sources.len(), 1);
    assert_eq!(draft.sources[0].id, 1);
    assert_eq!(draft.sources[0].table, "Named");
    assert!(draft.columns.is_empty());
    assert!(harness.state().state.query_data.is_none());
    assert!(harness.state().query_parameters.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    harness
        .get_by_role_and_label(Role::Button, "Close")
        .click_accesskit();
    harness.run_steps(2);

    for field in ["Key", "Adjusted"] {
        harness.get_by_label(field).click();
        harness.run_steps(1);
        harness.key_press(Key::Plus);
        harness.run_steps(2);
    }
    assert_eq!(
        harness
            .state()
            .state
            .query_design_draft()
            .unwrap()
            .columns
            .len(),
        2
    );
    criterion(&mut harness, 0, ">=2");
    run(&mut harness);
    assert!(harness.state().query_parameters.is_none());
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(
        data.columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>(),
        ["Key", "Adjusted"]
    );
    assert_eq!(
        data.rows
            .iter()
            .map(|row| row
                .iter()
                .map(|cell| cell.text.as_str())
                .collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        [["2", "21"], ["3", "31"]]
    );
    assert_eq!(std::fs::read(path).unwrap(), before);
}
