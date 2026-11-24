//! Shared SELECT clause capture, independent of the source relation geometry.
use crate::{
    LocalSelectField, NativeLocalSelectProjection, NativeSelectQueryParameter,
    NativeSelectQueryProjection, NativeSelectQuerySort, QueryCreationError, SelectQueryParameter,
    SelectQueryPredicate, SelectQueryProjection, SelectQuerySort,
    header::check,
    queries::creation::{
        declaration::{copy_optional, expression_leaf, name, optional_name, vector},
        parameters,
        text::copy_text,
    },
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

/// Borrowed logical clause inputs shared by distinct native source profiles.
#[derive(Clone, Copy)]
pub(crate) struct Input<'a> {
    pub predicate: SelectQueryPredicate,
    pub parameters: &'a [SelectQueryParameter<'a>],
    pub projections: &'a [SelectQueryProjection<'a>],
    pub selection: Option<&'a str>,
    pub group_by: &'a [&'a str],
    pub having: Option<&'a str>,
    pub order_by: &'a [SelectQuerySort<'a>],
}

/// Owned role payloads without a table identity, destination or save capability.
pub(crate) struct Clauses {
    pub predicate: SelectQueryPredicate,
    pub parameters: Vec<NativeSelectQueryParameter>,
    pub projections: Vec<NativeSelectQueryProjection>,
    pub selection: Option<String>,
    pub group_by: Vec<String>,
    pub having: Option<String>,
    pub order_by: Vec<NativeSelectQuerySort>,
}

pub(crate) struct Captured<'a> {
    clauses: Clauses,
    selection: Option<&'a str>,
    having: Option<&'a str>,
}

impl Captured<'_> {
    pub(crate) fn finish(
        mut self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Clauses, QueryCreationError> {
        self.clauses.selection = copy_optional(self.selection, budget, cancelled)?;
        self.clauses.having = copy_optional(self.having, budget, cancelled)?;
        Ok(self.clauses)
    }
}

pub(crate) fn capture<'a>(
    input: Input<'a>,
    labels: &[&str],
    base_fragments: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Captured<'a>, QueryCreationError> {
    if input.projections.is_empty() {
        return Err(QueryCreationError::Definition);
    }

    crate::queries::select::validation::predicate(input.predicate).map_err(validation_error)?;
    let total = [
        input.parameters.len(),
        input.projections.len(),
        input.group_by.len(),
        input.order_by.len(),
        usize::from(input.selection.is_some()),
        usize::from(input.having.is_some()),
    ]
    .into_iter()
    .try_fold(base_fragments, usize::checked_add)
    .ok_or(QueryCreationError::Definition)?;
    u32::try_from(total).map_err(|_| QueryCreationError::Definition)?;

    let parameters = parameters::capture(input.parameters, budget, cancelled)?;
    let mut projections = vector(input.projections.len(), budget, cancelled)?;
    for projection in input.projections {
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
                qualified(qualifier, labels, budget, cancelled)?;
                optional_name(alias, budget, cancelled)?;
                NativeSelectQueryProjection::Source(NativeLocalSelectProjection::field(
                    copy_text(field, budget, cancelled)?,
                    copy_optional(qualifier, budget, cancelled)?,
                    copy_optional(alias, budget, cancelled)?,
                ))
            }
            SelectQueryProjection::Wildcard { qualifier } => {
                qualified(qualifier, labels, budget, cancelled)?;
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

    let mut group_by = vector(input.group_by.len(), budget, cancelled)?;
    for expression in input.group_by {
        expression_leaf(expression, budget, cancelled)?;
        group_by.push(copy_text(expression, budget, cancelled)?);
    }

    let mut order_by = vector(input.order_by.len(), budget, cancelled)?;
    for sort in input.order_by {
        expression_leaf(sort.expression, budget, cancelled)?;
        order_by.push(NativeSelectQuerySort {
            expression: copy_text(sort.expression, budget, cancelled)?,
            descending: sort.descending,
        });
    }

    for expression in [input.selection, input.having].into_iter().flatten() {
        expression_leaf(expression, budget, cancelled)?;
    }

    Ok(Captured {
        clauses: Clauses {
            predicate: input.predicate,
            parameters,
            projections,
            selection: None,
            group_by,
            having: None,
            order_by,
        },
        selection: input.selection,
        having: input.having,
    })
}

fn qualified(
    qualifier: Option<&str>,
    labels: &[&str],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let Some(qualifier) = qualifier else {
        return Ok(());
    };
    name(qualifier, budget, cancelled)?;
    let mut matches = 0_usize;
    for label in labels {
        if labels.len() > 1 {
            check(budget, cancelled)?;
        }
        budget.charge(Resource::Steps, qualifier.len().max(label.len()) as u64)?;
        if NameComparison::AsciiInsensitive.equals(qualifier, label) {
            matches += 1;
        }
    }
    if matches != 1 {
        return Err(QueryCreationError::Definition);
    }
    Ok(())
}

pub(crate) fn validation_error(
    error: crate::queries::select::validation::Error,
) -> QueryCreationError {
    match error {
        crate::queries::select::validation::Error::Inspect(error) => {
            QueryCreationError::Inspect(error)
        }
        crate::queries::select::validation::Error::Invalid => QueryCreationError::Definition,
    }
}
