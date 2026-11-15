//! Fresh descriptor/chunk proof and SOURCE-only map replay; no producer plan input.
use super::references;
use crate::{
    InspectError, NativeImage, QueryCreationError, TableSchema,
    format::{
        bytes::{u16_at, u32_at},
        page::{DATA_SIGNATURE, OWNER_OFFSET, PAGE_BYTES},
        reader::{Reader, row_count, row_range},
        row::{
            MAX_SLOTS, ROW_COUNT_OFFSET, SLOT_BYTES, reference_page, reference_slot, slot_offset,
        },
    },
    header::check,
    table::{
        long_value::trace,
        mutation::{
            lval_ownership::Inventory,
            owned_lval::{
                maps::{EofAllocation, Family},
                placement::{Appended, ImageEnvelope},
                replay::{Expected, Replay},
            },
        },
    },
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const INLINE_BYTES: usize = 64;
const SINGLE_BYTES: usize = 4076;
const LINK_BYTES: usize = size_of::<u32>();
const CHAIN_BYTES: usize = SINGLE_BYTES - LINK_BYTES;
const DESCRIPTOR_BYTES: usize = 3 * size_of::<u32>();
const INLINE_TAG: u32 = 0x8000_0000;
const SINGLE_TAG: u32 = 0x4000_0000;
const FREE_OFFSET: usize = DATA_SIGNATURE.len();
const LVAL_OWNER: &[u8; 4] = b"LVAL";

pub(in crate::table::mutation::query_creation) struct MemoProof<'a> {
    before: &'a NativeImage,
    after: &'a NativeImage,
    schema: &'a TableSchema,
    events: Vec<Appended>,
    edits: Vec<Expected>,
}

impl<'a> MemoProof<'a> {
    pub fn new(before: &'a NativeImage, after: &'a NativeImage, schema: &'a TableSchema) -> Self {
        Self {
            before,
            after,
            schema,
            events: Vec::new(),
            edits: Vec::new(),
        }
    }

    pub fn cell(
        &mut self,
        descriptor: &[u8],
        text: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), QueryCreationError> {
        let length = encoded_length(text, budget, cancelled)?;
        if length <= INLINE_BYTES {
            return verify_inline(descriptor, text, budget, cancelled);
        }
        let single = length <= SINGLE_BYTES;
        let tag = if single { SINGLE_TAG } else { 0 };
        if descriptor.len() != DESCRIPTOR_BYTES
            || u32_at(descriptor, 0)?
                != (tag | u32::try_from(length).map_err(|_| InspectError::StructureLimit)?)
            || u32_at(descriptor, 2 * size_of::<u32>())? != 0
        {
            return Err(QueryCreationError::Preservation);
        }
        let mut input = self.after.reader();
        let mut reader = Reader {
            source: &mut input,
            header: self.after.catalog().header(),
            budget,
            cancelled,
            reads: 0,
        };
        let traced = trace::read(&mut reader, descriptor)?;
        let payload = traced
            .value
            .as_deref()
            .ok_or(QueryCreationError::Preservation)?;
        verify_wide(payload, text, reader.budget, cancelled)?;
        let capacity = if single { SINGLE_BYTES } else { CHAIN_BYTES };
        if traced.chunks.len() != length.div_ceil(capacity) {
            return Err(QueryCreationError::Preservation);
        }
        reader
            .budget
            .charge_allocation(traced.chunks.len() as u64, size_of::<Appended>() as u64)?;
        self.events
            .try_reserve_exact(traced.chunks.len())
            .map_err(|_| InspectError::Allocation)?;
        let mut remaining = length;
        for (position, chunk) in traced.chunks.iter().enumerate() {
            reader.tick()?;
            let expected = remaining.min(capacity);
            let prefix = if single { 0 } else { LINK_BYTES };
            if chunk.bytes != expected + prefix {
                return Err(QueryCreationError::Preservation);
            }
            if !single {
                let next = traced
                    .chunks
                    .get(position + 1)
                    .map_or(0, |next| next.reference);
                if u32_at(self.after.as_bytes(), chunk.offset)? != next {
                    return Err(QueryCreationError::Preservation);
                }
            }
            self.events.push(Appended {
                family: Family::LongValue,
                reference: chunk.reference,
                range: chunk.offset..chunk.offset + chunk.bytes,
            });
            remaining -= expected;
        }
        if remaining != 0 {
            return Err(QueryCreationError::Preservation);
        }
        Ok(())
    }

    pub fn finish(
        &mut self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), QueryCreationError> {
        if self.events.is_empty() {
            if self.before.as_bytes().len() != self.after.as_bytes().len() {
                return Err(QueryCreationError::Preservation);
            }
            return Ok(());
        }
        let references = references(self.before, self.schema, budget, cancelled)?;
        let mut replay = Replay::capture(
            self.before,
            self.schema,
            references,
            EofAllocation::RequireAllocated,
            ImageEnvelope::Retained,
            budget,
            cancelled,
        )?;
        let inventory = Inventory::capture_retained(self.before, budget, cancelled)?;
        budget.charge(Resource::Steps, self.schema.columns().len() as u64)?;
        let expression = self
            .schema
            .columns()
            .iter()
            .find(|field| field.name() == "Expression")
            .ok_or(QueryCreationError::Source)?;
        inventory.require_exclusive(
            self.schema,
            expression.number(),
            replay.long_value_pages(),
            budget,
            cancelled,
        )?;
        for event in &self.events {
            replay.append(event, budget, cancelled)?;
        }
        replay.verify(self.after, budget, cancelled)?;
        self.edits = replay.into_edits();
        let mut pages = Vec::new();
        budget.charge_allocation(self.events.len() as u64, size_of::<u32>() as u64)?;
        pages
            .try_reserve_exact(self.events.len())
            .map_err(|_| InspectError::Allocation)?;
        for event in &self.events {
            check(budget, cancelled)?;
            budget.charge(Resource::Steps, pages.len() as u64)?;
            let page = reference_page(event.reference);
            if !pages.contains(&page) {
                pages.push(page);
            }
        }
        for page in pages {
            self.verify_page(page, budget, cancelled)?;
        }
        Ok(())
    }

    fn verify_page(
        &self,
        page: u32,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), QueryCreationError> {
        let start = page as usize * PAGE_BYTES;
        let old = self.before.as_bytes().get(start..start + PAGE_BYTES);
        let new = self
            .after
            .as_bytes()
            .get(start..start + PAGE_BYTES)
            .ok_or(QueryCreationError::Preservation)?;
        let old_count = old.map(row_count).transpose()?.unwrap_or(0);
        budget.charge(
            Resource::Steps,
            (self.events.len() as u64).saturating_mul(2),
        )?;
        let count = self
            .events
            .iter()
            .filter(|event| reference_page(event.reference) == page)
            .count();
        let final_count = old_count
            .checked_add(count)
            .ok_or(QueryCreationError::Preservation)?;
        if final_count > MAX_SLOTS || row_count(new)? != final_count {
            return Err(QueryCreationError::Preservation);
        }
        let mut end = if let Some(old) = old {
            if old_count == 0 {
                PAGE_BYTES
            } else {
                row_range(old, old_count - 1)?.1
            }
        } else {
            PAGE_BYTES
        };
        let mut ordinal = old_count;
        for event in self
            .events
            .iter()
            .filter(|event| reference_page(event.reference) == page)
        {
            check(budget, cancelled)?;
            if usize::from(reference_slot(event.reference)) != ordinal
                || event.range.end != start + end
                || u16_at(new, slot_offset(ordinal))? as usize != event.range.start - start
            {
                return Err(QueryCreationError::Preservation);
            }
            ordinal += 1;
            end = event.range.start - start;
        }
        if usize::from(u16_at(new, FREE_OFFSET)?) != end - slot_offset(final_count) {
            return Err(QueryCreationError::Preservation);
        }
        for (offset, actual) in new.iter().enumerate() {
            check(budget, cancelled)?;
            budget.charge(Resource::Steps, self.events.len() as u64 + 1)?;
            if self.payload_or_header(start + offset, old_count, final_count) {
                continue;
            }
            let expected = if let Some(old) = old {
                old[offset]
            } else if offset < DATA_SIGNATURE.len() {
                DATA_SIGNATURE[offset]
            } else if (OWNER_OFFSET..OWNER_OFFSET + LVAL_OWNER.len()).contains(&offset) {
                LVAL_OWNER[offset - OWNER_OFFSET]
            } else {
                0
            };
            if *actual != expected {
                return Err(QueryCreationError::Preservation);
            }
        }
        Ok(())
    }

    fn payload_or_header(&self, at: usize, old_count: usize, count: usize) -> bool {
        let offset = at % PAGE_BYTES;
        (FREE_OFFSET..FREE_OFFSET + SLOT_BYTES).contains(&offset)
            || (ROW_COUNT_OFFSET..ROW_COUNT_OFFSET + SLOT_BYTES).contains(&offset)
            || (slot_offset(old_count)..slot_offset(count)).contains(&offset)
            || self.events.iter().any(|event| event.range.contains(&at))
    }

    pub fn allows(
        &self,
        at: usize,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<bool, QueryCreationError> {
        check(budget, cancelled)?;
        let work = self
            .events
            .len()
            .checked_mul(3)
            .and_then(|work| work.checked_add(self.edits.len()))
            .ok_or(InspectError::StructureLimit)?;
        budget.charge(Resource::Steps, work as u64)?;
        if self.edits.iter().any(|edit| edit.offset == at) {
            return Ok(true);
        }
        let page = at / PAGE_BYTES;
        if !self
            .events
            .iter()
            .any(|event| reference_page(event.reference) as usize == page)
        {
            return Ok(false);
        }
        let start = page * PAGE_BYTES;
        let old_count = self
            .before
            .as_bytes()
            .get(start..start + PAGE_BYTES)
            .map(row_count)
            .transpose()?
            .unwrap_or(0);
        let count = self
            .events
            .iter()
            .filter(|event| reference_page(event.reference) as usize == page)
            .count();
        Ok(self.payload_or_header(at, old_count, old_count + count))
    }
}

fn encoded_length(
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<usize, QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge(Resource::Steps, text.len() as u64)?;
    text.encode_utf16()
        .count()
        .checked_mul(size_of::<u16>())
        .ok_or_else(|| InspectError::StructureLimit.into())
}

fn verify_wide(
    bytes: &[u8],
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    if bytes.len() != encoded_length(text, budget, cancelled)? {
        return Err(QueryCreationError::Preservation);
    }
    let (units, remainder) = bytes.as_chunks::<{ size_of::<u16>() }>();
    if !remainder.is_empty() {
        return Err(QueryCreationError::Preservation);
    }
    for (actual, unit) in units.iter().zip(text.encode_utf16()) {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, size_of::<u16>() as u64)?;
        if *actual != unit.to_le_bytes() {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}

pub(in crate::table::mutation::query_creation) fn verify_inline(
    payload: &[u8],
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let length = encoded_length(text, budget, cancelled)?;
    if length > INLINE_BYTES
        || payload.len() != DESCRIPTOR_BYTES + length
        || u32_at(payload, 0)?
            != (INLINE_TAG | u32::try_from(length).map_err(|_| InspectError::StructureLimit)?)
        || payload[size_of::<u32>()..DESCRIPTOR_BYTES]
            .iter()
            .any(|byte| *byte != 0)
    {
        return Err(QueryCreationError::Preservation);
    }
    verify_wide(&payload[DESCRIPTOR_BYTES..], text, budget, cancelled)
}

#[cfg(test)]
mod tests;
