//! Captured constant SELECT metadata, never SQL or mutation authority.
use super::QueryCreationError;
use crate::{
    NativeConstantQueryDeclaration, queries::select::validation::Error as ValidationError,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

/// Owned native constant-SELECT request with an explicit creation time.
///
/// This first declaration represents one signed LONG constant and an explicit
/// result alias. It does not evaluate SQL or qualify a native source.
pub struct QueryCreationDefinition {
    declaration: NativeConstantQueryDeclaration,
}

impl QueryCreationDefinition {
    /// Capture native names, a constant and exact caller-supplied DATE bits.
    /// The engine never reads a clock or qualifies physical storage here.
    /// # Errors
    /// Refuses invalid names, cancellation, allocation and caller resources.
    pub fn capture(
        destination: &str,
        alias: &str,
        value: i32,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        NativeConstantQueryDeclaration::capture(
            destination,
            alias,
            value,
            captured_at,
            budget,
            cancelled,
        )
        .map(|declaration| Self { declaration })
        .map_err(data_error)
    }

    pub(crate) fn from_owned(
        name: String,
        alias: String,
        value: i32,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        NativeConstantQueryDeclaration::from_owned(
            name,
            alias,
            value,
            captured_at,
            budget,
            cancelled,
        )
        .map(|declaration| Self { declaration })
        .map_err(data_error)
    }

    pub(crate) fn into_parts(self) -> (String, String, i32, LegacyDateTime) {
        self.declaration.into_parts()
    }

    pub(crate) fn declaration(&self) -> &NativeConstantQueryDeclaration {
        &self.declaration
    }

    /// Exact destination object spelling.
    pub fn name(&self) -> &str {
        self.declaration.name()
    }

    /// Explicit result-column alias, separate from its expression.
    pub fn alias(&self) -> &str {
        self.declaration.alias()
    }

    /// Captured signed LONG literal, never a computed result.
    pub const fn value(&self) -> i32 {
        self.declaration.value()
    }

    /// Exact native DATE fact retained for both new catalog date fields.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.declaration.captured_at()
    }
}

fn data_error(error: ValidationError) -> QueryCreationError {
    match error {
        ValidationError::Inspect(error) => QueryCreationError::Inspect(error),
        ValidationError::Invalid => QueryCreationError::Definition,
    }
}
