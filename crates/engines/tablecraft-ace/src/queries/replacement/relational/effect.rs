//! Sealed normal construction reuses the complete replacement effect owner.
use super::{QueryRelationalReplacementDefinition, source::SourceFacts};
use crate::{
    NativeImage, QueryDefinitionReplacementError, queries::replacement::definition::effect::Effect,
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) struct Parts {
    definition: QueryRelationalReplacementDefinition,
    effect: Effect,
    source: SourceFacts,
}

impl Parts {
    pub(crate) fn prepare(
        image: NativeImage,
        definition: QueryRelationalReplacementDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        let (effect, source) = Effect::prepare_relational(image, &definition, budget, cancelled)?;
        Ok(Self {
            definition,
            effect,
            source,
        })
    }

    pub(crate) fn into_parts(self) -> (QueryRelationalReplacementDefinition, Effect, SourceFacts) {
        (self.definition, self.effect, self.source)
    }
}
