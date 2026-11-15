//! Fresh source/field observations and exact local-row/protected-byte proof.
use super::binding;
use crate::{
    LocalSelectQueryCreationDefinition, NativeImage, QueryAttribute, QueryCreationError,
    format::{layout::RECORD_COUNT_OFFSET, page::PAGE_BYTES},
    header::check,
    queries::creation::local_select::LocalSelectSourceIdentity,
    table::mutation::query_creation::{
        proof::{self, Expected},
        source,
    },
};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(super) fn verify(
    before: &NativeImage,
    after: &NativeImage,
    native_id: i32,
    definition: &LocalSelectQueryCreationDefinition,
    selected: &LocalSelectSourceIdentity,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    let original = source::capture(before, definition.name(), budget, cancelled)?;
    let fresh = source::capture_after(after, budget, cancelled)?;
    let before_binding = binding::capture(before, definition, budget, cancelled)?;
    let after_binding = binding::capture(after, definition, budget, cancelled)?;
    binding::equal(selected, &before_binding, budget, cancelled)?;
    binding::equal(&before_binding, &after_binding, budget, cancelled)?;
    let old = &original.storage;
    let added = definition
        .projections()
        .len()
        .checked_add(5)
        .ok_or(QueryCreationError::Preservation)?;
    let native_added = u32::try_from(added).map_err(|_| QueryCreationError::Preservation)?;
    if original.native_id != native_id
        || before.as_bytes().len() != after.as_bytes().len()
        || fresh.parent != old.parent
        || fresh.catalog_page != old.catalog_page
        || fresh.query_page != old.query_page
        || fresh.catalog.definition_page() != old.catalog.definition_page()
        || fresh.queries.definition_page() != old.queries.definition_page()
        || old.catalog.declared_rows().checked_add(1) != Some(fresh.catalog.declared_rows())
        || old.queries.declared_rows().checked_add(native_added)
            != Some(fresh.queries.declared_rows())
    {
        return Err(QueryCreationError::Preservation);
    }

    let old_catalog = proof::capture(
        before,
        old.catalog_page,
        old.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let new_catalog = proof::capture(
        after,
        fresh.catalog_page,
        fresh.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let old_queries = proof::capture(
        before,
        old.query_page,
        old.queries.definition_page(),
        budget,
        cancelled,
    )?;
    let new_queries = proof::capture(
        after,
        fresh.query_page,
        fresh.queries.definition_page(),
        budget,
        cancelled,
    )?;
    budget.charge(
        Resource::Steps,
        (old_catalog.count + old_queries.count) as u64 * 2,
    )?;
    if new_catalog.count != old_catalog.count + 1
        || new_queries.count != old_queries.count + added
        || new_catalog.records[..old_catalog.count] != old_catalog.records
        || new_queries.records[..old_queries.count] != old_queries.records
    {
        return Err(QueryCreationError::Preservation);
    }

    proof::verify_record(
        after,
        &fresh.catalog,
        proof::record(
            after,
            fresh.catalog_page,
            &new_catalog.records[old_catalog.count],
        )?,
        Expected::QueryCatalog {
            parent: old.parent,
            native_id,
            name: definition.name(),
            captured_at: definition.captured_at(),
        },
        budget,
        cancelled,
    )?;
    for ordinal in 0..added {
        check(budget, cancelled)?;
        let expected = match ordinal {
            0 => Expected::SelectBoundary {
                native_id,
                attribute: QueryAttribute::Start,
            },
            1 => Expected::SelectBoundary {
                native_id,
                attribute: QueryAttribute::Type,
            },
            2 => Expected::SelectBoundary {
                native_id,
                attribute: QueryAttribute::Flags,
            },
            3 => Expected::LocalTable {
                native_id,
                table: definition.table(),
                alias: definition.source_alias(),
            },
            value if value == added - 1 => Expected::SelectBoundary {
                native_id,
                attribute: QueryAttribute::End,
            },
            value => {
                let position = value
                    .checked_sub(4)
                    .ok_or(QueryCreationError::Preservation)?;
                let field = definition
                    .projections()
                    .get(position)
                    .ok_or(QueryCreationError::Preservation)?;
                let ordinal = u32::try_from(position)
                    .ok()
                    .and_then(|value| value.checked_add(1))
                    .ok_or(QueryCreationError::Preservation)?;
                Expected::LocalColumn {
                    native_id,
                    field,
                    ordinal,
                }
            }
        };
        proof::verify_record(
            after,
            &fresh.queries,
            proof::record(
                after,
                fresh.query_page,
                &new_queries.records[old_queries.count + ordinal],
            )?,
            expected,
            budget,
            cancelled,
        )?;
    }

    let actual = crate::read_saved_query_definition(
        &mut after.reader(),
        after.catalog().catalog().scope(),
        definition.name(),
        budget,
        cancelled,
    )?;
    budget.charge(
        Resource::Steps,
        definition
            .name()
            .len()
            .max(actual.object().name().as_str().len()) as u64
            + 1,
    )?;
    if actual.object().name().as_str() != definition.name()
        || actual.origin().native_id() != native_id
        || actual.origin().type_code() != 5
        || actual.origin().flags() != 0
        || actual.origin().parent_id() != old.parent
        || actual.origin().page() != fresh.catalog_page
        || usize::from(actual.origin().slot()) != old_catalog.count
        || actual.rows().len() != added
    {
        return Err(QueryCreationError::Preservation);
    }

    let catalog_count = old.catalog.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    let query_count = old.queries.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    for (at, (&left, &right)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate() {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        if left == right {
            continue;
        }
        let count = (catalog_count..catalog_count + size_of::<u32>()).contains(&at)
            || (query_count..query_count + size_of::<u32>()).contains(&at);
        let page = at / PAGE_BYTES;
        let offset = at % PAGE_BYTES;
        let append = page == old.catalog_page as usize
            && proof::append_scope(offset, &old_catalog, &new_catalog)
            || page == old.query_page as usize
                && proof::append_scope(offset, &old_queries, &new_queries);
        if !count && !append {
            return Err(QueryCreationError::Preservation);
        }
    }
    check(budget, cancelled)?;
    Ok(())
}
