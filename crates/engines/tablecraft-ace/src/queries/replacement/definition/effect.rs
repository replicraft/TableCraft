//! Move-only complete replacement effect from actual native construction and proof.
use super::{NativeQueryDefinitionReplacementCandidate, QueryDefinitionReplacementDefinition};
use crate::{
    NativeImage, QueryDefinitionReplacementError, QueryRelationalReplacementDefinition,
    header::check,
    queries::{
        creation::source_identity::QuerySourceIdentity,
        replacement::relational::source::SourceFacts,
    },
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) struct Effect {
    before: NativeImage,
    after: NativeImage,
    native_id: i32,
}

pub(crate) struct Parts<S = QuerySourceIdentity> {
    definition: QueryDefinitionReplacementDefinition,
    effect: Effect,
    source: S,
}

impl NativeQueryDefinitionReplacementCandidate {
    pub(crate) fn into_definition_replacement_parts(self) -> Parts {
        let Self {
            before,
            after,
            definition,
            native_id,
            source,
        } = self;
        Parts {
            definition,
            effect: Effect {
                before,
                after,
                native_id,
            },
            source,
        }
    }
}

impl Parts<Option<QuerySourceIdentity>> {
    pub(crate) fn prepare_body(
        image: NativeImage,
        definition: QueryDefinitionReplacementDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;
        let prepared =
            crate::table::mutation::query_creation::replacement::definition::build_recoverable(
                &image,
                &definition,
                budget,
                cancelled,
            )?;
        Ok(Self {
            definition,
            effect: Effect {
                before: image,
                after: prepared.after,
                native_id: prepared.native_id,
            },
            source: prepared.source,
        })
    }
}

impl<S> Parts<S> {
    pub(crate) fn into_parts(self) -> (QueryDefinitionReplacementDefinition, Effect, S) {
        (self.definition, self.effect, self.source)
    }
}

impl Effect {
    pub(crate) fn prepare_relational(
        image: NativeImage,
        definition: &QueryRelationalReplacementDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(Self, SourceFacts), QueryDefinitionReplacementError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;
        let prepared = crate::table::mutation::query_creation::replacement::relational::build(
            &image, definition, budget, cancelled,
        )?;
        Ok((
            Self {
                before: image,
                after: prepared.after,
                native_id: prepared.native_id,
            },
            prepared.source,
        ))
    }

    pub(crate) fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    pub(crate) fn after_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    pub(crate) fn after_shared_bytes(&self) -> bytes::Bytes {
        // NO_CLONE: Requalification and readonly publication independently retain
        // the same already paid immutable complete AFTER allocation.
        self.after.bytes.clone()
    }

    pub(crate) const fn native_query_id(&self) -> i32 {
        self.native_id
    }
}
