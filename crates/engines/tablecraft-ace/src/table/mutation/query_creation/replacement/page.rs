//! Deterministic dense fragment replacement; no relocation or index fallback.
use super::super::{append, memo::Memo, source::CheckedStorage};
use super::{binding, binding::Target};
use crate::{
    InspectError, NativeImage, QueryCreationError,
    format::{
        data_append::Page,
        layout::RECORD_COUNT_OFFSET,
        page::PAGE_BYTES,
        row::{MAX_SLOTS, ROW_COUNT_OFFSET, SLOT_BYTES, slot_offset},
    },
    header::check,
    queries::creation::kind::QueryFamily,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};

const FREE_BYTES_OFFSET: usize = size_of::<u16>();

pub(super) struct CatalogUpdate {
    pub captured_at: LegacyDateTime,
    pub family: Option<QueryFamily>,
}

pub(super) struct Payloads<'a, 'image> {
    pub fragments: &'a [Vec<u8>],
    pub memo: &'a Memo<'image>,
}

pub(super) fn build(
    image: &NativeImage,
    storage: &CheckedStorage,
    target: &Target,
    update: CatalogUpdate,
    payloads: Payloads<'_, '_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    let Payloads { fragments, memo } = payloads;
    let old = append::page(image.as_bytes(), storage.query_page)?;
    let frame = Page::capture(old, storage.queries.definition_page(), budget, cancelled)?;
    let count = frame
        .count
        .checked_sub(target.fragments)
        .and_then(|count| count.checked_add(fragments.len()))
        .filter(|count| *count <= MAX_SLOTS)
        .ok_or(QueryCreationError::Source)?;
    budget.charge_allocation(count as u64, size_of::<&[u8]>() as u64)?;
    let mut records = Vec::new();
    records
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    let mut removed = 0;
    for range in &frame.records {
        check(budget, cancelled)?;
        let record = &old[range.start..range.end];
        if binding::object_id(&storage.queries, record)? == target.native_id {
            if removed == 0 {
                records.extend(fragments.iter().map(Vec::as_slice));
            }
            removed += 1;
        } else {
            records.push(record);
        }
    }
    if removed != target.fragments || records.len() != count {
        return Err(QueryCreationError::Preservation);
    }
    let payload = records.iter().try_fold(0_usize, |total, record| {
        check(budget, cancelled)?;
        total
            .checked_add(record.len())
            .ok_or(QueryCreationError::Source)
    })?;
    let start = PAGE_BYTES
        .checked_sub(payload)
        .ok_or(QueryCreationError::Source)?;
    let directory = slot_offset(count);
    if start < directory {
        return Err(QueryCreationError::Source);
    }

    budget.charge_allocation(memo.length() as u64, 1)?;
    budget.charge(Resource::Steps, image.as_bytes().len() as u64)?;
    let mut after = Vec::new();
    after
        .try_reserve_exact(memo.length())
        .map_err(|_| InspectError::Allocation)?;
    after.extend_from_slice(image.as_bytes());
    after.resize(memo.length(), 0);
    memo.apply(&mut after, budget, cancelled)?;
    let page = append::page_mut(&mut after, storage.query_page)?;
    page[slot_offset(0)..slot_offset(count.max(frame.count))].fill(0);
    page[start.min(frame.start)..].fill(0);
    page[FREE_BYTES_OFFSET..FREE_BYTES_OFFSET + SLOT_BYTES].copy_from_slice(
        &u16::try_from(start - directory)
            .map_err(|_| QueryCreationError::Source)?
            .to_le_bytes(),
    );
    page[ROW_COUNT_OFFSET..ROW_COUNT_OFFSET + SLOT_BYTES].copy_from_slice(
        &u16::try_from(count)
            .map_err(|_| QueryCreationError::Source)?
            .to_le_bytes(),
    );
    let mut end = PAGE_BYTES;
    for (slot, record) in records.into_iter().enumerate() {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, record.len() as u64 + 1)?;
        let begin = end - record.len();
        page[begin..end].copy_from_slice(record);
        page[slot_offset(slot)..slot_offset(slot + 1)].copy_from_slice(
            &u16::try_from(begin)
                .map_err(|_| QueryCreationError::Source)?
                .to_le_bytes(),
        );
        end = begin;
    }
    append::page_mut(&mut after, storage.queries.definition_page())?
        [RECORD_COUNT_OFFSET..RECORD_COUNT_OFFSET + size_of::<u32>()]
        .copy_from_slice(
            &u32::try_from(count)
                .map_err(|_| QueryCreationError::Source)?
                .to_le_bytes(),
        );

    let catalog = append::page_mut(&mut after, storage.catalog_page)?;
    let frame = Page::capture(
        catalog,
        storage.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let range = frame
        .records
        .get(target.catalog_slot)
        .ok_or(QueryCreationError::Source)?;
    let row = &mut catalog[range.start..range.end];
    let (date, mask, bit) = binding::update_span(&storage.catalog, row, budget)?;
    row[date].copy_from_slice(&update.captured_at.to_bits().to_le_bytes());
    row[mask] |= bit;
    if let Some(family) = update.family {
        let flags = binding::flags_span(&storage.catalog, row, budget)?;
        row[flags].copy_from_slice(&u32::from(family.catalog_flags()).to_le_bytes());
    }
    check(budget, cancelled)?;
    Ok(after)
}
