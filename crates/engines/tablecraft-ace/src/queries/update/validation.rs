//! Inert UPDATE declaration validation shared with semantic-original decoding.
use super::NativeUpdateQueryDeclaration;
use crate::QueryAttribute;
use crate::{format::data_type::MAX_SHORT_TEXT_UNITS, header::check, queries::select::validation};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

const BASE_ROWS: usize = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Table,
    QueryAttribute::End,
]
.len();

pub(crate) fn validate(
    value: &NativeUpdateQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), validation::Error> {
    validation::name(value.name(), budget, cancelled)?;
    validation::name(value.table(), budget, cancelled)?;
    if let Some(alias) = value.source_alias() {
        validation::name(alias, budget, cancelled)?;
    }
    if value.assignments().is_empty() {
        return Err(validation::Error::Invalid);
    }
    let rows = BASE_ROWS
        .checked_add(value.parameters().len())
        .and_then(|n| n.checked_add(value.assignments().len()))
        .and_then(|n| n.checked_add(usize::from(value.selection().is_some())))
        .ok_or(validation::Error::Invalid)?;
    u32::try_from(rows).map_err(|_| validation::Error::Invalid)?;
    for (position, parameter) in value.parameters().iter().enumerate() {
        validation::parameter(parameter.name(), parameter.data_type(), budget, cancelled)?;
        for previous in &value.parameters()[..position] {
            check(budget, cancelled)?;
            budget.charge(
                Resource::Steps,
                previous.name().len().max(parameter.name().len()) as u64,
            )?;
            if NameComparison::AsciiInsensitive.equals(previous.name(), parameter.name()) {
                return Err(validation::Error::Invalid);
            }
        }
    }
    for assignment in value.assignments() {
        target(assignment.target(), budget, cancelled)?;
        validation::expression(assignment.expression(), budget, cancelled)?;
    }
    if let Some(selection) = value.selection() {
        validation::expression(selection, budget, cancelled)?;
    }
    Ok(())
}

pub(crate) fn target(
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), validation::Error> {
    validation::expression(text, budget, cancelled)?;
    for (position, _) in text.encode_utf16().enumerate() {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        if position >= MAX_SHORT_TEXT_UNITS {
            return Err(validation::Error::Invalid);
        }
    }
    Ok(())
}
