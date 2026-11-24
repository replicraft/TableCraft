//! Source-qualified new native query object; no ordinary system-row INSERT.
mod append;
pub(crate) mod delete;
mod indexed;
mod initialize;
pub(crate) mod local_select;
mod local_source;
mod memo;
mod proof;
mod record;
pub(crate) mod relational_select;
pub(crate) mod replacement;
pub(crate) mod select;
mod source;
pub(crate) mod update;

use crate::{
    NativeImage, NativeImageSource, NativeQueryStorageChange, QueryCreationDefinition,
    QueryCreationError, format::data_append::PageError, header::check,
    queries::creation::kind::QueryFamily,
};
use tablecraft_core::limits::ResourceBudget;

/// Existing fixed candidates and normal derived-source planning stay separate.
#[derive(Clone, Copy)]
pub(crate) enum SourcePolicy {
    /// Existing candidate source qualification for the emitted family.
    Fixed,
    /// Actual normal source cohort, independent of emitted family flags.
    NormalDefinitions,
}

pub(crate) struct Built {
    pub after: NativeImage,
    pub native_id: i32,
    pub storage_change: NativeQueryStorageChange,
}

impl From<PageError> for QueryCreationError {
    fn from(error: PageError) -> Self {
        match error {
            PageError::Inspect(error) => Self::Inspect(error),
            PageError::Source | PageError::Capacity => Self::Source,
        }
    }
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &QueryCreationDefinition,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    check(budget, cancelled)?;
    if source::template::selected(image, budget, cancelled)? {
        return indexed::build(image, definition, budget, cancelled);
    }
    if source::missing_queries(image, budget, cancelled)? {
        let initialized = initialize::build(image, definition.captured_at(), budget, cancelled)?;
        let mut built = build_existing(&initialized, definition, policy, budget, cancelled)?;
        let definition_page = image.catalog().header().page_count();
        built.storage_change = NativeQueryStorageChange::Initialized {
            native_table_id: i32::try_from(definition_page)
                .map_err(|_| QueryCreationError::Source)?,
            definition_page,
        };
        return Ok(built);
    }
    build_existing(image, definition, policy, budget, cancelled)
}

fn build_existing(
    image: &NativeImage,
    definition: &QueryCreationDefinition,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    let source = source::capture_for_policy(
        image,
        definition.name(),
        QueryFamily::Select,
        policy,
        budget,
        cancelled,
    )?;
    let catalog = record::catalog(
        &source.storage.catalog,
        record::CatalogQuery {
            parent: source.storage.parent,
            native_id: source.native_id,
            name: definition.name(),
            captured_at: definition.captured_at(),
            family: QueryFamily::Select,
        },
        budget,
        cancelled,
    )?;
    let fragments = record::constant::fragments(
        &source.storage.queries,
        source.native_id,
        definition.declaration(),
        budget,
        cancelled,
    )?;
    let bytes = append::build(
        image,
        &source.storage,
        &catalog,
        &fragments,
        None,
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
        image, &after, &source, definition, policy, budget, cancelled,
    )?;
    check(budget, cancelled)?;
    Ok(Built {
        after,
        native_id: source.native_id,
        storage_change: NativeQueryStorageChange::Existing,
    })
}
