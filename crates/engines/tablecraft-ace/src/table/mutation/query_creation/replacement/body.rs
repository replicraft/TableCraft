//! Shared borrowed declarations beneath operation-specific replacement policies.
use super::super::{
    delete, local_source,
    memo::Memo,
    proof::{Expected, constant_at},
    record, select, update,
};
use crate::{
    NativeConstantQueryDeclaration, NativeDeleteQueryDeclaration, NativeImage,
    NativeSelectQueryDeclaration, NativeSelectQueryProjection, NativeUpdateQueryDeclaration,
    QueryCreationError, QueryDefinitionReplacementBody, TableSchema,
    queries::creation::{kind::QueryFamily, source_identity::QuerySourceIdentity},
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

#[derive(Clone, Copy)]
pub(super) enum Body<'a> {
    Constant(&'a NativeConstantQueryDeclaration),
    Delete(&'a NativeDeleteQueryDeclaration),
    Select(&'a NativeSelectQueryDeclaration),
    Update(&'a NativeUpdateQueryDeclaration),
}

impl<'a> Body<'a> {
    pub(super) fn borrowed(value: &'a QueryDefinitionReplacementBody) -> Self {
        match value {
            QueryDefinitionReplacementBody::Constant(value) => Self::Constant(value),
            QueryDefinitionReplacementBody::Delete(value) => Self::Delete(value),
            QueryDefinitionReplacementBody::Select(value) => Self::Select(value),
            QueryDefinitionReplacementBody::Update(value) => Self::Update(value),
        }
    }

    pub(super) fn name(self) -> &'a str {
        match self {
            Self::Constant(body) => body.name(),
            Self::Delete(body) => body.name(),
            Self::Select(body) => body.name(),
            Self::Update(body) => body.name(),
        }
    }

    pub(super) const fn captured_update(self) -> LegacyDateTime {
        match self {
            Self::Constant(body) => body.captured_at(),
            Self::Delete(body) => body.captured_at(),
            Self::Select(body) => body.captured_at(),
            Self::Update(body) => body.captured_at(),
        }
    }

    pub(super) const fn family(self) -> QueryFamily {
        match self {
            Self::Constant(_) | Self::Select(_) => QueryFamily::Select,
            Self::Delete(_) => QueryFamily::Delete,
            Self::Update(_) => QueryFamily::Update,
        }
    }

    pub(super) fn fragment_count(self) -> Result<usize, QueryCreationError> {
        let count = match self {
            Self::Constant(_) => Some(record::constant::FRAGMENT_COUNT),
            Self::Delete(body) => body.fragment_count(),
            Self::Select(body) => body.fragment_count(),
            Self::Update(body) => body.fragment_count(),
        };
        count.ok_or(QueryCreationError::Definition)
    }

    pub(super) fn capture_source(
        self,
        image: &NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Option<QuerySourceIdentity>, QueryCreationError> {
        match self {
            Self::Constant(_) => Ok(None),
            Self::Delete(body) => delete::capture_source(image, body, budget, cancelled).map(Some),
            Self::Select(body) => local_source::capture(
                image,
                body.table(),
                local_source::ProjectionPolicy::StoredMetadata,
                body.projections()
                    .iter()
                    .map(NativeSelectQueryProjection::source),
                budget,
                cancelled,
            )
            .map(Some),
            Self::Update(body) => update::capture_source(image, body, budget, cancelled).map(Some),
        }
    }

    pub(super) fn fragments(
        self,
        schema: &TableSchema,
        native_id: i32,
        memo: &mut Memo<'_>,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<Vec<u8>>, QueryCreationError> {
        match self {
            Self::Constant(body) => {
                record::constant::fragments(schema, native_id, body, budget, cancelled)
            }
            Self::Delete(body) => {
                record::delete::fragments(schema, native_id, body, memo, budget, cancelled)
            }
            Self::Select(body) => {
                record::select::fragments(schema, native_id, body, memo, budget, cancelled)
            }
            Self::Update(body) => {
                record::update::fragments(schema, native_id, body, memo, budget, cancelled)
            }
        }
    }

    pub(super) fn expected_at(
        self,
        native_id: i32,
        position: usize,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Expected<'a>, QueryCreationError> {
        match self {
            Self::Constant(body) => constant_at(body, native_id, position),
            Self::Delete(body) => {
                delete::proof::expected_at(body, native_id, position, budget, cancelled)
            }
            Self::Select(body) => {
                select::proof::expected_at(body, native_id, position, budget, cancelled)
            }
            Self::Update(body) => {
                update::proof::expected_at(body, native_id, position, budget, cancelled)
            }
        }
    }
}
