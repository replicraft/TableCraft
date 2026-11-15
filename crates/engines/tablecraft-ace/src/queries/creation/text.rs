//! Paid independent string ownership for immutable native declarations.
use crate::{InspectError, QueryCreationError, header::check};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(crate) fn copy_text(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge_allocation(value.len() as u64, 1)?;
    budget.charge(Resource::Steps, value.len() as u64)?;
    // NO_CLONE: The captured native declaration outlives the caller's borrowed
    // text and must stay immutable when that caller edits or drops its model.
    // This allocation is the independent owner; transient rendering borrows it.
    let mut result = String::new();
    result
        .try_reserve_exact(value.len())
        .map_err(|_| InspectError::Allocation)?;
    result.push_str(value);
    Ok(result)
}
