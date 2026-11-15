//! Legacy direct-field/wildcard policy through the shared metadata observer.
use crate::{
    LocalSelectQueryCreationDefinition, NativeImage, QueryCreationError,
    queries::creation::source_identity::QuerySourceIdentity,
    table::mutation::query_creation::local_source,
};
use tablecraft_core::limits::ResourceBudget;

pub(super) fn capture(
    image: &NativeImage,
    definition: &LocalSelectQueryCreationDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<QuerySourceIdentity, QueryCreationError> {
    local_source::capture(
        image,
        definition.table(),
        local_source::ProjectionPolicy::SelectedScalars,
        definition.projections().iter().map(Some),
        budget,
        cancelled,
    )
}
