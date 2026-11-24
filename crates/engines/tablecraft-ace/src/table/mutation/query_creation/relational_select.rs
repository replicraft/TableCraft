//! All-source relational creation reuses the existing SELECT physical append.
pub(super) mod source;
use super::{SourcePolicy, initialize, proof, select};
use crate::{
    NativeImage, NativeQueryStorageChange, QueryCreationError,
    RelationalSelectQueryCreationDefinition,
    header::check,
    queries::{creation::kind::QueryFamily, relational_select::source_identity::CapturedSources},
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) struct Built {
    pub after: NativeImage,
    pub native_id: i32,
    pub storage_change: NativeQueryStorageChange,
    pub source: CapturedSources,
}

pub(crate) fn build(
    image: &NativeImage,
    definition: &RelationalSelectQueryCreationDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    check(budget, cancelled)?;
    let selected = source::capture(image, definition.declaration(), budget, cancelled)?;
    if super::source::missing_queries(image, budget, cancelled)? {
        let initialized = initialize::build(
            image,
            definition.declaration().captured_at(),
            budget,
            cancelled,
        )?;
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
    definition: &RelationalSelectQueryCreationDefinition,
    selected: CapturedSources,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    let declaration = definition.declaration();
    let (after, native_id) = select::append_definition(
        image,
        declaration.name(),
        declaration.captured_at(),
        declaration.into(),
        SourcePolicy::NormalDefinitions,
        budget,
        cancelled,
    )?;
    let original = source::capture(image, declaration, budget, cancelled)?;
    let fresh = source::capture(&after, declaration, budget, cancelled)?;
    source::equal(&selected, &original, budget, cancelled)?;
    source::equal(&original, &fresh, budget, cancelled)?;
    proof::append::verify(
        image,
        &after,
        proof::append::QueryAppend {
            family: QueryFamily::Select,
            source_policy: SourcePolicy::NormalDefinitions,
            native_id,
            name: declaration.name(),
            captured_at: declaration.captured_at(),
            added: declaration
                .fragment_count()
                .ok_or(QueryCreationError::Definition)?,
        },
        |ordinal, budget, cancelled| {
            select::proof::expected_at(declaration, native_id, ordinal, budget, cancelled)
        },
        budget,
        cancelled,
    )?;
    check(budget, cancelled)?;
    Ok(Built {
        after,
        native_id,
        storage_change: NativeQueryStorageChange::Existing,
        source: selected,
    })
}
