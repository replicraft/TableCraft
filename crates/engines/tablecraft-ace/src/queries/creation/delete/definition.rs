//! Paid capture of DELETE roles without field binding, execution or clock access.
use crate::{
    DeleteQuerySpec, DeleteQueryTargets, NativeDeleteQueryDeclaration, NativeSelectQueryParameter,
    QueryCreationError,
    queries::{
        creation::{
            declaration::{copy_optional, expression_leaf, name, optional_name, vector},
            parameters,
            text::copy_text,
        },
        delete::BASE_DELETE_FRAGMENT_COUNT,
    },
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

/// Complete proposed DELETE definition with an explicit catalog DATE.
pub struct DeleteQueryCreationDefinition {
    declaration: NativeDeleteQueryDeclaration,
}

impl DeleteQueryCreationDefinition {
    /// Capture exact inert role data; target expressions need not resolve to fields.
    /// # Errors
    /// Refuses invalid names, empty expression targets, overflow, allocation,
    /// cancellation and cumulative caller resources. Physical admission is separate.
    pub fn capture(
        destination: &str,
        spec: DeleteQuerySpec<'_>,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        name(destination, budget, cancelled)?;
        name(spec.table, budget, cancelled)?;
        optional_name(spec.source_alias, budget, cancelled)?;
        let count = match spec.targets {
            DeleteQueryTargets::All => 0,
            DeleteQueryTargets::Expressions(targets) if !targets.is_empty() => targets.len(),
            DeleteQueryTargets::Expressions(_) => return Err(QueryCreationError::Definition),
        };
        let total = BASE_DELETE_FRAGMENT_COUNT
            .checked_add(spec.parameters.len())
            .and_then(|total| total.checked_add(count))
            .and_then(|total| total.checked_add(usize::from(spec.selection.is_some())))
            .ok_or(QueryCreationError::Definition)?;
        u32::try_from(total).map_err(|_| QueryCreationError::Definition)?;
        let parameters = parameters::capture(spec.parameters, budget, cancelled)?;
        let targets = match spec.targets {
            DeleteQueryTargets::All => None,
            DeleteQueryTargets::Expressions(values) => {
                let mut targets = vector(values.len(), budget, cancelled)?;
                for value in values {
                    expression_leaf(value, budget, cancelled)?;
                    targets.push(copy_text(value, budget, cancelled)?);
                }
                Some(targets)
            }
        };
        if let Some(selection) = spec.selection {
            expression_leaf(selection, budget, cancelled)?;
        }
        Ok(Self {
            declaration: NativeDeleteQueryDeclaration {
                name: copy_text(destination, budget, cancelled)?,
                table: copy_text(spec.table, budget, cancelled)?,
                source_alias: copy_optional(spec.source_alias, budget, cancelled)?,
                parameters,
                targets,
                distinct_row: spec.distinct_row,
                selection: copy_optional(spec.selection, budget, cancelled)?,
                captured_at,
            },
        })
    }

    pub(crate) fn into_declaration(self) -> NativeDeleteQueryDeclaration {
        self.declaration
    }

    pub(crate) fn from_declaration(
        declaration: NativeDeleteQueryDeclaration,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        crate::queries::delete::validation::validate(&declaration, budget, cancelled).map_err(
            |error| match error {
                crate::queries::select::validation::Error::Inspect(error) => {
                    QueryCreationError::Inspect(error)
                }
                crate::queries::select::validation::Error::Invalid => {
                    QueryCreationError::Definition
                }
            },
        )?;
        Ok(Self { declaration })
    }

    pub(crate) fn declaration(&self) -> &NativeDeleteQueryDeclaration {
        &self.declaration
    }

    /// Exact captured catalog name, independent of target-expression spelling.
    pub fn name(&self) -> &str {
        self.declaration.name()
    }

    /// Declared local source name, without resolving inert target expressions.
    pub fn table(&self) -> &str {
        self.declaration.table()
    }

    /// Exact optional source occurrence alias.
    pub fn source_alias(&self) -> Option<&str> {
        self.declaration.source_alias()
    }

    /// Ordered native parameter declarations, without execution values.
    pub fn parameters(&self) -> &[NativeSelectQueryParameter] {
        self.declaration.parameters()
    }

    /// None is global star; Some preserves each ordered native target expression.
    pub fn targets(&self) -> Option<&[String]> {
        self.declaration.targets()
    }

    /// Whether the stored selection declares DISTINCTROW.
    pub const fn distinct_row(&self) -> bool {
        self.declaration.distinct_row()
    }

    /// Complete stored WHERE text, without expression evaluation.
    pub fn selection(&self) -> Option<&str> {
        self.declaration.selection()
    }

    /// Captured catalog DATE reused by construction and recovery.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.declaration.captured_at()
    }
}
