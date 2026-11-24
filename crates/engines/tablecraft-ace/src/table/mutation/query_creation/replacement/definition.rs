//! Shared replacement preparation beneath explicit native source policies.
use super::super::{memo::Memo, source};
use super::{Built, binding, body::Body, page, proof};
use crate::{
    NativeImage, NativeImageSource, QueryCreationError, QueryDefinitionReplacementBody,
    QueryDefinitionReplacementDefinition, queries::creation::kind::QueryFamily,
};
use tablecraft_core::limits::ResourceBudget;

fn body(definition: &QueryDefinitionReplacementDefinition) -> Body<'_> {
    match definition.body() {
        QueryDefinitionReplacementBody::Constant(value) => Body::Constant(value),
        QueryDefinitionReplacementBody::Delete(value) => Body::Delete(value),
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

pub(crate) struct Prepared {
    pub after: NativeImage,
    pub native_id: i32,
    pub source: Option<crate::queries::creation::source_identity::QuerySourceIdentity>,
}

#[derive(Clone, Copy)]
enum Profile {
    Legacy,
    Complete,
    Preserved,
    Recoverable,
}

pub(crate) fn inspect_complete(
    image: &NativeImage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    let storage = source::capture_after_for_family(image, QueryFamily::Delete, budget, cancelled)?;
    Ok(binding::capture_complete(image, &storage, name, budget, cancelled)?.native_id)
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &QueryDefinitionReplacementDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    if !matches!(
        definition.body(),
        QueryDefinitionReplacementBody::Select(_) | QueryDefinitionReplacementBody::Update(_)
    ) {
        return Err(QueryCreationError::Definition);
    }
    let prepared = build_body(image, definition, Profile::Legacy, budget, cancelled)?;
    Ok(Built {
        after: prepared.after,
        native_id: prepared.native_id,
        source: prepared.source.ok_or(QueryCreationError::Preservation)?,
    })
}

pub(crate) fn build_complete(
    image: &NativeImage,
    definition: &QueryDefinitionReplacementDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Prepared, QueryCreationError> {
    build_body(image, definition, Profile::Complete, budget, cancelled)
}

pub(crate) fn inspect_preserved(
    image: &NativeImage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    let storage = source::capture_preserved(image, budget, cancelled)?;
    Ok(binding::capture_complete(image, &storage, name, budget, cancelled)?.native_id)
}

pub(crate) fn build_preserved(
    image: &NativeImage,
    definition: &QueryDefinitionReplacementDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Prepared, QueryCreationError> {
    build_body(image, definition, Profile::Preserved, budget, cancelled)
}

pub(crate) fn inspect_recoverable(
    image: &NativeImage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, QueryCreationError> {
    let storage = source::capture_normal_definitions(image, budget, cancelled)?;
    Ok(binding::capture_complete(image, &storage, name, budget, cancelled)?.native_id)
}

pub(crate) fn build_recoverable(
    image: &NativeImage,
    definition: &QueryDefinitionReplacementDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Prepared, QueryCreationError> {
    build_body(image, definition, Profile::Recoverable, budget, cancelled)
}

fn target(
    image: &NativeImage,
    storage: &source::CheckedStorage,
    name: &str,
    profile: Profile,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<binding::Target, QueryCreationError> {
    match profile {
        Profile::Legacy => binding::capture_definition(image, storage, name, budget, cancelled),
        Profile::Complete | Profile::Preserved | Profile::Recoverable => {
            binding::capture_complete(image, storage, name, budget, cancelled)
        }
    }
}

fn capture_storage(
    image: &NativeImage,
    profile: Profile,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<source::CheckedStorage, QueryCreationError> {
    match profile {
        Profile::Legacy => {
            source::capture_after_for_family(image, QueryFamily::Update, budget, cancelled)
        }
        Profile::Complete => {
            source::capture_after_for_family(image, QueryFamily::Delete, budget, cancelled)
        }
        Profile::Preserved => source::capture_preserved(image, budget, cancelled),
        Profile::Recoverable => source::capture_normal_definitions(image, budget, cancelled),
    }
}

fn build_body(
    image: &NativeImage,
    definition: &QueryDefinitionReplacementDefinition,
    profile: Profile,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Prepared, QueryCreationError> {
    let storage = capture_storage(image, profile, budget, cancelled)?;
    let original = target(
        image,
        &storage,
        definition.name(),
        profile,
        budget,
        cancelled,
    )?;
    let body = body(definition);
    let selected = body.capture_source(image, budget, cancelled)?;
    let mut memo = Memo::new(image, &storage.queries);
    let fragments = body.fragments(
        &storage.queries,
        original.native_id,
        &mut memo,
        budget,
        cancelled,
    )?;
    let bytes = page::build(
        image,
        &storage,
        &original,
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
    match profile {
        Profile::Legacy => proof::verify_definition(
            image,
            &after,
            body,
            selected.as_ref().ok_or(QueryCreationError::Preservation)?,
            budget,
            cancelled,
        )?,
        Profile::Complete => {
            proof::verify_complete(image, &after, body, selected.as_ref(), budget, cancelled)?
        }
        Profile::Preserved => {
            proof::verify_preserved(image, &after, body, selected.as_ref(), budget, cancelled)?
        }
        Profile::Recoverable => {
            proof::verify_recoverable(image, &after, body, selected.as_ref(), budget, cancelled)?
        }
    }
    let fresh = capture_storage(&after, profile, budget, cancelled)?;
    let final_target = target(
        &after,
        &fresh,
        definition.name(),
        profile,
        budget,
        cancelled,
    )?;
    if fresh.cohort != storage.cohort
        || final_target.native_id != original.native_id
        || final_target.family != body.family()
    {
        return Err(QueryCreationError::Preservation);
    }
    Ok(Prepared {
        after,
        native_id: original.native_id,
        source: selected,
    })
}
