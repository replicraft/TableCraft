//! Move-only complete replacement effect, issued only by its real candidate.
use super::{NativeQueryDefinitionReplacementCandidate, QueryDefinitionReplacementDefinition};
use crate::{
    NativeImage, NativeQueryBodyReplacementCandidate,
    queries::creation::source_identity::QuerySourceIdentity,
};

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

impl NativeQueryBodyReplacementCandidate {
    pub(crate) fn into_body_replacement_parts(self) -> Parts<Option<QuerySourceIdentity>> {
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

impl<S> Parts<S> {
    pub(crate) fn into_parts(self) -> (QueryDefinitionReplacementDefinition, Effect, S) {
        (self.definition, self.effect, self.source)
    }
}

impl Effect {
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
