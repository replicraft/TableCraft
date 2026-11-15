//! Immutable SELECT metadata capture, without SQL parsing or row evaluation.
use crate::{
    InspectError, LocalSelectField, NativeLocalSelectProjection, NativeSelectQueryParameter,
    NativeSelectQueryProjection, NativeSelectQuerySort, QueryAttribute, QueryCreationError,
    SelectQueryParameterType, SelectQueryPredicate, SelectQueryProjection, SelectQuerySpec,
    format::data_type::MAX_SHORT_TEXT_UNITS,
    header::check,
    identifier,
    queries::creation::text::copy_text,
    queries::parameter_prompt::{QueryParameterPromptError, requires_brackets},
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
        let mut parameters = vector(spec.parameters.len(), budget, cancelled)?;
        for parameter in spec.parameters {
            check(budget, cancelled)?;
            let bracketed =
                requires_brackets(parameter.name, budget, cancelled).map_err(prompt_error)?;
            budget.charge(Resource::Steps, parameter.name.len() as u64)?;
            let physical_units = parameter
                .name
                .encode_utf16()
                .count()
                .checked_add(if bracketed { "[]".len() } else { 0 })
                .ok_or(QueryCreationError::Definition)?;
            // This is the actual qualified MSysQueries Name1 Short Text width.
            // Preferred encoding and whole-record fit remain record-owner checks.
            if physical_units > MAX_SHORT_TEXT_UNITS {
                return Err(QueryCreationError::Definition);
            }
            if let SelectQueryParameterType::Text {
                length: Some(length),
            } = parameter.data_type
                && (length == 0 || i32::try_from(length).is_err())
            {
                return Err(QueryCreationError::Definition);
            }
            for old in &parameters {
                let old: &NativeSelectQueryParameter = old;
                budget.charge(
                    Resource::Steps,
                    old.name.len().max(parameter.name.len()) as u64,
                )?;
                if NameComparison::AsciiInsensitive.equals(&old.name, parameter.name) {
                    return Err(QueryCreationError::Definition);
                }
            }
            parameters.push(NativeSelectQueryParameter {
                name: copy_text(parameter.name, budget, cancelled)?,
                data_type: parameter.data_type,
            });
        }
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

fn vector<T>(
    count: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<T>, QueryCreationError> {
    check(budget, cancelled)?;
    u32::try_from(count).map_err(|_| QueryCreationError::Definition)?;
    budget.charge_allocation(count as u64, size_of::<T>() as u64)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    Ok(result)
}

fn name(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    if identifier::valid_name(value, budget, cancelled)? {
        Ok(())
    } else {
        Err(QueryCreationError::Definition)
    }
}

fn optional_name(
    value: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    value
        .map(|value| name(value, budget, cancelled))
        .transpose()?;
    Ok(())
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

fn expression_leaf(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge(Resource::Steps, value.len() as u64)?;
    if value.trim().is_empty() || value.contains('\0') || u32::try_from(value.len()).is_err() {
        return Err(QueryCreationError::Definition);
    }

    Ok(())
}

fn copy_optional(
    value: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, QueryCreationError> {
    value
        .map(|value| copy_text(value, budget, cancelled))
        .transpose()
}

pub(crate) fn prompt_error(error: QueryParameterPromptError) -> QueryCreationError {
    match error {
        QueryParameterPromptError::Invalid | QueryParameterPromptError::RuntimeReference => {
            QueryCreationError::Definition
        }
        QueryParameterPromptError::Cancelled => InspectError::Cancelled.into(),
        QueryParameterPromptError::Limit(error) => error.into(),
        QueryParameterPromptError::Allocation => InspectError::Allocation.into(),
    }
}
