//! Issued SQL schema reviews retain actual capabilities, never gallery input.
use super::{Session, reviewed::Reviewed};
use serde_json::{Value, json};
use std::path::Path;
use tablecraft_runtime::{FieldAdditionOrigin, Response};

impl Session {
    fn require_schema_source(&self, revision: u64, path: &Path) -> Result<(), String> {
        if self.revision != Some(revision) || self.path.as_deref() != Some(path) {
            return Err("Schema review differs from the active document source".into());
        }
        Ok(())
    }

    pub(super) fn schema_sql_response(&mut self, response: Response) -> Result<Value, String> {
        match response {
            Response::FieldAdditionReviewed { review, capability } => {
                let witness = capability.reopen_witness();
                self.require_schema_source(witness.document_revision(), witness.source_path())?;
                if review.id != capability.id()
                    || review.origin != capability.captured_origin()
                    || review.document_revision != witness.document_revision()
                    || review.table != witness.table_name()
                    || review.column != witness.column_name()
                {
                    return Err("SQL field addition differs from its captured declaration".into());
                }
                let origin = match review.origin {
                    FieldAdditionOrigin::SqlBinary(bytes) => json!({
                        "kind": "sql_binary",
                        "max_binary_bytes": bytes.get()
                    }),
                    FieldAdditionOrigin::SqlUnadorned(declaration) => {
                        let descriptor = declaration.descriptor();
                        let decimal = descriptor.decimal_constraints();
                        json!({
                            "kind": "sql_unadorned",
                            "scalar_type": format!("{:?}", descriptor.scalar_type()),
                            "max_utf16_units": declaration.short_text_units().map(|units| units.get()),
                            "unicode_compression": declaration.unicode_compression(),
                            "precision": decimal.map(|value| value.precision()),
                            "scale": decimal.map(|value| value.scale())
                        })
                    }
                    FieldAdditionOrigin::Gallery(_) => {
                        return Err("A gallery review cannot substitute for SQL ADD".into());
                    }
                };
                self.retain_review(
                    Reviewed::FieldAddition(capability),
                    json!({
                        "operation": "add_column",
                        "native_review_id": review.id,
                        "document_revision": review.document_revision,
                        "table": review.table,
                        "column": review.column,
                        "origin": origin
                    }),
                )
            }
            Response::TableCreationReviewed { capability } => {
                let witness = capability.reopen_witness();
                self.require_schema_source(witness.document_revision(), witness.source_path())?;
                if witness.draft_revision().is_some() {
                    return Err("A design draft cannot substitute for SQL table creation".into());
                }
                let facts = json!({
                    "operation": if witness.inserted_rows().is_some() { "make_table" } else { "create_table" },
                    "native_review_id": capability.id(),
                    "document_revision": witness.document_revision(),
                    "table": witness.table_name(),
                    "columns": witness.column_count(),
                    "inserted_rows": witness.inserted_rows(),
                    "draft_revision": witness.draft_revision()
                });
                self.retain_review(Reviewed::TableCreation(capability), facts)
            }
            Response::TableDropReviewed { review, capability } => {
                let witness = capability.reopen_witness();
                self.require_schema_source(witness.document_revision(), witness.source_path())?;
                if review.document_revision != capability.captured_document_revision()
                    || review.document_revision != witness.document_revision()
                    || review.table != capability.captured_table()
                    || review.table != witness.table_name()
                    || review.native_id != capability.captured_native_id()
                    || review.native_id != witness.native_id()
                {
                    return Err("SQL DROP TABLE differs from its captured target".into());
                }
                self.retain_review(
                    Reviewed::TableDrop(capability),
                    json!({
                        "operation": "drop_table",
                        "native_review_id": review.id,
                        "document_revision": review.document_revision,
                        "table": review.table,
                        "native_id": review.native_id,
                        "declared_rows": review.declared_rows
                    }),
                )
            }
            Response::FieldDropReviewed { review, capability } => {
                let witness = capability.reopen_witness();
                self.require_schema_source(witness.document_revision(), witness.source_path())?;
                if review.document_revision != witness.document_revision()
                    || review.table != capability.captured_table()
                    || review.table != witness.table_name()
                    || review.column != capability.captured_column()
                    || review.column != witness.original_column_name()
                    || review.native_number != capability.captured_native_number()
                    || review.native_number != witness.native_number()
                {
                    return Err("SQL DROP COLUMN differs from its captured target".into());
                }
                self.retain_review(
                    Reviewed::FieldDrop(capability),
                    json!({
                        "operation": "drop_column",
                        "native_review_id": review.id,
                        "document_revision": review.document_revision,
                        "table": review.table,
                        "column": review.column,
                        "native_number": review.native_number
                    }),
                )
            }
            Response::IndexCreationReviewed { capability } => {
                let witness = capability.reopen_witness();
                self.require_schema_source(witness.document_revision(), witness.source_path())?;
                let facts = json!({
                    "operation": "create_index",
                    "native_review_id": capability.id(),
                    "document_revision": witness.document_revision(),
                    "table": witness.table_name(),
                    "index": witness.index_name(),
                    "column": witness.column_name(),
                    "native_table_id": witness.native_table_id(),
                    "definition_page": witness.definition_page(),
                    "native_number": witness.native_number(),
                    "column_id": witness.column_id(),
                    "descending": witness.descending(),
                    "unique": witness.unique(),
                    "indexed_rows": witness.indexed_rows()
                });
                self.retain_review(Reviewed::IndexCreation(capability), facts)
            }
            Response::IndexDropReviewed { capability } => {
                let witness = capability.reopen_witness();
                self.require_schema_source(witness.document_revision(), witness.source_path())?;
                let facts = json!({
                    "operation": "drop_index",
                    "native_review_id": capability.id(),
                    "document_revision": witness.document_revision(),
                    "table": witness.table_name(),
                    "index": witness.index_name(),
                    "native_table_id": witness.native_table_id(),
                    "definition_page": witness.definition_page(),
                    "logical_index_number": witness.logical_index_number(),
                    "physical_index_number": witness.physical_index_number()
                });
                self.retain_review(Reviewed::IndexDrop(capability), facts)
            }
            _ => Err("The issued schema statement returned a different review kind".into()),
        }
    }
}
