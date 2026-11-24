//! Immutable SELECT metadata capture, without SQL parsing or row evaluation.
use crate::{
    NativeSelectQueryParameter, NativeSelectQueryProjection, NativeSelectQuerySort, QueryAttribute,
    QueryCreationError, SelectQueryPredicate, SelectQuerySpec,
    queries::creation::{
        declaration::{copy_optional, name, optional_name},
        text::copy_text,
    },
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

const BASE_SELECT_FRAGMENT_COUNT: usize = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Table,
    QueryAttribute::End,
]
.len();

/// Owned one-source SELECT metadata with an explicit captured catalog DATE.
/// Native source/geometry admission occurs only in the consuming image factory.
pub struct SelectQueryCreationDefinition {
    declaration: crate::NativeSelectQueryDeclaration,
}

impl SelectQueryCreationDefinition {
    /// Capture an ordered typed declaration without granting arbitrary row access.
    /// Expression strings are inert role-scoped metadata; the SQL adapter owns
    /// syntax, referenced-field semantics and complete parsed-model agreement.
    ///
    /// # Errors
    /// Refuses invalid names/prompts, empty projection/expression leaves, wrong
    /// source qualifiers, unrepresentable counts/lengths, limits or cancellation.
    pub fn capture(
        destination: &str,
        spec: SelectQuerySpec<'_>,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        name(destination, budget, cancelled)?;
        name(spec.source.table, budget, cancelled)?;
        optional_name(spec.source.alias, budget, cancelled)?;
        let clauses = super::clauses::capture(
            super::clauses::Input {
                predicate: spec.predicate,
                parameters: spec.parameters,
                projections: spec.projections,
                selection: spec.selection,
                group_by: spec.group_by,
                having: spec.having,
                order_by: spec.order_by,
            },
            &[spec.source.alias.unwrap_or(spec.source.table)],
            BASE_SELECT_FRAGMENT_COUNT,
            budget,
            cancelled,
        )?;
        let destination = copy_text(destination, budget, cancelled)?;
        let table = copy_text(spec.source.table, budget, cancelled)?;
        let source_alias = copy_optional(spec.source.alias, budget, cancelled)?;
        let clauses = clauses.finish(budget, cancelled)?;
        let declaration = crate::NativeSelectQueryDeclaration {
            name: destination,
            table,
            source_alias,
            predicate: clauses.predicate,
            parameters: clauses.parameters,
            projections: clauses.projections,
            selection: clauses.selection,
            group_by: clauses.group_by,
            having: clauses.having,
            order_by: clauses.order_by,
            captured_at,
        };
        let result = Self { declaration };
        result.fragment_count()?;
        Ok(result)
    }

    pub(crate) fn into_declaration(self) -> crate::NativeSelectQueryDeclaration {
        self.declaration
    }

    pub(crate) fn from_declaration(
        declaration: crate::NativeSelectQueryDeclaration,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        crate::queries::select::validation::validate(&declaration, budget, cancelled).map_err(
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

    /// Destination query name.
    pub fn name(&self) -> &str {
        &self.declaration.name
    }

    /// Written local table name.
    pub fn table(&self) -> &str {
        &self.declaration.table
    }

    /// Optional source alias.
    pub fn source_alias(&self) -> Option<&str> {
        self.declaration.source_alias.as_deref()
    }

    /// Closed SELECT modifier declaration.
    pub const fn predicate(&self) -> SelectQueryPredicate {
        self.declaration.predicate
    }

    /// Ordered logical prompt declarations.
    pub fn parameters(&self) -> &[NativeSelectQueryParameter] {
        &self.declaration.parameters
    }

    /// Ordered projections, with wildcards unexpanded.
    pub fn projections(&self) -> &[NativeSelectQueryProjection] {
        &self.declaration.projections
    }

    /// Optional WHERE metadata.
    pub fn selection(&self) -> Option<&str> {
        self.declaration.selection.as_deref()
    }

    /// Ordered grouping metadata.
    pub fn group_by(&self) -> &[String] {
        &self.declaration.group_by
    }

    /// Optional HAVING metadata.
    pub fn having(&self) -> Option<&str> {
        self.declaration.having.as_deref()
    }

    /// Ordered sort metadata.
    pub fn order_by(&self) -> &[NativeSelectQuerySort] {
        &self.declaration.order_by
    }

    /// Exact captured creation/update DATE, without a clock dependency.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.declaration.captured_at
    }

    pub(crate) fn declaration(&self) -> &crate::NativeSelectQueryDeclaration {
        &self.declaration
    }

    pub(crate) fn fragment_count(&self) -> Result<usize, QueryCreationError> {
        self.declaration
            .fragment_count()
            .ok_or(QueryCreationError::Definition)
    }
}
