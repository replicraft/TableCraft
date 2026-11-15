//! Metadata-only source-first classification for declared parameter projections.
use super::SavedSelectQueryDeclarationError as Error;
use crate::saved::{context::Context, declaration::comparison_text};
use tablecraft_ace::{NativeImage, TableSchema, inspect_table_schema};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_schema::NameComparison;
use tablecraft_sql::{query::Parameter, select::FieldReference};

pub(super) struct ProjectionSource<'a> {
    image: &'a NativeImage,
    table: &'a str,
    native: &'a mut ResourceBudget,
    schema: Option<TableSchema>,
}

impl<'a> ProjectionSource<'a> {
    pub(super) fn new(
        image: &'a NativeImage,
        table: &'a str,
        native: &'a mut ResourceBudget,
    ) -> Self {
        Self {
            image,
            table,
            native,
            schema: None,
        }
    }

    pub(super) fn parameter(
        &mut self,
        field: &FieldReference,
        parameters: &[Parameter],
        context: &mut Context<'_>,
    ) -> Result<bool, Error> {
        context.check()?;
        if field.qualifier.is_some() {
            return Ok(false);
        }
        // The actual query binder selects visible source fields before an
        // unqualified explicit parameter. Matching names use its existing
        // ASCII-insensitive/otherwise-exact policy, without a new name grammar.
        let name = field.name.as_str();
        let mut declared = false;
        for parameter in parameters {
            comparison_text(parameter.name.as_str(), context)?;
            comparison_text(name, context)?;
            if NameComparison::AsciiInsensitive.equals(parameter.name.as_str(), name) {
                declared = true;
                break;
            }
        }
        if !declared {
            return Ok(false);
        }
        if self.schema.is_none() {
            self.schema = Some(inspect_table_schema(
                &mut self.image.reader(),
                self.image.catalog().catalog().scope(),
                self.table,
                self.native,
                context.cancelled,
            )?);
        }
        let Some(schema) = &self.schema else {
            return Err(Error::Unsupported);
        };
        for column in schema.columns() {
            comparison_text(column.name(), context)?;
            comparison_text(name, context)?;
            if NameComparison::AsciiInsensitive.equals(column.name(), name) {
                // Native direct-field qualification independently detects any
                // conflicting source declarations and retains the actual number.
                return Ok(false);
            }
        }
        Ok(true)
    }
}
