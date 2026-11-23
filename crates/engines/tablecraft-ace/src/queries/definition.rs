//! Inert complete proposed definition data, independent of constructive features.
use crate::{NativeSelectQueryDeclaration, NativeUpdateQueryDeclaration};
use tablecraft_core::values::LegacyDateTime;

/// Complete inert proposed body; neither variant grants SQL or mutation authority.
pub enum QueryDefinitionReplacementBody {
    /// Actual existing SELECT serializer grammar, including its clauses and parameters.
    Select(NativeSelectQueryDeclaration),
    /// Ordered UPDATE assignments, WHERE and parameters over one declared source.
    Update(NativeUpdateQueryDeclaration),
}

impl QueryDefinitionReplacementBody {
    /// Existing query selector; replacing the body does not rename the catalog row.
    pub fn name(&self) -> &str {
        match self {
            Self::Select(body) => body.name(),
            Self::Update(body) => body.name(),
        }
    }

    /// Explicit modification DATE, never a creation instant or an engine clock.
    pub const fn captured_update(&self) -> LegacyDateTime {
        match self {
            Self::Select(body) => body.captured_at(),
            Self::Update(body) => body.captured_at(),
        }
    }
}
