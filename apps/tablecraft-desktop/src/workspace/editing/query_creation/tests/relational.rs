//! Real joined Design Save and dirty Save As retain native and authored owners.
use super::{design::design, failures, name, opened_source, saved, scratch, sql};
use crate::workspace::{
    Desktop,
    query_design::tests::run,
    test_support::{finish_reads, finish_schema_save},
};
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use std::fs;
use tablecraft_builders::query::{DesignExpression, DesignSort};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_runtime::{QueryCreationOrigin, SavedQueryBodyKind, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    self as creation, relational_select as raw, select,
};
use tablecraft_ui::{ObjectKind, ObjectTab};

const PARKED: &str = " SELECT [Id] FROM [Items] WHERE [Score] > 0; -- parked editor\n";

fn fixture(case: raw::Case) -> (creation::Source, String) {
    let source = raw::source(case);
    let tables = [
        raw::Table {
            name: source.tables[0],
            alias: Some("l"),
        },
        raw::Table {
            name: source.tables[1],
            alias: Some("r"),
        },
    ];
    let joins = [raw::Join {
        left: "l",
        right: "r",
        kind: 1,
        condition: "([l].[Id] = [r].[Id])",
    }];
    let projections = [
        select::Projection {
            expression: "[l].[Id]",
            alias: Some("LeftId"),
        },
        select::Projection {
            expression: "[r].[Score]",
            alias: Some("RightScore"),
        },
    ];
    let sorts = [select::Sort {
        expression: "[LeftId]",
        direction: Some("D"),
    }];
    let expected = raw::after(
        &source.before,
        source.native_query_id,
        raw::Request {
            destination: "Created",
            tables: &tables,
            joins: &joins,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &projections,
            selection: Some("([l].[Id] >= 2)"),
            group_by: &[],
            having: None,
            order_by: &sorts,
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let text = format!(
        "SELECT [l].[Id] AS [LeftId], [r].[Score] AS [RightScore] \
         FROM [{}] AS [l] INNER JOIN [{}] AS [r] ON [l].[Id] = [r].[Id] \
         WHERE [l].[Id] >= 2 ORDER BY [LeftId] DESC;",
        source.tables[0], source.tables[1]
    );
    (
        creation::Source {
            before: source.before,
            expected,
            native_query_id: source.native_query_id,
        },
        text,
    )
}

fn fresh_tab(harness: &Harness<'_, Desktop>, original: &ObjectTab) -> ObjectTab {
    harness
        .state()
        .state
        .object_tabs()
        .into_iter()
        .find(|tab| tab.id == original.id)
        .unwrap()
}

fn assert_result(harness: &Harness<'_, Desktop>, expected: &[&[&str]]) {
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(
        data.columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>(),
        ["LeftId", "RightScore"]
    );
    assert_eq!(data.rows.len(), expected.len());
    for (actual, expected) in data.rows.iter().zip(expected) {
        assert_eq!(
            actual
                .iter()
                .map(|cell| cell.text.as_str())
                .collect::<Vec<_>>(),
            *expected
        );
    }
}

fn assert_imported_alias_sort(harness: &Harness<'_, Desktop>) {
    let draft = harness.state().state.query_design_draft().unwrap();
    assert_eq!(
        draft.sources.len(),
        2,
        "the authored join must import before Save"
    );
    assert_eq!(draft.joins.len(), 1);
    assert_eq!(draft.columns.len(), 3);
    assert!(draft.columns[..2].iter().all(|column| column.show));
    let key = &draft.columns[2];
    assert!(
        !key.show,
        "the conservative grid retains the written output alias as a hidden sort-only row"
    );
    assert_eq!(key.sort, Some(DesignSort::Descending));
    assert!(key.criteria.is_empty());
    assert!(matches!(&key.expression, DesignExpression::Expression(value) if value == "[LeftId]"));
}

#[test]
fn distinct_table_design_name_cancel_ok_reopens_and_runs_without_losing_parked_sql() {
    let (source, text) = fixture(raw::Case::DistinctTables);
    let (_directory, path, source, clock, mut harness) = opened_source(source);
    saved(&mut harness, "Saved");
    sql(&mut harness, PARKED);
    let parked = harness.state().state.active_object().unwrap();
    let parked_epoch = harness.state().state.saved_query_sql().unwrap().2;
    assert!(harness.state().state.saved_query_sql_dirty());

    scratch(&mut harness);
    sql(&mut harness, &text);
    design(&mut harness);
    assert_imported_alias_sort(&harness);
    let original = harness.state().state.active_object().unwrap();
    // NO_CLONE: This independent expected authoring snapshot must detect model
    // loss across naming cancellation and the real save/reopen lifecycle.
    let draft = harness.state().state.query_design_draft().unwrap().clone();
    assert_eq!(draft.sources.len(), 2);
    assert_eq!(draft.joins.len(), 1);
    name(&mut harness, false);
    let built_sql = harness.state().state.sql.clone();
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(2);
    assert_eq!(
        harness.state().state.active_object().as_ref(),
        Some(&original)
    );
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    assert_eq!(harness.state().state.sql, built_sql);
    assert_eq!(clock.calls(), 0);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!journal_path(&path).exists());

    name(&mut harness, false);
    failures::begin_review(&mut harness);
    let (generation, review, capability) = failures::review(&harness);
    assert_eq!(review.native_id, source.native_query_id);
    assert_eq!(review.body_kind, SavedQueryBodyKind::Read);
    assert_eq!(
        capability.reopen_witness().native_query_id(),
        source.native_query_id
    );
    assert_eq!(
        capability.reopen_witness().body_kind(),
        SavedQueryBodyKind::Read
    );
    assert!(matches!(
        &review.origin,
        QueryCreationOrigin::Draft { source: None, .. }
    ));
    assert_eq!(clock.calls(), 1);
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().state.parameter_prompt_open());
    assert_eq!(fs::read(&path).unwrap(), source.before);
    harness
        .state_mut()
        .start_reviewed_query_creation(generation, review, capability);
    finish_schema_save(&mut harness);
    let created = harness.state().state.active_object().unwrap();
    assert_eq!(created.id, original.id);
    assert!(created.target.document_revision > original.target.document_revision);
    assert!(
        matches!(&created.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Created")
    );
    assert_eq!(
        harness.state().state.query_design_request().unwrap().tab,
        created
    );
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
    assert_eq!(clock.calls(), 1);

    run(&mut harness);
    assert_result(&harness, &[&["3", "300"]]);
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert_eq!(clock.calls(), 1);
    let parked = fresh_tab(&harness, &parked);
    harness.state_mut().activate_object(parked);
    finish_reads(&mut harness);
    let (_, proposed, epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!((proposed, epoch), (PARKED, parked_epoch));
    assert!(harness.state().state.saved_query_sql_dirty());
    assert_eq!(fs::read(path).unwrap(), source.expected);
}

#[test]
fn dirty_self_join_design_save_as_keeps_original_epoch_and_opens_a_distinct_created_owner() {
    let (source, text) = fixture(raw::Case::SelfJoin);
    let (_directory, path, source, clock, mut harness) = opened_source(source);
    saved(&mut harness, "Saved");
    sql(&mut harness, &text);
    design(&mut harness);
    assert_imported_alias_sort(&harness);
    let original = harness.state().state.active_object().unwrap();
    name(&mut harness, true);
    let (_, authored, epoch, _) = harness.state().state.saved_query_sql().unwrap();
    let authored = authored.to_owned();
    // NO_CLONE: The original dirty model is an independent oracle for both the
    // created tab and the parked source restored after guarded reopen.
    let draft = harness.state().state.query_design_draft().unwrap().clone();
    failures::begin_review(&mut harness);
    let (generation, review, capability) = failures::review(&harness);
    assert_eq!(review.native_id, source.native_query_id);
    assert_eq!(review.body_kind, SavedQueryBodyKind::Read);
    let QueryCreationOrigin::Draft {
        source: Some(owner),
        sql,
        ..
    } = &review.origin
    else {
        panic!("dirty Save As must use the authored source, not the stored QueryDef");
    };
    assert_eq!(owner.name, "Saved");
    assert_eq!(sql.as_str(), authored);
    assert_eq!(
        capability.reopen_witness().native_query_id(),
        source.native_query_id
    );
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().state.parameter_prompt_open());
    harness
        .state_mut()
        .start_reviewed_query_creation(generation, review, capability);
    finish_schema_save(&mut harness);
    let created = harness.state().state.active_object().unwrap();
    assert_ne!(created.id, original.id);
    assert!(created.target.document_revision > original.target.document_revision);
    assert!(
        matches!(&created.target.kind, ObjectKind::SavedQuery { name, .. } if name == "Created")
    );
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    assert!(!harness.state().state.saved_query_sql_dirty());
    assert_eq!(fs::read(&path).unwrap(), source.expected);
    assert!(!journal_path(&path).exists());
    run(&mut harness);
    assert_result(&harness, &[&["3", "30"], &["2", "20"]]);
    let original = fresh_tab(&harness, &original);
    harness.state_mut().activate_object(original);
    finish_reads(&mut harness);
    let (_, proposed, actual_epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!((proposed, actual_epoch), (authored.as_str(), epoch));
    assert!(harness.state().state.saved_query_sql_dirty());
    assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
    assert_eq!(clock.calls(), 1);
    assert_eq!(fs::read(path).unwrap(), source.expected);
}
