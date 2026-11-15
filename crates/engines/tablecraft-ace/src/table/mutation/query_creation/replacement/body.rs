//! Borrowed actual declaration dispatch for both existing replacement operations.
use super::super::{local_source, memo::Memo, proof::Expected, record, select, update};
use crate::{
    NativeImage, NativeSelectQueryDeclaration, NativeSelectQueryProjection,
    NativeUpdateQueryDeclaration, QueryCreationError, TableSchema,
    queries::creation::{kind::QueryFamily, source_identity::QuerySourceIdentity},
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

#[derive(Clone, Copy)]
pub(super) enum Body<'a> {
    Select(&'a NativeSelectQueryDeclaration),
    Update(&'a NativeUpdateQueryDeclaration),
}

impl<'a> Body<'a> {
    pub(super) fn name(self) -> &'a str {
        match self {
            Self::Select(body) => body.name(),
            Self::Update(body) => body.name(),
        }
    }

    pub(super) const fn captured_update(self) -> LegacyDateTime {
        match self {
            Self::Select(body) => body.captured_at(),
            Self::Update(body) => body.captured_at(),
        }
    }

    pub(super) const fn family(self) -> QueryFamily {
        match self {
            Self::Select(_) => QueryFamily::Select,
            Self::Update(_) => QueryFamily::Update,
        }
    }

    pub(super) fn fragment_count(self) -> Result<usize, QueryCreationError> {
        let count = match self {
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
    ) -> Result<QuerySourceIdentity, QueryCreationError> {
        match self {
            Self::Select(body) => local_source::capture(
                image,
                body.table(),
                local_source::ProjectionPolicy::StoredMetadata,
                body.projections()
                    .iter()
                    .map(NativeSelectQueryProjection::source),
                budget,
                cancelled,
            ),
            Self::Update(body) => update::capture_source(image, body, budget, cancelled),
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
            Self::Select(body) => {
                select::proof::expected_at(body, native_id, position, budget, cancelled)
            }
            Self::Update(body) => {
                update::proof::expected_at(body, native_id, position, budget, cancelled)
            }
        }
    }
}
