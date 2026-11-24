//! Normal SQL Run reviews joined values before one existing native save actor.
use super::{Desktop, assert_image, finish_reads, finish_save, journal_path, opened, reviewed};
use crate::workspace::test_support::app_harness;
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use tablecraft_runtime::SaveOutcome;
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::{
    field_changes, joined_update,
};
use tablecraft_ui::{ObjectKind, ObjectTarget};

const UPDATE: &str =
    "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET t.Score=c.Score+20 WHERE t.ID=1";

#[test]
fn normal_run_joined_review_no_then_yes_saves_exact_image_and_restores_sql_draft() {
    review_no_yes_reopen(UPDATE);
}

#[test]
fn normal_run_correlated_joined_predicates_review_no_then_yes_preserve_original_rows() {
    review_no_yes_reopen(
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET t.Score=c.Score+20 WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.ID AND x.Score=c.Score) AND t.ID IN (SELECT x.Id FROM Changes AS x WHERE x.Score=5)",
    );
}

fn review_no_yes_reopen(sql: &str) {
    review_source_no_yes_reopen(
        joined_update::source(),
        sql,
        "SELECT Score FROM Changes ORDER BY Id",
        ["5", "7"],
    );
}

#[test]
fn normal_run_unqualified_set_resolves_one_occurrence_and_saves_exact_native_rows() {
    review_source_no_yes_reopen(
        joined_update::distinct_source(),
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=c.CopiedScore+24 WHERE t.ID=1",
        "SELECT CopiedScore FROM Changes ORDER BY CopiedScore",
        ["1", "2"],
    );
}

fn review_source_no_yes_reopen(
    source: joined_update::Source,
    sql: &str,
    changes_sql: &str,
    changes: [&str; 2],
) {
    let expected =
        field_changes::update_score(&source.bytes, source.target_definition, 0, Some(25));
    let (_directory, path, before, mut harness) = opened(source.bytes);
    let original = harness.state().state.active_object().unwrap();
    let prior = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    reviewed(&mut harness, sql);
    assert_image(&std::fs::read(&path).unwrap(), &before);
    assert!(!journal_path(&path).exists());
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        prior
    );
    harness
        .get_by_role_and_label(Role::Button, "No")
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().editing.has_save());
    assert!(harness.state().editing.query_action_review.is_none());
    assert_eq!(harness.state().state.active_object().unwrap(), original);
    assert_eq!(harness.state().state.sql, sql);
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        prior
    );
    assert_image(&std::fs::read(&path).unwrap(), &before);
    assert!(!journal_path(&path).exists());
    reviewed(&mut harness, sql);
    assert!(
        !journal_path(&path).exists(),
        "review holds no save journal"
    );
    harness
        .get_by_role_and_label(Role::Button, "Yes")
        .click_accesskit();
    harness.run_steps(1);
    let report = finish_save(&mut harness);
    assert!(
        matches!(report.outcome, SaveOutcome::Saved { receipt } if receipt.matched_rows == Some(1) && receipt.changed_rows == Some(1) && receipt.schema_change.is_none()),
        "{report:?}"
    );
    assert!(harness.state().editing.has_save());
    assert_image(&std::fs::read(&path).unwrap(), &expected);
    harness
        .get_by_role_and_label(Role::Button, "Close")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    assert!(!harness.state().editing.has_save());
    assert!(!journal_path(&path).exists());
    assert_eq!(harness.state().state.sql, sql);
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.target.kind, ObjectKind::Sql);
    assert!(fresh.target.document_revision > original.target.document_revision);
    assert!(!harness.state_mut().state.activate_object(&original));
    assert!(
        harness.state().state.query_data.is_none(),
        "reopen does not reexecute the action or fabricate query rows"
    );
    drop(harness);
    let mut fresh = app_harness(Desktop::new(egui::Context::default(), Some(path.clone())));
    finish_reads(&mut fresh);
    let revision = fresh
        .state()
        .state
        .database
        .as_ref()
        .unwrap()
        .document_revision;
    fresh.state_mut().open_object(ObjectTarget {
        document_revision: revision,
        kind: ObjectKind::Sql,
    });
    fresh.run_steps(2);
    super::run(&mut fresh, "SELECT ID,Score FROM Table1 ORDER BY ID");
    let data = fresh.state().state.query_data.as_ref().unwrap();
    assert_eq!(data.rows.len(), 2);
    assert_eq!(data.rows[0][0].text, "1");
    assert_eq!(data.rows[0][1].text, "25");
    assert_eq!(data.rows[1][1].text, "NULL");
    super::run(&mut fresh, changes_sql);
    assert_eq!(
        fresh
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .iter()
            .map(|row| row[0].text.as_str())
            .collect::<Vec<_>>(),
        changes
    );
    assert_image(&std::fs::read(&path).unwrap(), &expected);
    assert!(!journal_path(&path).exists());
}

#[test]
fn normal_run_joined_late_error_and_repeated_targets_keep_prior_results_without_writes() {
    for sql in [
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET t.Score=88 WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.ID) AND 1/(t.ID-2) <> 0",
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET t.Score=10 \\ (c.Score-7)",
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=1 SET t.Score=c.Score",
    ] {
        refused_without_save(sql, joined_update::source().bytes);
    }
}

#[test]
fn normal_run_unqualified_ambiguous_multiple_and_late_targets_preserve_prior_owners() {
    for (distinct, sql) in [
        (
            false,
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.Id SET Score=88",
        ),
        (
            true,
            "UPDATE Table1 AS t INNER JOIN Table1 AS c ON t.ID=c.ID SET Score=88",
        ),
        (
            true,
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=88,CopiedScore=99",
        ),
        (
            true,
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=10 \\ (c.CopiedScore-2)",
        ),
    ] {
        let source = if distinct {
            joined_update::distinct_source()
        } else {
            joined_update::source()
        };
        refused_without_save(sql, source.bytes);
    }
}

fn refused_without_save(sql: &str, bytes: Vec<u8>) {
    let (_directory, path, before, mut harness) = opened(bytes);
    let original = harness.state().state.active_object().unwrap();
    let prior = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    assert!(harness.state_mut().state.replace_query_sql(sql.into()));
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::Button, "Run query")
        .click_accesskit();
    harness.run_steps(1);
    super::finish_refused_action(&mut harness);
    assert!(harness.state().editing.query_action_review.is_none());
    assert!(!harness.state().editing.has_save());
    assert_eq!(harness.state().state.active_object().unwrap(), original);
    assert_eq!(harness.state().state.sql, sql);
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        prior
    );
    assert_image(&std::fs::read(&path).unwrap(), &before);
    assert!(!journal_path(&path).exists());
    super::cancel_refused_action(&mut harness);
    assert_image(&std::fs::read(&path).unwrap(), &before);
    assert!(!journal_path(&path).exists());
}
