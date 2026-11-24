//! UPDATE metadata append through actual source, record and Memo ownership.
pub(super) mod proof;

use super::SourcePolicy;
use super::{append, initialize, local_source, memo::Memo, record, source};
use crate::{
    NativeImage, NativeImageSource, NativeLocalSelectProjection, NativeQueryStorageChange,
    NativeUpdateQueryDeclaration, QueryCreationError, UpdateQueryCreationDefinition,
    header::check,
    queries::creation::{kind::QueryFamily, source_identity::QuerySourceIdentity},
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) struct Built {
    pub after: NativeImage,
    pub native_id: i32,
    pub storage_change: NativeQueryStorageChange,
    pub source: QuerySourceIdentity,
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &UpdateQueryCreationDefinition,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    check(budget, cancelled)?;
    let selected = capture_source(image, definition.declaration(), budget, cancelled)?;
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
    definition: &UpdateQueryCreationDefinition,
    policy: SourcePolicy,
    selected: QuerySourceIdentity,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    let source = source::capture_for_policy(
        image,
        definition.name(),
        QueryFamily::Update,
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
            family: QueryFamily::Update,
        },
        budget,
        cancelled,
    )?;
    let mut memo = Memo::new(image, &source.storage.queries);
    let fragments = record::update::fragments(
        &source.storage.queries,
        source.native_id,
        definition.declaration(),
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
    proof::verify(
        image,
        &after,
        source.native_id,
        definition,
        &selected,
        policy,
        budget,
        cancelled,
    )?;
    Ok(Built {
        after,
        native_id: source.native_id,
        storage_change: NativeQueryStorageChange::Existing,
        source: selected,
    })
}

pub(super) fn capture_source(
    image: &NativeImage,
    definition: &NativeUpdateQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<QuerySourceIdentity, QueryCreationError> {
    // UPDATE has no SELECT projection membership. The real shared source owner
    // qualifies the declared table; assignment Name2 remains inert field syntax.
    local_source::capture(
        image,
        definition.table(),
        local_source::ProjectionPolicy::StoredMetadata,
        std::iter::empty::<Option<&NativeLocalSelectProjection>>(),
        budget,
        cancelled,
    )
}
