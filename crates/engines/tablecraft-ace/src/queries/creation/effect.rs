//! Move-only names and independently proved QueryDef images.
use super::delete::{DeleteQueryCreationDefinition, NativeDeleteQueryCreationCandidate};
use super::local_select::{
    LocalSelectQueryCreationDefinition, NativeLocalSelectQueryCreationCandidate,
};
use super::select::{NativeSelectQueryCreationCandidate, SelectQueryCreationDefinition};
use super::source_identity::QuerySourceIdentity;
use super::update::{NativeUpdateQueryCreationCandidate, UpdateQueryCreationDefinition};
use super::{NativeQueryCreationCandidate, NativeQueryStorageChange, QueryCreationDefinition};
use crate::NativeImage;

pub(crate) struct NativeQueryCreationParts {
    pub(crate) definition: QueryCreationDefinition,
    pub(crate) effect: NativeQueryCreationEffect,
}

enum Family {
    Constant,
    LocalSelect,
    Select,
    Update,
    Delete,
}

/// Only the qualified QueryDef constructor can produce this immutable effect.
pub(crate) struct NativeQueryCreationEffect {
    family: Family,
    before: NativeImage,
    after: NativeImage,
    native_id: i32,
    storage_change: NativeQueryStorageChange,
}

impl NativeQueryCreationEffect {
    pub(crate) const fn is_constant(&self) -> bool {
        matches!(self.family, Family::Constant)
    }

    pub(crate) const fn is_local_select(&self) -> bool {
        matches!(self.family, Family::LocalSelect)
    }

    pub(crate) const fn is_select(&self) -> bool {
        matches!(self.family, Family::Select)
    }

    pub(crate) const fn is_update(&self) -> bool {
        matches!(self.family, Family::Update)
    }

    pub(crate) fn is_delete(&self) -> bool {
        matches!(self.family, Family::Delete)
    }

    pub(crate) const fn storage_change(&self) -> NativeQueryStorageChange {
        self.storage_change
    }

    pub(crate) fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    pub(crate) fn after_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    pub(crate) fn after_shared_bytes(&self) -> bytes::Bytes {
        // NO_CLONE: Fresh requalification compares this immutable AFTER after
        // dropping the old effect; the paid shared Bytes handle copies no payload.
        self.after.bytes.clone()
    }

    pub(crate) const fn native_query_id(&self) -> i32 {
        self.native_id
    }
}

impl NativeQueryCreationCandidate {
    pub(crate) fn into_creation_parts(self) -> NativeQueryCreationParts {
        NativeQueryCreationParts {
            definition: self.definition,
            effect: NativeQueryCreationEffect {
                family: Family::Constant,
                before: self.before,
                after: self.after,
                native_id: self.native_id,
                storage_change: self.storage_change,
            },
        }
    }
}

pub(crate) struct NativeLocalSelectQueryCreationParts {
    definition: LocalSelectQueryCreationDefinition,
    effect: NativeQueryCreationEffect,
    source: QuerySourceIdentity,
}

impl NativeLocalSelectQueryCreationParts {
    pub(crate) fn into_parts(
        self,
    ) -> (
        LocalSelectQueryCreationDefinition,
        NativeQueryCreationEffect,
        QuerySourceIdentity,
    ) {
        (self.definition, self.effect, self.source)
    }
}

impl NativeLocalSelectQueryCreationCandidate {
    pub(crate) fn into_creation_parts(self) -> NativeLocalSelectQueryCreationParts {
        NativeLocalSelectQueryCreationParts {
            definition: self.definition,
            source: self.source,
            effect: NativeQueryCreationEffect {
                family: Family::LocalSelect,
                before: self.before,
                after: self.after,
                native_id: self.native_id,
                storage_change: self.storage_change,
            },
        }
    }
}

/// Only the native SELECT candidate can assemble these move-only parts.
pub(crate) struct NativeSelectQueryCreationParts {
    definition: SelectQueryCreationDefinition,
    effect: NativeQueryCreationEffect,
    source: QuerySourceIdentity,
}

impl NativeSelectQueryCreationParts {
    pub(crate) fn into_parts(
        self,
    ) -> (
        SelectQueryCreationDefinition,
        NativeQueryCreationEffect,
        QuerySourceIdentity,
    ) {
        (self.definition, self.effect, self.source)
    }
}

impl NativeSelectQueryCreationCandidate {
    pub(crate) fn into_creation_parts(self) -> NativeSelectQueryCreationParts {
        NativeSelectQueryCreationParts {
            definition: self.definition,
            source: self.source,
            effect: NativeQueryCreationEffect {
                family: Family::Select,
                before: self.before,
                after: self.after,
                native_id: self.native_id,
                storage_change: self.storage_change,
            },
        }
    }
}

/// Only the native UPDATE candidate can assemble this nominal move-only owner.
pub(crate) struct NativeUpdateQueryCreationParts {
    definition: UpdateQueryCreationDefinition,
    effect: NativeQueryCreationEffect,
    source: QuerySourceIdentity,
}

impl NativeUpdateQueryCreationParts {
    pub(crate) fn into_parts(
        self,
    ) -> (
        UpdateQueryCreationDefinition,
        NativeQueryCreationEffect,
        QuerySourceIdentity,
    ) {
        (self.definition, self.effect, self.source)
    }
}

impl NativeUpdateQueryCreationCandidate {
    pub(crate) fn into_creation_parts(self) -> NativeUpdateQueryCreationParts {
        NativeUpdateQueryCreationParts {
            definition: self.definition,
            source: self.source,
            effect: NativeQueryCreationEffect {
                family: Family::Update,
                before: self.before,
                after: self.after,
                native_id: self.native_id,
                storage_change: self.storage_change,
            },
        }
    }
}

pub(crate) struct NativeDeleteQueryCreationParts {
    definition: DeleteQueryCreationDefinition,
    effect: NativeQueryCreationEffect,
    source: QuerySourceIdentity,
}

impl NativeDeleteQueryCreationParts {
    pub(crate) fn into_parts(
        self,
    ) -> (
        DeleteQueryCreationDefinition,
        NativeQueryCreationEffect,
        QuerySourceIdentity,
    ) {
        (self.definition, self.effect, self.source)
    }
}

impl NativeDeleteQueryCreationCandidate {
    pub(crate) fn into_creation_parts(self) -> NativeDeleteQueryCreationParts {
        NativeDeleteQueryCreationParts {
            definition: self.definition,
            source: self.source,
            effect: NativeQueryCreationEffect {
                family: Family::Delete,
                before: self.before,
                after: self.after,
                native_id: self.native_id,
                storage_change: self.storage_change,
            },
        }
    }
}
