//! Complete existing body replacement over the explicit two-family source cohort.
use super::super::{memo::Memo, source};
use super::{Built, binding, body::Body, page, proof};
use crate::{
    NativeImage, NativeImageSource, QueryCreationError, QueryDefinitionReplacementBody,
    QueryDefinitionReplacementDefinition, queries::creation::kind::QueryFamily,
};
use tablecraft_core::limits::ResourceBudget;

fn body(definition: &QueryDefinitionReplacementDefinition) -> Body<'_> {
    match definition.body() {
        QueryDefinitionReplacementBody::Select(value) => Body::Select(value),
        QueryDefinitionReplacementBody::Update(value) => Body::Update(value),
    }
}

pub(crate) fn inspect_source(
    image: &NativeImage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    let storage = source::capture_after_for_family(image, QueryFamily::Update, budget, cancelled)?;
    let target = binding::capture_definition(image, &storage, name, budget, cancelled)?;
    Ok(target.native_id)
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &QueryDefinitionReplacementDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    // This cohort preserves both existing families regardless of the proposed
    // body. It does not broaden the legacy SELECT-only source constructor.
    let storage = source::capture_after_for_family(image, QueryFamily::Update, budget, cancelled)?;
    let target =
        binding::capture_definition(image, &storage, definition.name(), budget, cancelled)?;
    let body = body(definition);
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
            captured_at: definition.captured_update(),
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
    proof::verify_definition(image, &after, body, &selected, budget, cancelled)?;
    let fresh = source::capture_after_for_family(&after, QueryFamily::Update, budget, cancelled)?;
    let final_target =
        binding::capture_definition(&after, &fresh, definition.name(), budget, cancelled)?;
    if final_target.native_id != target.native_id || final_target.family != body.family() {
        return Err(QueryCreationError::Preservation);
    }
    Ok(Built {
        after,
        native_id: target.native_id,
        source: selected,
    })
}
