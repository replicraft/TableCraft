//! Explicit byte-capacity SQL ADD declarations; gallery policy is not inferred.
use super::{CreateColumn, CreateDatabaseError, ordinary_field::Definition};
use tablecraft_core::limits::ResourceBudget;

/// One explicit short-binary field with every optional policy absent.
/// This retains the declaration only; source qualification and persistence are separate.
pub struct BinaryFieldAdditionDefinition {
    inner: Definition,
}

impl BinaryFieldAdditionDefinition {
    /// Capture a binary declaration using the native constructor's byte-capacity bounds.
    ///
    /// # Errors
    /// Refuses non-binary types, properties, unsupported names, allocation,
    /// cancellation and cumulative caller budget exhaustion.
    pub fn capture(
        column: CreateColumn<'_>,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, CreateDatabaseError> {
        Ok(Self {
            inner: Definition::capture_binary(column, budget, cancelled)?,
        })
    }

    /// Exact requested field spelling.
    pub fn name(&self) -> &str {
        self.inner.name()
    }

    /// Exact byte-capacity declaration with all optional properties absent.
    pub fn column(&self) -> CreateColumn<'_> {
        self.inner.column()
    }

    pub(crate) fn shared(&self) -> &Definition {
        &self.inner
    }
}
