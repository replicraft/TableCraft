//! Root metadata and history scope after independent retained membership checks.
use super::super::super::{append, source::template};
use crate::{
    InspectError, QueryCreationError,
    format::{page::PAGE_BYTES, reader::Reader},
    header::check,
    table::indexes::{definition, header::IndexHeader, page::ENTRY_START},
};
use std::ops::Range;
use tablecraft_core::limits::{Resource, ResourceBudget};

const FREE_AT: usize = std::mem::offset_of!(IndexHeader, free);
const PREFIX_AT: usize = std::mem::offset_of!(IndexHeader, prefix);
const MASK_AT: usize = size_of::<IndexHeader>();

pub(super) struct Root {
    base: usize,
    active_end: usize,
    counter: Range<usize>,
}

impl Root {
    pub(super) fn allows(&self, at: usize) -> bool {
        self.counter.contains(&at)
            || at.checked_sub(self.base).is_some_and(|at| {
                (FREE_AT..FREE_AT + size_of::<u16>()).contains(&at)
                    || (PREFIX_AT..PREFIX_AT + size_of::<u16>()).contains(&at)
                    || (MASK_AT..ENTRY_START).contains(&at)
                    || (ENTRY_START..self.active_end).contains(&at)
            })
    }
}

pub(super) fn verify(
    before: &template::Storage<'_>,
    after: &template::Storage<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Root>, QueryCreationError> {
    let count = before
        .catalog()
        .indexes()
        .len()
        .checked_add(before.queries().indexes().len())
        .ok_or(InspectError::StructureLimit)?;
    budget.charge_allocation(count as u64, size_of::<Root>() as u64)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    for (old, fresh, added) in [
        (before.catalog(), after.catalog(), 1_u32),
        (before.queries(), after.queries(), 5_u32),
    ] {
        if old.indexes().len() != fresh.indexes().len() {
            return Err(QueryCreationError::Preservation);
        }
        let mut old_input = old.image().reader();
        let mut reader = Reader {
            source: &mut old_input,
            header: old.image().catalog().header(),
            budget,
            cancelled,
            reads: 0,
        };
        for (original, checked) in old.indexes().iter().zip(fresh.indexes()) {
            reader.tick()?;
            let original = original.index();
            let checked = checked.index();
            // All remaining declaration/name/column/map bytes are outside the
            // protected-complement exceptions. The fresh certificate validates
            // the same exact role/key shapes and complete table populations.
            if original.number() != checked.number()
                || original.data_number() != checked.data_number()
                || original.root_page() != checked.root_page()
                || original.usage_map() != checked.usage_map()
            {
                return Err(QueryCreationError::Preservation);
            }
            let page = append::page(old.image().as_bytes(), original.root_page())?;
            let fresh_page = append::page(fresh.image().as_bytes(), checked.root_page())?;
            let header = IndexHeader::read(page)?;
            let fresh_header = IndexHeader::read(fresh_page)?;
            let old_end = PAGE_BYTES
                .checked_sub(usize::from(header.free.get()))
                .filter(|end| *end >= ENTRY_START)
                .ok_or(QueryCreationError::Preservation)?;
            let new_end = PAGE_BYTES
                .checked_sub(usize::from(fresh_header.free.get()))
                .filter(|end| *end >= ENTRY_START)
                .ok_or(QueryCreationError::Preservation)?;
            let counter = definition::counters::read_counter(
                &mut reader,
                old.schema(),
                original.data_number(),
            )?;
            let range = counter.byte_range();
            let value = counter
                .value()
                .checked_add(added)
                .ok_or(QueryCreationError::Preservation)?;
            reader.work(range.len())?;
            if fresh.image().as_bytes().get(range.start..range.end)
                != Some(value.to_le_bytes().as_slice())
            {
                return Err(QueryCreationError::Preservation);
            }
            let base = (original.root_page() as usize)
                .checked_mul(PAGE_BYTES)
                .ok_or(InspectError::StructureLimit)?;
            result.push(Root {
                base,
                active_end: old_end.max(new_end),
                counter: range,
            });
        }
    }
    check(budget, cancelled)?;
    budget.charge(Resource::Steps, result.len() as u64)?;
    Ok(result)
}
