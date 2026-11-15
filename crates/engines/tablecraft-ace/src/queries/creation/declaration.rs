//! Paid native declaration capture shared by actual SELECT and UPDATE consumers.
use super::text::copy_text;
use crate::{
    InspectError, QueryCreationError, header::check, identifier,
    queries::parameter_prompt::QueryParameterPromptError,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(crate) fn vector<T>(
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

pub(crate) fn name(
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

pub(crate) fn optional_name(
    value: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    value
        .map(|value| name(value, budget, cancelled))
        .transpose()?;
    Ok(())
}

pub(crate) fn expression_leaf(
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

pub(crate) fn copy_optional(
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
