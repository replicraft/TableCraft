//! Source occurrence lookup never collapses self-join field ambiguity.
use super::super::{SavedSelectQueryDeclarationError as Error, vector};
use crate::saved::{context::Context, declaration::comparison_text};
use tablecraft_ace::{NativeImage, SelectQuerySource, TableSchema, inspect_table_schema};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_schema::NameComparison;
use tablecraft_sql::{query::Parameter, select::FieldReference};

struct Schema<'a> {
    table: &'a str,
    value: TableSchema,
}

pub(super) struct ProjectionSources<'a, 'native> {
    image: &'a NativeImage,
    sources: &'a [SelectQuerySource<'a>],
    native: &'native mut ResourceBudget,
    schemas: Vec<Schema<'a>>,
}

impl<'a, 'native> ProjectionSources<'a, 'native> {
    pub(super) fn new(
        image: &'a NativeImage,
        sources: &'a [SelectQuerySource<'a>],
        native: &'native mut ResourceBudget,
        context: &mut Context<'_>,
    ) -> Result<Self, Error> {
        Ok(Self {
            image,
            sources,
            native,
            schemas: vector(sources.len(), context)?,
        })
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

        let mut matches = 0_usize;
        for source in self.sources {
            context.check()?;
            let schema = if let Some(index) = self.schema_index(source.table, context)? {
                &self.schemas[index].value
            } else {
                let value = inspect_table_schema(
                    &mut self.image.reader(),
                    self.image.catalog().catalog().scope(),
                    source.table,
                    self.native,
                    context.cancelled,
                )?;
                self.schemas.push(Schema {
                    table: source.table,
                    value,
                });
                &self.schemas.last().ok_or(Error::Roundtrip)?.value
            };
            let mut present = false;
            for column in schema.columns() {
                comparison_text(column.name(), context)?;
                comparison_text(name, context)?;
                if NameComparison::AsciiInsensitive.equals(column.name(), name) {
                    present = true;
                }
            }
            // Schemas can share one physical observation, but each occurrence
            // contributes its own match. Two aliases of one table are ambiguous.
            if present {
                matches = matches.checked_add(1).ok_or(Error::Unsupported)?;
            }
        }
        match matches {
            0 => Ok(true),
            1 => Ok(false),
            _ => Err(Error::Unsupported),
        }
    }

    fn schema_index(&self, table: &str, context: &mut Context<'_>) -> Result<Option<usize>, Error> {
        for (index, schema) in self.schemas.iter().enumerate() {
            comparison_text(schema.table, context)?;
            comparison_text(table, context)?;
            if NameComparison::AsciiInsensitive.equals(schema.table, table) {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }
}
