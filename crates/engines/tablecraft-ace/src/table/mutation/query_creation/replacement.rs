//! Closed existing-query replacement below complete system storage qualification.
mod binding;
mod body;
pub(crate) mod definition;
mod page;
mod proof;
pub(crate) mod relational;

use super::{local_source, memo::Memo, record, source};
use crate::{
    NativeImage, NativeImageSource, NativeSelectQueryProjection, QueryCreationError,
    SelectQueryReplacementDefinition, queries::creation::source_identity::QuerySourceIdentity,
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) struct Built {
    pub after: NativeImage,
    pub native_id: i32,
    pub source: QuerySourceIdentity,
}

/// Read-only eligibility fact. It retains no source certificate or mutation owner.
pub(crate) fn inspect_source(
    image: &NativeImage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    let storage = source::capture_after(image, budget, cancelled)?;
    let target = binding::capture(image, &storage, name, budget, cancelled)?;
    Ok(target.native_id)
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &SelectQueryReplacementDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    let storage = source::capture_after(image, budget, cancelled)?;
    let target = binding::capture(image, &storage, definition.name(), budget, cancelled)?;
    let declaration = definition.declaration();
    let selected = local_source::capture(
        image,
        declaration.table(),
        local_source::ProjectionPolicy::StoredMetadata,
        declaration
            .projections()
            .iter()
            .map(NativeSelectQueryProjection::source),
        budget,
        cancelled,
    )?;
    let mut memo = Memo::new(image, &storage.queries);
    let fragments = record::select::fragments(
        &storage.queries,
        target.native_id,
        declaration,
        &mut memo,
        budget,
        cancelled,
    )?;
    let bytes = page::build(
        image,
        &storage,
        &target,
        page::CatalogUpdate {
            captured_at: definition.captured_update(),
            family: None,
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
    proof::verify(image, &after, definition, &selected, budget, cancelled)?;
    // Re-read the final target rather than transferring producer placement facts.
    let fresh = source::capture_after(&after, budget, cancelled)?;
    let final_target = binding::capture(&after, &fresh, definition.name(), budget, cancelled)?;
    if final_target.native_id != target.native_id {
        return Err(QueryCreationError::Preservation);
    }
    Ok(Built {
        after,
        native_id: target.native_id,
        source: selected,
    })
}
