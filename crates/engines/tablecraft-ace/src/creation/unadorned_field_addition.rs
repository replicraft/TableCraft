//! Closed unadorned scalar request, independent of gallery property defaults.
use super::{CreateColumn, CreateDatabaseError, ordinary_field::Definition};
use tablecraft_core::limits::ResourceBudget;

/// One ordinary scalar declaration with every optional field policy absent.
/// Capture retains data only, not native source or persistence authority.
pub struct UnadornedFieldAdditionDefinition {
    definition: Definition,
}

impl UnadornedFieldAdditionDefinition {
    /// Retain an explicit ordinary scalar field without adding gallery policies.
    ///
    /// # Errors
    /// Refuses unsupported types, annotations, invalid qualified ASCII names,
    /// allocation, cancellation and caller budget exhaustion.
    pub fn capture(
        column: CreateColumn<'_>,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, CreateDatabaseError> {
        Ok(Self {
            definition: Definition::capture(column, budget, cancelled)?,
        })
    }

    /// Exact requested field spelling.
    pub fn name(&self) -> &str {
        self.definition.name()
    }

    /// Original explicit field, retaining absent Required, AZL and default facts.
    pub fn column(&self) -> CreateColumn<'_> {
        self.definition.column()
    }

    pub(crate) fn shared(&self) -> &Definition {
        &self.definition
    }
}
