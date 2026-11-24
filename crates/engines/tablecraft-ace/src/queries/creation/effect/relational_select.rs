//! Sealed relational creation assembly, independent of nonjournalable candidates.
use super::{Family, NativeQueryCreationEffect};
use crate::queries::relational_select::source_identity::CapturedSources;
use crate::{
    NativeImage, QueryCreationError, RelationalSelectQueryCreationDefinition, header::check,
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) struct NativeRelationalSelectQueryCreationParts {
    definition: RelationalSelectQueryCreationDefinition,
    effect: NativeQueryCreationEffect,
    source: CapturedSources,
}

impl NativeRelationalSelectQueryCreationParts {
    pub(crate) fn prepare(
        image: NativeImage,
        definition: RelationalSelectQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;
        let built = crate::table::mutation::query_creation::relational_select::build(
            &image,
            &definition,
            budget,
            cancelled,
        )?;
        Ok(Self {
            definition,
            source: built.source,
            effect: NativeQueryCreationEffect {
                family: Family::RelationalSelect,
                before: image,
                after: built.after,
                native_id: built.native_id,
                storage_change: built.storage_change,
            },
        })
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        RelationalSelectQueryCreationDefinition,
        NativeQueryCreationEffect,
        CapturedSources,
    ) {
        (self.definition, self.effect, self.source)
    }
}
