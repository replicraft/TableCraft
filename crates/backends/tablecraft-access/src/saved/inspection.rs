//! Positive native-family selection for explicit inert SQL inspection.
#[cfg(test)]
mod tests;
use super::{
    SavedDelete, SavedRead, SavedReadError, SavedUpdate, crosstab, delete, fragments,
    reconstruct_saved_delete, reconstruct_saved_read, reconstruct_saved_update, union, update,
};
use tablecraft_ace::SavedQueryDefinition;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::{ParseLimits, query::Query};

/// Inert reconstructed query syntax. The action variant cannot become a named
/// retrieval source or gain save/execute authority from this presentation owner.
pub enum SavedQueryInspection {
    /// Qualified SELECT/UNION/crosstab syntax under its existing read owner.
    Read(SavedRead),
    /// Qualified UPDATE syntax under its distinct inert action owner.
    Update(SavedUpdate),
    /// Qualified DELETE syntax; inspection never deletes a record.
    Delete(SavedDelete),
}

impl SavedQueryInspection {
    /// Actual scoped identity and unchanged native fragments.
    pub fn definition(&self) -> &SavedQueryDefinition {
        match self {
            Self::Read(saved) => saved.definition(),
            Self::Update(saved) => saved.definition(),
            Self::Delete(saved) => saved.definition(),
        }
    }

    /// Owned syntax for explicit presentation; no binding or execution occurs.
    pub fn query(&self) -> &Query {
        match self {
            Self::Read(saved) => saved.query(),
            Self::Update(saved) => saved.query(),
            Self::Delete(saved) => saved.query(),
        }
    }
}

/// Reconstruct an actual saved definition for explicit inert SQL inspection.
/// Metadata chooses the qualified retrieval, UPDATE or DELETE owner before parsing;
/// this does not bind, execute, open providers or grant save authority.
///
/// # Errors
/// Refuses unknown/incompatible families, malformed syntax, cancellation,
/// allocation and caller-selected cumulative metadata/syntax resource failures.
pub fn reconstruct_saved_query_inspection(
    definition: SavedQueryDefinition,
    limits: ParseLimits,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<SavedQueryInspection, SavedReadError> {
    if cancelled() {
        return Err(SavedReadError::Cancelled);
    }
    match definition.origin().flags() & fragments::QUERY_FAMILY_MASK {
        fragments::SELECT_FAMILY | crosstab::FAMILY | union::FAMILY => {
            reconstruct_saved_read(definition, limits, budget, cancelled)
                .map(SavedQueryInspection::Read)
        }
        update::FAMILY => reconstruct_saved_update(definition, limits, budget, cancelled)
            .map(SavedQueryInspection::Update),
        delete::FAMILY => reconstruct_saved_delete(definition, limits, budget, cancelled)
            .map(SavedQueryInspection::Delete),
        _ => Err(SavedReadError::Unsupported),
    }
}
