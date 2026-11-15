//! Paid capture of the actual UPDATE body; no SQL parser or binding in ACE.
use crate::queries::{
    select::validation::Error as ValidationError, update::validation as update_validation,
};
use crate::{
    NativeUpdateQueryAssignment, NativeUpdateQueryDeclaration, QueryAttribute, QueryCreationError,
    UpdateQuerySpec,
    format::data_type::MAX_SHORT_TEXT_UNITS,
    header::check,
    queries::creation::{
        declaration::{copy_optional, expression_leaf, name, optional_name, vector},
        parameters,
        text::copy_text,
    },
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};

const BASE_UPDATE_FRAGMENT_COUNT: usize = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Table,
    QueryAttribute::End,
]
.len();

/// Owned UPDATE definition with one explicit creation instant.
/// Physical source admission occurs only in the consuming image factory.
pub struct UpdateQueryCreationDefinition {
    pub(super) declaration: NativeUpdateQueryDeclaration,
}

impl UpdateQueryCreationDefinition {
    /// Capture the complete ordered UPDATE body as inert role data.
    /// Targets are not checked against source membership: saved syntax can name
    /// unresolved fields/sources, and no executable capability is issued here.
    ///
    /// # Errors
    /// Refuses invalid names, prompts, empty leaves, native Short Text geometry,
    /// overflow, allocation, caller limits or cancellation.
    pub fn capture(
        destination: &str,
        spec: UpdateQuerySpec<'_>,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        name(destination, budget, cancelled)?;
        name(spec.table, budget, cancelled)?;
        optional_name(spec.source_alias, budget, cancelled)?;
        if spec.assignments.is_empty() {
            return Err(QueryCreationError::Definition);
        }
        let total = BASE_UPDATE_FRAGMENT_COUNT
            .checked_add(spec.parameters.len())
            .and_then(|total| total.checked_add(spec.assignments.len()))
            .and_then(|total| total.checked_add(usize::from(spec.selection.is_some())))
            .ok_or(QueryCreationError::Definition)?;
        u32::try_from(total).map_err(|_| QueryCreationError::Definition)?;
        let parameters = parameters::capture(spec.parameters, budget, cancelled)?;
        let mut assignments = vector(spec.assignments.len(), budget, cancelled)?;
        for assignment in spec.assignments {
            check(budget, cancelled)?;
            expression_leaf(assignment.target, budget, cancelled)?;
            // Name2 is a Short Text cell containing a rendered field reference;
            // it is not one object identifier and must not use that name policy.
            budget.charge(Resource::Steps, assignment.target.len() as u64)?;
            if assignment.target.encode_utf16().count() > MAX_SHORT_TEXT_UNITS {
                return Err(QueryCreationError::Definition);
            }
            expression_leaf(assignment.expression, budget, cancelled)?;
            assignments.push(NativeUpdateQueryAssignment {
                target: copy_text(assignment.target, budget, cancelled)?,
                expression: copy_text(assignment.expression, budget, cancelled)?,
            });
        }
        if let Some(selection) = spec.selection {
            expression_leaf(selection, budget, cancelled)?;
        }
        Ok(Self {
            declaration: NativeUpdateQueryDeclaration {
                name: copy_text(destination, budget, cancelled)?,
                table: copy_text(spec.table, budget, cancelled)?,
                source_alias: copy_optional(spec.source_alias, budget, cancelled)?,
                parameters,
                assignments,
                selection: copy_optional(spec.selection, budget, cancelled)?,
                captured_at,
            },
        })
    }

    pub(crate) fn into_declaration(self) -> NativeUpdateQueryDeclaration {
        self.declaration
    }

    pub(crate) fn from_declaration(
        declaration: NativeUpdateQueryDeclaration,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        update_validation::validate(&declaration, budget, cancelled).map_err(
            |error| match error {
                ValidationError::Inspect(error) => QueryCreationError::Inspect(error),
                ValidationError::Invalid => QueryCreationError::Definition,
            },
        )?;
        Ok(Self { declaration })
    }

    /// Exact destination.
    pub fn name(&self) -> &str {
        self.declaration.name()
    }
    /// Actual declared source table.
    pub fn table(&self) -> &str {
        self.declaration.table()
    }
    /// Declared source alias.
    pub fn source_alias(&self) -> Option<&str> {
        self.declaration.source_alias()
    }
    /// All ordered declarations.
    pub fn parameters(&self) -> &[crate::NativeSelectQueryParameter] {
        self.declaration.parameters()
    }
    /// All ordered assignments.
    pub fn assignments(&self) -> &[NativeUpdateQueryAssignment] {
        self.declaration.assignments()
    }
    /// Optional WHERE expression.
    pub fn selection(&self) -> Option<&str> {
        self.declaration.selection()
    }
    /// Explicit catalog creation/update DATE.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.declaration.captured_at()
    }
    pub(crate) fn fragment_count(&self) -> Result<usize, QueryCreationError> {
        BASE_UPDATE_FRAGMENT_COUNT
            .checked_add(self.parameters().len())
            .and_then(|count| count.checked_add(self.assignments().len()))
            .and_then(|count| count.checked_add(usize::from(self.selection().is_some())))
            .ok_or(QueryCreationError::Definition)
    }
}
