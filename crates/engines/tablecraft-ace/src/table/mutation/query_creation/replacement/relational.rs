//! All-body relational replacement shares actual row owners, repack and full proof.
use super::super::{local_source, memo::Memo, record, relational_select, source};
use super::{binding, body::Body, page, proof};
use crate::{
    NativeImage, NativeImageSource, NativeRelationalSelectDeclaration, QueryCreationError,
    QueryRelationalReplacementBody, QueryRelationalReplacementDefinition, TableSchema,
    queries::{creation::kind::QueryFamily, replacement::relational::source::SourceFacts},
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

#[derive(Clone, Copy)]
pub(super) enum Proposal<'a> {
    Ordinary(Body<'a>),
    RelationalSelect(&'a NativeRelationalSelectDeclaration),
}

impl<'a> Proposal<'a> {
    pub(super) fn borrowed(value: &'a QueryRelationalReplacementBody) -> Self {
        match value {
            QueryRelationalReplacementBody::Ordinary(value) => {
                Self::Ordinary(Body::borrowed(value))
            }
            QueryRelationalReplacementBody::RelationalSelect(value) => {
                Self::RelationalSelect(value)
            }
        }
    }

    pub(super) fn name(self) -> &'a str {
        match self {
            Self::Ordinary(value) => value.name(),
            Self::RelationalSelect(value) => value.name(),
        }
    }

    pub(super) const fn captured_update(self) -> LegacyDateTime {
        match self {
            Self::Ordinary(value) => value.captured_update(),
            Self::RelationalSelect(value) => value.captured_at(),
        }
    }

    pub(super) const fn family(self) -> QueryFamily {
        match self {
            Self::Ordinary(value) => value.family(),
            Self::RelationalSelect(_) => QueryFamily::Select,
        }
    }

    pub(super) fn fragment_count(self) -> Result<usize, QueryCreationError> {
        match self {
            Self::Ordinary(value) => value.fragment_count(),
            Self::RelationalSelect(value) => {
                value.fragment_count().ok_or(QueryCreationError::Definition)
            }
        }
    }

    pub(super) fn capture_source(
        self,
        image: &NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<SourceFacts, QueryCreationError> {
        match self {
            Self::Ordinary(value) => value
                .capture_source(image, budget, cancelled)
                .map(SourceFacts::from_ordinary),
            Self::RelationalSelect(value) => {
                relational_select::source::capture(image, value, budget, cancelled)
                    .map(SourceFacts::Relational)
            }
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
            Self::Ordinary(value) => value.fragments(schema, native_id, memo, budget, cancelled),
            Self::RelationalSelect(value) => {
                record::select::fragments(schema, native_id, value, memo, budget, cancelled)
            }
        }
    }
}

pub(crate) struct Built {
    pub after: NativeImage,
    pub native_id: i32,
    pub source: SourceFacts,
}

pub(crate) fn inspect(
    image: &NativeImage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    let storage = source::capture_normal_definitions(image, budget, cancelled)?;
    Ok(binding::capture_relational(image, &storage, name, budget, cancelled)?.native_id)
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &QueryRelationalReplacementDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    let body = Proposal::borrowed(definition.body());
    let storage = source::capture_normal_definitions(image, budget, cancelled)?;
    let target = binding::capture_relational(image, &storage, body.name(), budget, cancelled)?;
    let selected = body.capture_source(image, budget, cancelled)?;
    let mut memo = Memo::new(image, &storage.queries);
    let fragments = body.fragments(
        &storage.queries,
        target.native_id,
        &mut memo,
        budget,
        cancelled,
    )?;
    let bytes = page::build(
        image,
        &storage,
        &target,
        page::CatalogUpdate {
            captured_at: body.captured_update(),
            family: Some(body.family()),
        },
        page::Payloads {
            fragments: &fragments,
            memo: &memo,
        },
        budget,
        cancelled,
    )?;
    drop(memo);
    drop(fragments);
    let owner = NativeImageSource::from_vec(bytes, budget, cancelled)?;
    let after = NativeImage::capture_shared_retained(
        owner,
        image.catalog().catalog().scope(),
        budget,
        cancelled,
    )?;
    proof::verify_relational(image, &after, body, &selected, budget, cancelled)?;
    Ok(Built {
        after,
        native_id: target.native_id,
        source: selected,
    })
}

pub(super) fn equal_sources(
    left: &SourceFacts,
    right: &SourceFacts,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    match (left, right) {
        (SourceFacts::SourceFree, SourceFacts::SourceFree) => Ok(()),
        (SourceFacts::Single(left), SourceFacts::Single(right)) => {
            local_source::equal(left, right, budget, cancelled)
        }
        (SourceFacts::Relational(left), SourceFacts::Relational(right)) => {
            relational_select::source::equal(left, right, budget, cancelled)
        }
        _ => Err(QueryCreationError::Preservation),
    }
}
