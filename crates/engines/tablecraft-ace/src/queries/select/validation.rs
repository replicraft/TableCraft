//! Paid data validation shared by native reconstruction and original framing.
use super::{
    NativeSelectQueryDeclaration, NativeSelectQueryProjection, SelectQueryParameterType,
    SelectQueryPredicate, SelectQueryProjection,
    view::{Relations, SelectView},
};
use crate::{
    InspectError, LocalSelectField,
    format::data_type::MAX_SHORT_TEXT_UNITS,
    header::check,
    identifier,
    queries::parameter_prompt::{QueryParameterPromptError, requires_brackets},
};
use tablecraft_core::limits::{LimitError, Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

const MAX_TOP_PERCENT: u32 = 100;

pub(crate) enum Error {
    Inspect(InspectError),
    Invalid,
}

impl From<InspectError> for Error {
    fn from(error: InspectError) -> Self {
        Self::Inspect(error)
    }
}

impl From<LimitError> for Error {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

pub(crate) fn validate(
    value: &NativeSelectQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    name(value.name(), budget, cancelled)?;
    name(value.table(), budget, cancelled)?;
    if let Some(alias) = value.source_alias() {
        name(alias, budget, cancelled)?;
    }
    validate_clauses(value.into(), budget, cancelled)
}

pub(crate) fn validate_clauses(
    value: SelectView<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    predicate(value.predicate())?;
    if value.projections().is_empty() || value.fragment_count().is_none() {
        return Err(Error::Invalid);
    }

    for (position, declaration) in value.parameters().iter().enumerate() {
        check(budget, cancelled)?;
        budget.charge(Resource::Rows, 1)?;
        parameter(
            declaration.name(),
            declaration.data_type(),
            budget,
            cancelled,
        )?;
        for before in &value.parameters()[..position] {
            check(budget, cancelled)?;
            budget.charge(
                Resource::Steps,
                before.name().len().max(declaration.name().len()) as u64,
            )?;
            if NameComparison::AsciiInsensitive.equals(before.name(), declaration.name()) {
                return Err(Error::Invalid);
            }
        }
    }

    for item in value.projections() {
        check(budget, cancelled)?;
        budget.charge(Resource::Rows, 1)?;
        let source_projection = match item {
            NativeSelectQueryProjection::Source(field) => field.as_input(),
            NativeSelectQueryProjection::Expression { expression, alias } => {
                projection(
                    SelectQueryProjection::Expression {
                        expression,
                        alias: alias.as_deref(),
                    },
                    projection_label(value.relations, None, budget, cancelled)?,
                    budget,
                    cancelled,
                )?;
                continue;
            }
        };
        let qualifier = match source_projection {
            crate::LocalSelectProjection::Field(field) => field.qualifier,
            crate::LocalSelectProjection::Wildcard { qualifier } => qualifier,
        };
        projection(
            match source_projection {
                crate::LocalSelectProjection::Field(field) => SelectQueryProjection::Field(field),
                crate::LocalSelectProjection::Wildcard { qualifier } => {
                    SelectQueryProjection::Wildcard { qualifier }
                }
            },
            projection_label(value.relations, qualifier, budget, cancelled)?,
            budget,
            cancelled,
        )?;
    }

    for text in [value.selection(), value.having()].into_iter().flatten() {
        expression(text, budget, cancelled)?;
    }

    for text in value.group_by() {
        expression(text, budget, cancelled)?;
    }

    for sort in value.order_by() {
        expression(sort.expression(), budget, cancelled)?;
    }

    Ok(())
}

fn projection_label<'a>(
    relations: Relations<'a>,
    qualifier: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<&'a str, Error> {
    match relations {
        Relations::Single { table, alias } => Ok(alias.unwrap_or(table)),
        Relations::Forest { sources, .. } => {
            let Some(qualifier) = qualifier else {
                return sources
                    .first()
                    .map(|source| source.label())
                    .ok_or(Error::Invalid);
            };
            let mut selected = None;
            for source in sources {
                check(budget, cancelled)?;
                budget.charge(
                    Resource::Steps,
                    qualifier.len().max(source.label().len()) as u64,
                )?;
                if NameComparison::AsciiInsensitive.equals(qualifier, source.label())
                    && selected.replace(source.label()).is_some()
                {
                    return Err(Error::Invalid);
                }
            }
            selected.ok_or(Error::Invalid)
        }
    }
}

pub(crate) fn name(
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    if !identifier::valid_name(text, budget, cancelled)? {
        return Err(Error::Invalid);
    }

    Ok(())
}

pub(crate) fn predicate(value: SelectQueryPredicate) -> Result<(), Error> {
    if value
        .top
        .is_some_and(|top| top.percent && top.count > MAX_TOP_PERCENT)
    {
        return Err(Error::Invalid);
    }

    Ok(())
}

pub(crate) fn parameter(
    text: &str,
    kind: SelectQueryParameterType,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    let bracketed = requires_brackets(text, budget, cancelled).map_err(|error| match error {
        QueryParameterPromptError::Invalid | QueryParameterPromptError::RuntimeReference => {
            Error::Invalid
        }
        QueryParameterPromptError::Cancelled => Error::Inspect(InspectError::Cancelled),
        QueryParameterPromptError::Limit(error) => Error::Inspect(error.into()),
        QueryParameterPromptError::Allocation => Error::Inspect(InspectError::Allocation),
    })?;
    let mut units = if bracketed { "[]".len() } else { 0 };
    for _ in text.encode_utf16() {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        units += 1;
        if units > MAX_SHORT_TEXT_UNITS {
            return Err(Error::Invalid);
        }
    }

    if let SelectQueryParameterType::Text {
        length: Some(length),
    } = kind
        && (length == 0 || i32::try_from(length).is_err())
    {
        return Err(Error::Invalid);
    }

    Ok(())
}

pub(crate) fn projection(
    item: SelectQueryProjection<'_>,
    source: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    let (qualifier, alias) = match item {
        SelectQueryProjection::Field(LocalSelectField {
            name: field,
            qualifier,
            alias,
        }) => {
            name(field, budget, cancelled)?;
            if field == "*" {
                return Err(Error::Invalid);
            }
            (qualifier, alias)
        }
        SelectQueryProjection::Wildcard { qualifier } => (qualifier, None),
        SelectQueryProjection::Expression {
            expression: text,
            alias,
        } => {
            expression(text, budget, cancelled)?;
            (None, alias)
        }
    };
    if let Some(alias) = alias {
        name(alias, budget, cancelled)?;
    }

    if let Some(qualifier) = qualifier {
        name(qualifier, budget, cancelled)?;
        budget.charge(Resource::Steps, qualifier.len().max(source.len()) as u64)?;
        if !NameComparison::AsciiInsensitive.equals(qualifier, source) {
            return Err(Error::Invalid);
        }
    }

    Ok(())
}

pub(crate) fn expression(
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Steps, text.len() as u64)?;
    if text.trim().is_empty() || text.contains('\0') || u32::try_from(text.len()).is_err() {
        return Err(Error::Invalid);
    }

    Ok(())
}
