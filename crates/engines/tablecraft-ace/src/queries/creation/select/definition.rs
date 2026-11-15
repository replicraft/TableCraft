//! Immutable SELECT metadata capture, without SQL parsing or row evaluation.
use crate::{
    LocalSelectField, NativeLocalSelectProjection, NativeSelectQueryParameter,
    NativeSelectQueryProjection, NativeSelectQuerySort, QueryAttribute, QueryCreationError,
    SelectQueryPredicate, SelectQueryProjection, SelectQuerySpec,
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
use tablecraft_schema::NameComparison;

const MAX_TOP_PERCENT: u32 = 100;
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
        if spec.projections.is_empty() {
            return Err(QueryCreationError::Definition);
        }
        if spec
            .predicate
            .top
            .is_some_and(|top| top.percent && top.count > MAX_TOP_PERCENT)
        {
            return Err(QueryCreationError::Definition);
        }
        let total = [
            spec.parameters.len(),
            spec.projections.len(),
            spec.group_by.len(),
            spec.order_by.len(),
            usize::from(spec.selection.is_some()),
            usize::from(spec.having.is_some()),
        ]
        .into_iter()
        .try_fold(BASE_SELECT_FRAGMENT_COUNT, usize::checked_add)
        .ok_or(QueryCreationError::Definition)?;
        u32::try_from(total).map_err(|_| QueryCreationError::Definition)?;
        let parameters = parameters::capture(spec.parameters, budget, cancelled)?;
        let source = spec.source.alias.unwrap_or(spec.source.table);
        let mut projections = vector(spec.projections.len(), budget, cancelled)?;
        for projection in spec.projections {
            check(budget, cancelled)?;
            projections.push(match *projection {
                SelectQueryProjection::Field(LocalSelectField {
                    name: field,
                    qualifier,
                    alias,
                }) => {
                    name(field, budget, cancelled)?;
                    if field == "*" {
                        return Err(QueryCreationError::Definition);
                    }
                    qualified(qualifier, source, budget, cancelled)?;
                    optional_name(alias, budget, cancelled)?;
                    NativeSelectQueryProjection::Source(NativeLocalSelectProjection::field(
                        copy_text(field, budget, cancelled)?,
                        copy_optional(qualifier, budget, cancelled)?,
                        copy_optional(alias, budget, cancelled)?,
                    ))
                }
                SelectQueryProjection::Wildcard { qualifier } => {
                    qualified(qualifier, source, budget, cancelled)?;
                    NativeSelectQueryProjection::Source(NativeLocalSelectProjection::wildcard(
                        copy_optional(qualifier, budget, cancelled)?,
                    ))
                }
                SelectQueryProjection::Expression { expression, alias } => {
                    expression_leaf(expression, budget, cancelled)?;
                    optional_name(alias, budget, cancelled)?;
                    NativeSelectQueryProjection::Expression {
                        expression: copy_text(expression, budget, cancelled)?,
                        alias: copy_optional(alias, budget, cancelled)?,
                    }
                }
            });
        }
        let mut group_by = vector(spec.group_by.len(), budget, cancelled)?;
        for expression in spec.group_by {
            expression_leaf(expression, budget, cancelled)?;
            group_by.push(copy_text(expression, budget, cancelled)?);
        }
        let mut order_by = vector(spec.order_by.len(), budget, cancelled)?;
        for sort in spec.order_by {
            expression_leaf(sort.expression, budget, cancelled)?;
            order_by.push(NativeSelectQuerySort {
                expression: copy_text(sort.expression, budget, cancelled)?,
                descending: sort.descending,
            });
        }
        for expression in [spec.selection, spec.having].into_iter().flatten() {
            expression_leaf(expression, budget, cancelled)?;
        }
        let declaration = crate::NativeSelectQueryDeclaration {
            name: copy_text(destination, budget, cancelled)?,
            table: copy_text(spec.source.table, budget, cancelled)?,
            source_alias: copy_optional(spec.source.alias, budget, cancelled)?,
            predicate: spec.predicate,
            parameters,
            projections,
            selection: copy_optional(spec.selection, budget, cancelled)?,
            group_by,
            having: copy_optional(spec.having, budget, cancelled)?,
            order_by,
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

fn qualified(
    qualifier: Option<&str>,
    source: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    if let Some(qualifier) = qualifier {
        name(qualifier, budget, cancelled)?;
        budget.charge(Resource::Steps, qualifier.len().max(source.len()) as u64)?;
        if !NameComparison::AsciiInsensitive.equals(qualifier, source) {
            return Err(QueryCreationError::Definition);
        }
    }

    Ok(())
}
