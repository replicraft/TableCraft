//! Move-only replacement effect, constructed only by its actual candidate owner.
use super::{NativeSelectQueryReplacementCandidate, SelectQueryReplacementDefinition};
use crate::{NativeImage, queries::creation::source_identity::QuerySourceIdentity};

pub(crate) struct NativeSelectQueryReplacementEffect {
    before: NativeImage,
    after: NativeImage,
    native_id: i32,
}

pub(crate) struct NativeSelectQueryReplacementParts {
    definition: SelectQueryReplacementDefinition,
    effect: NativeSelectQueryReplacementEffect,
    source: QuerySourceIdentity,
}

impl NativeSelectQueryReplacementCandidate {
    pub(crate) fn into_replacement_parts(self) -> NativeSelectQueryReplacementParts {
        let Self {
            before,
            after,
            definition,
            native_id,
            source,
        } = self;
        NativeSelectQueryReplacementParts {
            definition,
            effect: NativeSelectQueryReplacementEffect {
                before,
                after,
                native_id,
            },
            source,
        }
    }
}

impl NativeSelectQueryReplacementParts {
    pub(crate) fn into_parts(
        self,
    ) -> (
        SelectQueryReplacementDefinition,
        NativeSelectQueryReplacementEffect,
        QuerySourceIdentity,
    ) {
        (self.definition, self.effect, self.source)
    }
}

impl NativeSelectQueryReplacementEffect {
    pub(crate) fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    pub(crate) fn after_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    pub(crate) fn after_shared_bytes(&self) -> bytes::Bytes {
        // NO_CLONE: Requalification retains this already paid immutable AFTER after
        // dropping its former effect. Sharing Bytes copies no native payload.
        self.after.bytes.clone()
    }

    pub(crate) const fn native_query_id(&self) -> i32 {
        self.native_id
    }
}
