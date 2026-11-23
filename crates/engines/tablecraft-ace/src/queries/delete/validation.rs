//! Complete inert DELETE data checks shared by actual encoding and reconstruction.
use super::NativeDeleteQueryDeclaration;
use crate::{header::check, queries::select::validation};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

pub(crate) fn validate(
    value: &NativeDeleteQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), validation::Error> {
    validation::name(value.name(), budget, cancelled)?;
    validation::name(value.table(), budget, cancelled)?;
    if let Some(alias) = value.source_alias() {
        validation::name(alias, budget, cancelled)?;
    }
    let rows = value.fragment_count().ok_or(validation::Error::Invalid)?;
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
    if let Some(targets) = value.targets() {
        if targets.is_empty() {
            return Err(validation::Error::Invalid);
        }
        for target in targets {
            validation::expression(target, budget, cancelled)?;
        }
    }
    if let Some(selection) = value.selection() {
        validation::expression(selection, budget, cancelled)?;
    }
    Ok(())
}
