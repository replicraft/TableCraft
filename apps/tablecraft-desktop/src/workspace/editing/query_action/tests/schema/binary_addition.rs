//! SQL-only Binary declarations retain their actual byte width through native save.
use super::{assert_image, finish_reads, finish_save, opened, reviewed, run};
use crate::workspace::editing::query_action::{ReviewedAction, schema::ReviewedSchema};
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use std::fs;
use tablecraft_builders::table::SqlFieldAdditionDeclaration;
use tablecraft_runtime::{SaveKnownOutcome, SaveOutcome, SaveSchemaChange, journal_path};
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::{
    declared_fields, unadorned_fields,
};
use tablecraft_ui::{CellKind, ObjectKind};

const SQL: &str = "ALTER TABLE Items ADD COLUMN Payload BINARY(16)";

#[test]
fn binary_sql_no_then_yes_retains_byte_width_and_reopens_the_exact_native_image() {
    let source = declared_fields::source();
    let expected = unadorned_fields::binary_after(&source.bytes, source.definition, "Payload", 16);
    let (_directory, path, before, mut harness) = opened(source.bytes);
    let original = harness.state().state.active_object().unwrap();
    let prior_rows = harness
        .state()
        .state
        .query_data
        .as_ref()
        .unwrap()
        .rows
        .as_ptr();
    let declined = reviewed(&mut harness, SQL);
    let Some((_, ReviewedAction::Schema(ReviewedSchema::AddField { declaration, .. }))) =
        harness.state().editing.query_action_review.as_ref()
    else {
        panic!("SQL Binary must retain the real field-addition review");
    };
    assert!(matches!(declaration, SqlFieldAdditionDeclaration::Binary(bytes) if bytes.get() == 16));
    harness.get_by_role_and_label(Role::Label, "Payload");
    harness.get_by_role_and_label(Role::Label, "Binary");
    harness.get_by_role_and_label(Role::Label, "\u{2068}16\u{2069} bytes");
    assert_image(&fs::read(&path).unwrap(), &before);
    assert!(!journal_path(&path).exists());

    harness
        .get_by_role_and_label(Role::Button, "No")
        .click_accesskit();
    harness.run_steps(2);
    harness.state_mut().apply_query_action(declined);
    harness.run_steps(1);
    assert!(!harness.state().editing.has_save());
    assert!(harness.state().editing.query_action_review.is_none());
    assert_eq!(harness.state().state.active_object().unwrap(), original);
    assert_eq!(harness.state().state.sql, SQL);
    assert_eq!(
        harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr(),
        prior_rows
    );
    assert_image(&fs::read(&path).unwrap(), &before);
    assert!(!journal_path(&path).exists());

    reviewed(&mut harness, SQL);
    harness
        .get_by_role_and_label(Role::Button, "Yes")
        .click_accesskit();
    harness.run_steps(1);
    let report = finish_save(&mut harness);
    assert!(matches!(report.outcome, SaveOutcome::Saved { receipt }
        if receipt.known == SaveKnownOutcome::Committed
        && receipt.schema_change == Some(SaveSchemaChange::ColumnAdded)
        && receipt.changed_rows.is_none()
        && receipt.matched_rows.is_none()
        && receipt.query_change.is_none()));
    assert!(harness.state().editing.has_save());
    assert_image(&fs::read(&path).unwrap(), &expected);

    harness
        .get_by_role_and_label(Role::Button, "Close")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    assert!(!harness.state().editing.has_save());
    assert!(harness.state().editing.query_schema.is_none());
    assert!(!harness.state().state.native_source_stale());
    assert!(!journal_path(&path).exists());
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, original.id);
    assert_eq!(fresh.target.kind, ObjectKind::Sql);
    assert!(fresh.target.document_revision > original.target.document_revision);
    assert_eq!(harness.state().state.sql, SQL);
    assert!(
        harness.state().state.query_data.is_none(),
        "DDL does not rerun SQL"
    );
    assert_image(&fs::read(&path).unwrap(), &expected);

    run(&mut harness, "SELECT Score,Payload FROM Items");
    let data = harness.state().state.query_data.as_ref().unwrap();
    assert_eq!(
        data.columns
            .iter()
            .map(|column| column.name.as_str())
            .collect::<Vec<_>>(),
        ["Score", "Payload"]
    );
    assert_eq!(data.rows.len(), 1);
    assert_eq!(data.rows[0][0].text, "23");
    assert!(matches!(
        data.rows[0][1].kind,
        CellKind::Scalar { is_null: true, .. }
    ));
    assert_image(&fs::read(&path).unwrap(), &expected);
    assert!(!journal_path(&path).exists());
}
