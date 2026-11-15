//! Source-qualified local projection creation through the actual shared row owners.
mod binding;
mod proof;

use super::{append, initialize, record, source};
use crate::{
    LocalSelectQueryCreationDefinition, NativeImage, NativeImageSource, NativeQueryStorageChange,
    QueryCreationError, header::check, queries::creation::local_select::LocalSelectSourceIdentity,
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) struct Built {
    pub after: NativeImage,
    pub native_id: i32,
    pub storage_change: NativeQueryStorageChange,
    pub source: LocalSelectSourceIdentity,
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &LocalSelectQueryCreationDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    check(budget, cancelled)?;
    let selected = binding::capture(image, definition, budget, cancelled)?;
    if source::missing_queries(image, budget, cancelled)? {
        let initialized = initialize::build(image, definition.captured_at(), budget, cancelled)?;
        let mut built = build_existing(&initialized, definition, selected, budget, cancelled)?;
        let page = image.catalog().header().page_count();
        built.storage_change = NativeQueryStorageChange::Initialized {
            native_table_id: i32::try_from(page).map_err(|_| QueryCreationError::Source)?,
            definition_page: page,
        };
        return Ok(built);
    }
    build_existing(image, definition, selected, budget, cancelled)
}

fn build_existing(
    image: &NativeImage,
    definition: &LocalSelectQueryCreationDefinition,
    selected: LocalSelectSourceIdentity,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    let source = source::capture(image, definition.name(), budget, cancelled)?;
    let catalog = record::catalog(
        &source.storage.catalog,
        source.storage.parent,
        source.native_id,
        definition.name(),
        definition.captured_at(),
        budget,
        cancelled,
    )?;
    let fragments = record::local_fragments(
        &source.storage.queries,
        source.native_id,
        definition,
        budget,
        cancelled,
    )?;
    let bytes = append::build(
        image,
        &source.storage,
        &catalog,
        &fragments,
        budget,
        cancelled,
    )?;
    drop(catalog);
    drop(fragments);
    let owner = NativeImageSource::from_vec(bytes, budget, cancelled)?;
    let after = NativeImage::capture_shared_retained(
        owner,
        image.catalog().catalog().scope(),
        budget,
        cancelled,
    )?;
    proof::verify(
        image,
        &after,
        source.native_id,
        definition,
        &selected,
        budget,
        cancelled,
    )?;
    check(budget, cancelled)?;
    Ok(Built {
        after,
        native_id: source.native_id,
        storage_change: NativeQueryStorageChange::Existing,
        source: selected,
    })
}
