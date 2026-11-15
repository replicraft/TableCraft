//! Fresh target/source census, decoded role proof and complete literal complement.
use super::super::memo::proof::MemoProof;
use super::super::{
    append, local_source, proof::verify_record, select::proof::expected_at, source,
};
use super::binding;
use crate::{
    NativeImage, NativeSelectQueryProjection, QueryCreationError, SelectQueryReplacementDefinition,
    format::{
        data_append::Page,
        layout::RECORD_COUNT_OFFSET,
        page::PAGE_BYTES,
        row::{ROW_COUNT_OFFSET, SLOT_BYTES, slot_offset},
    },
    header::check,
    queries::creation::source_identity::QuerySourceIdentity,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const FREE_BYTES_OFFSET: usize = size_of::<u16>();

pub(super) fn verify(
    before: &NativeImage,
    after: &NativeImage,
    definition: &SelectQueryReplacementDefinition,
    submitted: &QuerySourceIdentity,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let old = source::capture_after(before, budget, cancelled)?;
    let new = source::capture_after(after, budget, cancelled)?;
    let original = binding::capture(before, &old, definition.name(), budget, cancelled)?;
    let final_target = binding::capture(after, &new, definition.name(), budget, cancelled)?;
    let declaration = definition.declaration();
    let mut memo = MemoProof::new(before, after, &old.queries);
    if old.parent != new.parent
        || old.catalog_page != new.catalog_page
        || old.query_page != new.query_page
        || old.catalog.definition_page() != new.catalog.definition_page()
        || old.queries.definition_page() != new.queries.definition_page()
        || old.catalog.declared_rows() != new.catalog.declared_rows()
        || original.native_id != final_target.native_id
        || original.catalog_slot != final_target.catalog_slot
        || Some(final_target.fragments) != declaration.fragment_count()
    {
        return Err(QueryCreationError::Preservation);
    }
    for image in [before, after] {
        let observed = local_source::capture(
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
        local_source::equal(submitted, &observed, budget, cancelled)?;
    }
    let old_page = append::page(before.as_bytes(), old.query_page)?;
    let new_page = append::page(after.as_bytes(), new.query_page)?;
    let old_frame = Page::capture(old_page, old.queries.definition_page(), budget, cancelled)?;
    let new_frame = Page::capture(new_page, new.queries.definition_page(), budget, cancelled)?;
    let count = old_frame
        .count
        .checked_sub(original.fragments)
        .and_then(|count| count.checked_add(final_target.fragments))
        .ok_or(QueryCreationError::Preservation)?;
    if new_frame.count != count || usize::try_from(new.queries.declared_rows()).ok() != Some(count)
    {
        return Err(QueryCreationError::Preservation);
    }
    let mut cursor = 0;
    let mut removed = 0;
    for range in &old_frame.records {
        check(budget, cancelled)?;
        let record = &old_page[range.start..range.end];
        if binding::object_id(&old.queries, record)? == original.native_id {
            if removed == 0 {
                for ordinal in 0..final_target.fragments {
                    check(budget, cancelled)?;
                    let fresh = new_frame
                        .records
                        .get(cursor)
                        .ok_or(QueryCreationError::Preservation)?;
                    verify_record(
                        after,
                        &new.queries,
                        &new_page[fresh.start..fresh.end],
                        expected_at(declaration, original.native_id, ordinal, budget, cancelled)?,
                        Some(&mut memo),
                        budget,
                        cancelled,
                    )?;
                    cursor += 1;
                }
            }
            removed += 1;
        } else {
            let fresh = new_frame
                .records
                .get(cursor)
                .ok_or(QueryCreationError::Preservation)?;
            budget.charge(Resource::Steps, record.len() as u64)?;
            if &new_page[fresh.start..fresh.end] != record {
                return Err(QueryCreationError::Preservation);
            }
            cursor += 1;
        }
    }
    if removed != original.fragments || cursor != count {
        return Err(QueryCreationError::Preservation);
    }
    // The independent framing parser checks count/free/directory boundaries.
    // Outside live output records, the recipe clears only abandoned directory
    // words/payload bytes and preserves the old free-area complement.
    let old_directory = slot_offset(old_frame.count);
    let new_directory = slot_offset(new_frame.count);
    let affected_directory = old_directory.max(new_directory);
    let affected_payload = old_frame.start.min(new_frame.start);
    for offset in 0..PAGE_BYTES {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        if (FREE_BYTES_OFFSET..FREE_BYTES_OFFSET + SLOT_BYTES).contains(&offset)
            || (ROW_COUNT_OFFSET..ROW_COUNT_OFFSET + SLOT_BYTES).contains(&offset)
            || (slot_offset(0)..new_directory).contains(&offset)
            || offset >= new_frame.start
        {
            continue;
        }
        let cleared =
            (slot_offset(0)..affected_directory).contains(&offset) || offset >= affected_payload;
        let expected = if cleared { 0 } else { old_page[offset] };
        if new_page[offset] != expected {
            return Err(QueryCreationError::Preservation);
        }
    }

    memo.finish(budget, cancelled)?;
    let old_catalog = append::page(before.as_bytes(), old.catalog_page)?;
    let catalog_frame = Page::capture(
        old_catalog,
        old.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let target_row = catalog_frame
        .records
        .get(original.catalog_slot)
        .ok_or(QueryCreationError::Preservation)?;
    let (date, mask, bit) = binding::update_span(
        &old.catalog,
        &old_catalog[target_row.start..target_row.end],
        budget,
    )?;
    let date_start = old.catalog_page as usize * PAGE_BYTES + target_row.start + date.start;
    let date_end = old.catalog_page as usize * PAGE_BYTES + target_row.start + date.end;
    let mask = old.catalog_page as usize * PAGE_BYTES + target_row.start + mask;
    let query_start = old.query_page as usize * PAGE_BYTES;
    let query_end = query_start + PAGE_BYTES;
    let count_start = old.queries.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    let count_end = count_start + size_of::<u32>();
    let date_bytes = definition.captured_update().to_bits().to_le_bytes();
    let count_bytes = u32::try_from(count)
        .map_err(|_| QueryCreationError::Preservation)?
        .to_le_bytes();
    for (offset, (&original, &actual)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate()
    {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        if (query_start..query_end).contains(&offset) {
            continue;
        }
        let expected = if (date_start..date_end).contains(&offset) {
            date_bytes[offset - date_start]
        } else if offset == mask {
            original | bit
        } else if (count_start..count_end).contains(&offset) {
            count_bytes[offset - count_start]
        } else {
            original
        };
        if actual != expected && !memo.allows(offset, budget, cancelled)? {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
