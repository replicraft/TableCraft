//! Fresh complete membership checks and exact non-index protected complement.
mod indexes;

use super::super::{append, proof as rows, source::template};
use crate::{
    NativeImage, QueryAttribute, QueryCreationDefinition, QueryCreationError,
    format::{
        allocation::{MapRole, RepresentedMap},
        bytes::u32_at,
        data_append::Page,
        layout::{RECORD_COUNT_OFFSET, TABLE_FREE_MAP_OFFSET},
        page::PAGE_BYTES,
        reader::Reader,
        row::slot_offset,
    },
    header::check,
    read_saved_query_definition,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const ATTRIBUTES: [QueryAttribute; 5] = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Column,
    QueryAttribute::End,
];

pub(super) fn verify(
    before: &NativeImage,
    after: &NativeImage,
    definition: &QueryCreationDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let original = template::capture(before, definition.name(), budget, cancelled)?;
    let old = original.storage();
    // This runs complete retained index traversal against freshly read table
    // records: exact encoded keys, unique live ROW roots and full cardinality.
    // No insertion plan, patch list or producer key population enters the proof.
    let fresh = template::capture_after(after, budget, cancelled)?;
    let old_catalog = old.catalog().schema();
    let new_catalog = fresh.catalog().schema();
    let old_queries = old.queries().schema();
    let new_queries = fresh.queries().schema();
    let allocated = old.query_page().is_none();
    let query_page = old
        .query_page()
        .unwrap_or(before.catalog().header().page_count());
    let expected_pages = before
        .catalog()
        .header()
        .page_count()
        .checked_add(u32::from(allocated))
        .ok_or(QueryCreationError::Preservation)?;
    if after.catalog().header().page_count() != expected_pages
        || old.parent() != fresh.parent()
        || old.catalog_page() != fresh.catalog_page()
        || fresh.query_page() != Some(query_page)
        || old_catalog.definition_page() != new_catalog.definition_page()
        || old_queries.definition_page() != new_queries.definition_page()
        || old_catalog.declared_rows().checked_add(1) != Some(new_catalog.declared_rows())
        || old_queries.declared_rows().checked_add(5) != Some(new_queries.declared_rows())
    {
        return Err(QueryCreationError::Preservation);
    }
    let allocation = old.plan_allocation(expected_pages, budget, cancelled)?;
    allocation
        .verify_after(after.as_bytes(), budget, cancelled)
        .map_err(template::allocation_error)?;
    let maps = if allocated {
        Some(verify_maps(
            before, after, old, query_page, budget, cancelled,
        )?)
    } else {
        None
    };
    let old_catalog_page = rows::capture(
        before,
        old.catalog_page(),
        old_catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let new_catalog_page = rows::capture(
        after,
        fresh.catalog_page(),
        new_catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let old_query_page = old
        .query_page()
        .map(|number| {
            rows::capture(
                before,
                number,
                old_queries.definition_page(),
                budget,
                cancelled,
            )
        })
        .transpose()?;
    let new_query_page = rows::capture(
        after,
        query_page,
        new_queries.definition_page(),
        budget,
        cancelled,
    )?;
    let query_count = old_query_page.as_ref().map_or(0, |page| page.count);
    if new_catalog_page.count != old_catalog_page.count + 1
        || new_query_page.count != query_count + ATTRIBUTES.len()
    {
        return Err(QueryCreationError::Preservation);
    }
    preserve_rows(
        before,
        after,
        old.catalog_page(),
        &old_catalog_page,
        &new_catalog_page,
        budget,
        cancelled,
    )?;
    if let Some(page) = &old_query_page {
        preserve_rows(
            before,
            after,
            query_page,
            page,
            &new_query_page,
            budget,
            cancelled,
        )?;
    }
    rows::verify_record(
        after,
        new_catalog,
        rows::record(
            after,
            fresh.catalog_page(),
            &new_catalog_page.records[old_catalog_page.count],
        )?,
        rows::Expected::QueryCatalog {
            family: crate::queries::creation::kind::QueryFamily::Select,
            parent: old.parent(),
            native_id: original.native_id(),
            name: definition.name(),
            captured_at: definition.captured_at(),
        },
        None,
        budget,
        cancelled,
    )?;
    for (ordinal, attribute) in ATTRIBUTES.into_iter().enumerate() {
        rows::verify_record(
            after,
            new_queries,
            rows::record(
                after,
                query_page,
                &new_query_page.records[query_count + ordinal],
            )?,
            rows::Expected::ConstantFragment {
                native_id: original.native_id(),
                definition: definition.declaration(),
                attribute,
            },
            None,
            budget,
            cancelled,
        )?;
    }
    if allocated {
        verify_new_page(
            after,
            query_page,
            &new_query_page,
            new_queries.definition_page(),
            budget,
            cancelled,
        )?;
    }
    let roots = indexes::verify(old, &fresh, budget, cancelled)?;
    let actual = read_saved_query_definition(
        &mut after.reader(),
        after.catalog().catalog().scope(),
        definition.name(),
        budget,
        cancelled,
    )?;
    budget.charge(
        Resource::Steps,
        actual
            .object()
            .name()
            .as_str()
            .len()
            .max(definition.name().len()) as u64,
    )?;
    if actual.object().name().as_str() != definition.name()
        || actual.origin().native_id() != original.native_id()
        || actual.origin().parent_id() != old.parent()
        || actual.origin().type_code() != 5
        || actual.origin().flags() != 0
        || actual.origin().page() != fresh.catalog_page()
        || usize::from(actual.origin().slot()) != old_catalog_page.count
        || actual.rows().len() != ATTRIBUTES.len()
    {
        return Err(QueryCreationError::Preservation);
    }
    let catalog_count = old_catalog.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    let query_count_at = old_queries.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    for (at, (&left, &right)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate() {
        check(budget, cancelled)?;
        budget.charge(
            Resource::Steps,
            1 + roots.len() as u64 + allocation.allowed_before_ranges().len() as u64,
        )?;
        if left == right {
            continue;
        }
        let page = at / PAGE_BYTES;
        let offset = at % PAGE_BYTES;
        let allowed = (catalog_count..catalog_count + size_of::<u32>()).contains(&at)
            || (query_count_at..query_count_at + size_of::<u32>()).contains(&at)
            || page == old.catalog_page() as usize
                && rows::append_scope(offset, &old_catalog_page, &new_catalog_page)
            || old_query_page.as_ref().is_some_and(|old| {
                page == query_page as usize && rows::append_scope(offset, old, &new_query_page)
            })
            || maps.as_ref().is_some_and(|maps| maps.contains(&at))
            || allocation
                .allowed_before_ranges()
                .iter()
                .any(|range| range.contains(&at))
            || roots.iter().any(|root| root.allows(at));
        if !allowed {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}

fn preserve_rows(
    before: &NativeImage,
    after: &NativeImage,
    number: u32,
    old: &Page,
    fresh: &Page,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    budget.charge(Resource::Steps, old.count as u64)?;
    if fresh.records.get(..old.count) != Some(old.records.as_slice()) {
        return Err(QueryCreationError::Preservation);
    }
    for range in &old.records {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, range.len() as u64)?;
        if rows::record(before, number, range)? != rows::record(after, number, range)? {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}

fn verify_maps(
    before: &NativeImage,
    after: &NativeImage,
    storage: &template::Storage<'_>,
    number: u32,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<[usize; 2], QueryCreationError> {
    let schema = storage.queries().schema();
    let definition = append::page(before.as_bytes(), schema.definition_page())?;
    let references = [
        (schema.layout.usage, MapRole::Owned),
        (
            u32_at(definition, TABLE_FREE_MAP_OFFSET)?,
            MapRole::TableFreeSpace,
        ),
    ];
    let mut input = before.reader();
    let mut reader = Reader {
        source: &mut input,
        header: before.catalog().header(),
        budget,
        cancelled,
        reads: 0,
    };
    let mut offsets = [0; 2];
    for (ordinal, (reference, role)) in references.into_iter().enumerate() {
        let map = RepresentedMap::read(&mut reader, reference, role)?;
        let cell = map.future_cell(&mut reader, number)?;
        if cell.before & cell.mask != 0
            || after.as_bytes().get(cell.offset) != Some(&(cell.before | cell.mask))
        {
            return Err(QueryCreationError::Preservation);
        }
        offsets[ordinal] = cell.offset;
    }
    if offsets[0] == offsets[1] {
        return Err(QueryCreationError::Preservation);
    }
    Ok(offsets)
}

fn verify_new_page(
    image: &NativeImage,
    number: u32,
    page: &Page,
    owner: u32,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let bytes = append::page(image.as_bytes(), number)?;
    // capture proves exact directory/free space and all record spans; requested
    // rows were independently checked above. New header/slack has no other data.
    for (at, &byte) in bytes.iter().enumerate() {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        let expected = match at {
            0 | 1 => Some(1),
            4..8 => Some(owner.to_le_bytes()[at - 4]),
            _ => None,
        };
        if let Some(expected) = expected {
            if byte != expected {
                return Err(QueryCreationError::Preservation);
            }
        } else if !((2..4).contains(&at)
            || (12..slot_offset(page.count)).contains(&at)
            || (page.start..PAGE_BYTES).contains(&at))
            && byte != 0
        {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}
