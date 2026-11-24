//! Captured constant SELECT metadata, never SQL or mutation authority.
#[cfg(feature = "ace16-create")]
use crate::queries::select::validation::Error;
#[cfg(feature = "ace16-create")]
use crate::{InspectError, header::check, identifier};
#[cfg(feature = "ace16-create")]
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_core::values::LegacyDateTime;

/// Exact source-free constant declaration with a caller-supplied catalog DATE.
///
/// The declaration represents one signed LONG constant and an explicit
/// result alias. It does not evaluate SQL or qualify a native source.
pub struct NativeConstantQueryDeclaration {
    name: String,
    alias: String,
    value: i32,
    captured_at: LegacyDateTime,
}

impl NativeConstantQueryDeclaration {
    /// Capture native names, a constant and exact caller-supplied DATE bits.
    ///
    /// Creation and replacement retain their own use of this captured DATE.
    /// The data owner never reads a clock or infers a table identity.
    ///
    /// # Errors
    /// Refuses invalid native names, cancellation, allocation and caller limits.
    #[cfg(feature = "ace16-create")]
    pub(crate) fn capture(
        destination: &str,
        alias: &str,
        value: i32,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, Error> {
        validate_names(destination, alias, budget, cancelled)?;

        let name = copy_text(destination, budget, cancelled)?;
        let alias = copy_text(alias, budget, cancelled)?;
        Ok(Self {
            name,
            alias,
            value,
            captured_at,
        })
    }

    #[cfg(feature = "ace16-create")]
    pub(crate) fn from_owned(
        name: String,
        alias: String,
        value: i32,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, Error> {
        validate_names(&name, &alias, budget, cancelled)?;

        Ok(Self {
            name,
            alias,
            value,
            captured_at,
        })
    }

    #[cfg(feature = "ace16-create")]
    pub(crate) fn into_parts(self) -> (String, String, i32, LegacyDateTime) {
        (self.name, self.alias, self.value, self.captured_at)
    }

    #[cfg(feature = "ace16-create")]
    pub(crate) fn validate(
        &self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), Error> {
        validate_names(self.name(), self.alias(), budget, cancelled)
    }

    /// Exact destination object spelling.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Explicit result-column alias; separate from the expression body.
    pub fn alias(&self) -> &str {
        &self.alias
    }

    /// Captured signed LONG literal; never a computed result.
    pub const fn value(&self) -> i32 {
        self.value
    }

    /// Exact captured catalog DATE, interpreted by its consuming native operation.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.captured_at
    }
}

#[cfg(feature = "ace16-create")]
fn validate_names(
    name: &str,
    alias: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    if !identifier::valid_name(name, budget, cancelled)?
        || !identifier::valid_name(alias, budget, cancelled)?
    {
        return Err(Error::Invalid);
    }
    Ok(())
}

#[cfg(feature = "ace16-create")]
fn copy_text(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(value.len() as u64, 1)?;
    budget.charge(Resource::Steps, value.len() as u64)?;
    // NO_CLONE: The captured declaration owns its name independently of the
    // caller's input and moves it through creation/replacement without another copy.
    let mut result = String::new();
    result
        .try_reserve_exact(value.len())
        .map_err(|_| InspectError::Allocation)?;
    result.push_str(value);
    Ok(result)
}
