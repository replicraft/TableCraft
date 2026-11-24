//! Source-qualified local projection creation through the actual shared row owners.
pub(super) mod proof;

use super::SourcePolicy;
use super::{append, initialize, local_source, memo::Memo, record, source};
use crate::{
    NativeImage, NativeImageSource, NativeQueryStorageChange, QueryCreationError,
    SelectQueryCreationDefinition,
    header::check,
    queries::{creation::source_identity::QuerySourceIdentity, select::view::SelectView},
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

pub(crate) struct Built {
    pub after: NativeImage,
    pub native_id: i32,
    pub storage_change: NativeQueryStorageChange,
    pub source: QuerySourceIdentity,
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &SelectQueryCreationDefinition,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    check(budget, cancelled)?;
    let selected = capture_source(image, definition, budget, cancelled)?;
    if source::missing_queries(image, budget, cancelled)? {
        let initialized = initialize::build(image, definition.captured_at(), budget, cancelled)?;
        let mut built = build_existing(
            &initialized,
            definition,
            policy,
            selected,
            budget,
            cancelled,
        )?;
        let page = image.catalog().header().page_count();
        built.storage_change = NativeQueryStorageChange::Initialized {
            native_table_id: i32::try_from(page).map_err(|_| QueryCreationError::Source)?,
            definition_page: page,
        };
        return Ok(built);
    }
    build_existing(image, definition, policy, selected, budget, cancelled)
}

fn build_existing(
    image: &NativeImage,
    definition: &SelectQueryCreationDefinition,
    policy: SourcePolicy,
    selected: QuerySourceIdentity,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    let (after, native_id) = append_definition(
        image,
        definition.name(),
        definition.captured_at(),
        definition.declaration().into(),
        policy,
        budget,
        cancelled,
    )?;
    proof::verify(
        image, &after, native_id, definition, &selected, policy, budget, cancelled,
    )?;
    check(budget, cancelled)?;
    Ok(Built {
        after,
        native_id,
        storage_change: NativeQueryStorageChange::Existing,
        source: selected,
    })
}

pub(super) fn capture_source(
    image: &NativeImage,
    definition: &SelectQueryCreationDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<QuerySourceIdentity, QueryCreationError> {
    local_source::capture(
        image,
        definition.table(),
        local_source::ProjectionPolicy::StoredMetadata,
        definition
            .projections()
            .iter()
            .map(crate::NativeSelectQueryProjection::source),
        budget,
        cancelled,
    )
}

pub(super) fn append_definition(
    image: &NativeImage,
    name: &str,
    captured_at: LegacyDateTime,
    definition: SelectView<'_>,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(NativeImage, i32), QueryCreationError> {
    let source = source::capture_for_policy(
        image,
        name,
        crate::queries::creation::kind::QueryFamily::Select,
        policy,
        budget,
        cancelled,
    )?;
    let catalog = record::catalog(
        &source.storage.catalog,
        record::CatalogQuery {
            parent: source.storage.parent,
            native_id: source.native_id,
            name,
            captured_at,
            family: crate::queries::creation::kind::QueryFamily::Select,
        },
        budget,
        cancelled,
    )?;
    let mut memo = Memo::new(image, &source.storage.queries);
    let fragments = record::select::fragments(
        &source.storage.queries,
        source.native_id,
        definition,
        &mut memo,
        budget,
        cancelled,
    )?;
    let bytes = append::build(
        image,
        &source.storage,
        &catalog,
        &fragments,
        Some(&memo),
        budget,
        cancelled,
    )?;
    drop(memo);
    drop(catalog);
    drop(fragments);
    let owner = NativeImageSource::from_vec(bytes, budget, cancelled)?;
    let after = NativeImage::capture_shared_retained(
        owner,
        image.catalog().catalog().scope(),
        budget,
        cancelled,
    )?;
    Ok((after, source.native_id))
}
