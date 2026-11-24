//! Move-only names and independently proved QueryDef images.
pub(crate) mod relational_select;
use super::delete::DeleteQueryCreationDefinition;
use super::local_select::LocalSelectQueryCreationDefinition;
use super::select::SelectQueryCreationDefinition;
use super::source_identity::QuerySourceIdentity;
use super::update::UpdateQueryCreationDefinition;
use super::{NativeQueryStorageChange, QueryCreationDefinition};
use crate::{
    FileFormat, NativeImage, QueryCreationError,
    header::check,
    table::mutation::query_creation::{self, SourcePolicy},
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) struct NativeQueryCreationParts {
    pub(crate) definition: QueryCreationDefinition,
    pub(crate) effect: NativeQueryCreationEffect,
}

enum Family {
    Constant,
    LocalSelect,
    Select,
    RelationalSelect,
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

    pub(crate) const fn is_relational_select(&self) -> bool {
        matches!(self.family, Family::RelationalSelect)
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

impl NativeQueryCreationParts {
    pub(crate) fn prepare(
        image: NativeImage,
        definition: QueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;
        let header = image.catalog().header();
        if header.format() != FileFormat::Ace2016
            || header.subversion() != 0
            || header.encoded_pages()
        {
            return Err(QueryCreationError::Source);
        }

        let built = query_creation::build(
            &image,
            &definition,
            SourcePolicy::NormalDefinitions,
            budget,
            cancelled,
        )?;
        check(budget, cancelled)?;

        Ok(Self {
            definition,
            effect: NativeQueryCreationEffect {
                family: Family::Constant,
                before: image,
                after: built.after,
                native_id: built.native_id,
                storage_change: built.storage_change,
            },
        })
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

impl NativeLocalSelectQueryCreationParts {
    pub(crate) fn prepare(
        image: NativeImage,
        definition: LocalSelectQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;

        let built = query_creation::local_select::build(
            &image,
            &definition,
            SourcePolicy::NormalDefinitions,
            budget,
            cancelled,
        )?;

        Ok(Self {
            definition,
            source: built.source,
            effect: NativeQueryCreationEffect {
                family: Family::LocalSelect,
                before: image,
                after: built.after,
                native_id: built.native_id,
                storage_change: built.storage_change,
            },
        })
    }
}

/// Actual normal native construction assembles these move-only SELECT parts.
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

impl NativeSelectQueryCreationParts {
    pub(crate) fn prepare(
        image: NativeImage,
        definition: SelectQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;

        let built = query_creation::select::build(
            &image,
            &definition,
            SourcePolicy::NormalDefinitions,
            budget,
            cancelled,
        )?;

        Ok(Self {
            definition,
            source: built.source,
            effect: NativeQueryCreationEffect {
                family: Family::Select,
                before: image,
                after: built.after,
                native_id: built.native_id,
                storage_change: built.storage_change,
            },
        })
    }
}

/// Actual normal native construction assembles this nominal UPDATE owner.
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

impl NativeUpdateQueryCreationParts {
    pub(crate) fn prepare(
        image: NativeImage,
        definition: UpdateQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;

        let built = query_creation::update::build(
            &image,
            &definition,
            SourcePolicy::NormalDefinitions,
            budget,
            cancelled,
        )?;

        Ok(Self {
            definition,
            source: built.source,
            effect: NativeQueryCreationEffect {
                family: Family::Update,
                before: image,
                after: built.after,
                native_id: built.native_id,
                storage_change: built.storage_change,
            },
        })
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

impl NativeDeleteQueryCreationParts {
    pub(crate) fn prepare(
        image: NativeImage,
        definition: DeleteQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;

        let built = query_creation::delete::build(
            &image,
            &definition,
            SourcePolicy::NormalDefinitions,
            budget,
            cancelled,
        )?;

        Ok(Self {
            definition,
            source: built.source,
            effect: NativeQueryCreationEffect {
                family: Family::Delete,
                before: image,
                after: built.after,
                native_id: built.native_id,
                storage_change: built.storage_change,
            },
        })
    }
}
