//! Original-state replay derives map changes from real append capacity failures.
use crate::table::mutation::owned_lval::maps::{EofAllocation, Family, Maps};
use crate::table::mutation::owned_lval::placement::{Appended, Attempt, ImageEnvelope};
use crate::table::mutation::storage_scope::Scope;
use crate::{EditError, header::check};
use crate::{
    InspectError, LongValueMapReferences, NativeImage, TableSchema,
    format::{
        allocation::{self, MapCell, RepresentedMap},
        page::PAGE_BYTES,
        reader::{Reader, row_count, row_range},
        row::{MAX_SLOTS, SLOT_BYTES, reference_page, reference_slot, slot_offset},
    },
};
use std::io::Cursor;
use tablecraft_core::limits::ResourceBudget;

struct State {
    family: Family,
    page: u32,
    count: usize,
    end: usize,
    hinted: bool,
}

pub(in crate::table::mutation) struct Expected {
    pub offset: usize,
    pub before: u8,
    pub after: u8,
}

fn cell(
    map: &RepresentedMap,
    number: u32,
    reader: &mut Reader<'_, Cursor<&[u8]>>,
) -> Result<MapCell, EditError> {
    if number < reader.header.page_count() {
        Ok(map.cell(reader, number)?)
    } else {
        Ok(map.future_cell(reader, number)?)
    }
}

fn expect(
    expected: &mut Vec<Expected>,
    cell: MapCell,
    set: bool,
    reader: &mut Reader<'_, Cursor<&[u8]>>,
) -> Result<(), EditError> {
    reader.work(expected.len())?;
    if let Some(byte) = expected.iter_mut().find(|byte| byte.offset == cell.offset) {
        if byte.before != cell.before {
            return Err(EditError::Preservation);
        }
        byte.after = if set {
            byte.after | cell.mask
        } else {
            byte.after & !cell.mask
        };
    } else {
        reader
            .budget
            .charge_allocation(1, size_of::<Expected>() as u64)
            .map_err(InspectError::from)?;
        expected
            .try_reserve(1)
            .map_err(|_| InspectError::Allocation)?;
        expected.push(Expected {
            offset: cell.offset,
            before: cell.before,
            after: if set {
                cell.before | cell.mask
            } else {
                cell.before & !cell.mask
            },
        });
    }

    Ok(())
}

fn initial(
    states: &mut Vec<State>,
    scope: &Scope,
    family: Family,
    reader: &mut Reader<'_, Cursor<&[u8]>>,
) -> Result<(), EditError> {
    for &number in &scope.pages {
        let page = reader.page(number)?;
        let count = row_count(&page)?;
        let end = if count == 0 {
            PAGE_BYTES
        } else {
            row_range(&page, count - 1)?.1
        };
        let hinted = match scope.hint.cell(reader, number) {
            Ok(cell) => cell.before & cell.mask != 0,
            Err(InspectError::Unsupported) => false,
            Err(error) => return Err(error.into()),
        };
        states.push(State {
            family,
            page: number,
            count,
            end,
            hinted,
        });
    }

    Ok(())
}

pub(in crate::table::mutation) struct Replay<'a> {
    image: &'a NativeImage,
    schema: &'a TableSchema,
    original: Maps,
    policy: EofAllocation,
    envelope: ImageEnvelope,
    references: LongValueMapReferences,
    states: Vec<State>,
    expected: Vec<Expected>,
    next_eof: u32,
    attempts: Vec<Attempt>,
}

impl<'a> Replay<'a> {
    pub fn capture(
        image: &'a NativeImage,
        schema: &'a TableSchema,
        references: LongValueMapReferences,
        policy: EofAllocation,
        envelope: ImageEnvelope,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, EditError> {
        #[cfg(all(feature = "journal", feature = "ace16-create"))]
        if matches!(envelope, ImageEnvelope::Retained) {
            image.require_retained_capture()?;
        }
        if image.as_bytes().len() as u64 > envelope.max_bytes() {
            return Err(InspectError::StructureLimit.into());
        }
        let original =
            Maps::capture_with_eof_policy(image, schema, references, policy, budget, cancelled)?;
        let mut source = image.reader();
        let mut reader = Reader {
            source: &mut source,
            header: image.catalog().header(),
            budget,
            cancelled,
            reads: 0,
        };
        let capacity = original
            .ordinary
            .pages
            .len()
            .checked_add(original.long_value.pages.len())
            .ok_or(InspectError::StructureLimit)?;
        reader
            .budget
            .charge_allocation(capacity as u64, size_of::<State>() as u64)
            .map_err(InspectError::from)?;
        let mut states = Vec::new();
        states
            .try_reserve_exact(capacity)
            .map_err(|_| InspectError::Allocation)?;
        initial(
            &mut states,
            &original.ordinary,
            Family::Ordinary,
            &mut reader,
        )?;
        initial(
            &mut states,
            &original.long_value,
            Family::LongValue,
            &mut reader,
        )?;
        let next_eof = original.original_eof;
        Ok(Self {
            image,
            schema,
            original,
            policy,
            envelope,
            references,
            states,
            expected: Vec::new(),
            next_eof,
            attempts: Vec::new(),
        })
    }

    pub fn append(
        &mut self,
        event: &Appended,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), EditError> {
        let mut source = self.image.reader();
        let mut reader = Reader {
            source: &mut source,
            header: self.image.catalog().header(),
            budget,
            cancelled,
            reads: 0,
        };
        let Self {
            original,
            policy,
            envelope,
            states,
            expected,
            next_eof,
            attempts,
            ..
        } = self;
        reader.tick()?;
        let length = event
            .range
            .end
            .checked_sub(event.range.start)
            .filter(|length| *length > 0)
            .ok_or(EditError::Preservation)?;
        let scope = match event.family {
            Family::Ordinary => &original.ordinary,
            Family::LongValue => &original.long_value,
        };
        let mut destination = None;
        loop {
            reader.work(states.len())?;
            let mut candidate = None;
            for (position, state) in states.iter().enumerate() {
                reader.tick()?;
                if state.family == event.family
                    && state.hinted
                    && candidate.is_none_or(|previous: usize| states[previous].page < state.page)
                {
                    candidate = Some(position);
                }
            }
            let Some(position) = candidate else {
                break;
            };
            let state = &mut states[position];
            let free = state
                .end
                .checked_sub(slot_offset(state.count))
                .ok_or(EditError::Preservation)?;
            let fitted = state.count < MAX_SLOTS
                && length
                    .checked_add(SLOT_BYTES)
                    .is_some_and(|need| need <= free);
            reader
                .budget
                .charge_allocation(1, size_of::<Attempt>() as u64)
                .map_err(InspectError::from)?;
            attempts
                .try_reserve(1)
                .map_err(|_| InspectError::Allocation)?;
            attempts.push(Attempt {
                family: event.family,
                page: state.page,
                bytes: length,
                fitted,
            });
            if fitted {
                destination = Some(position);
                break;
            }

            state.hinted = false;
            let hint = cell(&scope.hint, state.page, &mut reader)?;
            expect(expected, hint, false, &mut reader)?;
        }
        let position = if let Some(position) = destination {
            position
        } else {
            let owned = cell(&scope.owned, *next_eof, &mut reader)?;
            let hint = cell(&scope.hint, *next_eof, &mut reader)?;
            let global = cell(&original.global, *next_eof, &mut reader)?;
            if owned.before & owned.mask != 0
                || hint.before & hint.mask != 0
                || (global.before & global.mask != 0) != policy.expected_free()
            {
                return Err(EditError::Preservation);
            }
            expect(expected, owned, true, &mut reader)?;
            expect(expected, hint, true, &mut reader)?;
            if policy.expected_free() {
                expect(expected, global, false, &mut reader)?;
            }
            reader
                .budget
                .charge_allocation(1, size_of::<State>() as u64)
                .map_err(InspectError::from)?;
            states
                .try_reserve(1)
                .map_err(|_| InspectError::Allocation)?;
            states.push(State {
                family: event.family,
                page: *next_eof,
                count: 0,
                end: PAGE_BYTES,
                hinted: true,
            });
            *next_eof = next_eof
                .checked_add(1)
                .filter(|next| u64::from(*next) * PAGE_BYTES as u64 <= envelope.max_bytes())
                .ok_or(InspectError::StructureLimit)?;
            states.len() - 1
        };
        let state = &mut states[position];
        let start = state
            .end
            .checked_sub(length)
            .ok_or(EditError::Preservation)?;
        if state.count >= MAX_SLOTS
            || start < slot_offset(state.count + 1)
            || reference_page(event.reference) != state.page
            || usize::from(reference_slot(event.reference)) != state.count
            || event.range.start != state.page as usize * PAGE_BYTES + start
            || event.range.end != state.page as usize * PAGE_BYTES + state.end
        {
            return Err(EditError::Preservation);
        }
        state.count += 1;
        state.end = start;
        Ok(())
    }

    pub fn expected_length(&self) -> usize {
        self.next_eof as usize * PAGE_BYTES
    }

    #[cfg(all(feature = "journal", feature = "ace16-create"))]
    pub fn long_value_pages(&self) -> &[u32] {
        &self.original.long_value.pages
    }

    #[cfg(all(feature = "journal", feature = "ace16-create"))]
    pub fn into_edits(self) -> Vec<Expected> {
        self.expected
    }

    #[cfg(feature = "ace16-write-preview")]
    pub fn edits(&self) -> &[Expected] {
        &self.expected
    }

    #[cfg(feature = "ace16-write-preview")]
    pub fn attempts(&self) -> &[Attempt] {
        &self.attempts
    }

    pub fn verify(
        &self,
        after: &NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), EditError> {
        if after.as_bytes().len() != self.expected_length() {
            return Err(EditError::Preservation);
        }
        for byte in &self.expected {
            check(budget, cancelled)?;
            if self.image.as_bytes().get(byte.offset) != Some(&byte.before)
                || after.as_bytes().get(byte.offset) != Some(&byte.after)
            {
                return Err(EditError::Preservation);
            }
        }
        let original = &self.original;
        let states = &self.states;
        let schema = self.schema;
        let references = self.references;
        let mut source = after.reader();
        let mut final_reader = Reader {
            source: &mut source,
            header: after.catalog().header(),
            budget,
            cancelled,
            reads: 0,
        };
        for (family, owned_reference, hint_reference) in [
            (
                Family::Ordinary,
                schema.layout.usage,
                original.ordinary.hint_reference,
            ),
            (
                Family::LongValue,
                references.owned(),
                references.candidate(),
            ),
        ] {
            let owned = allocation::pages(&mut final_reader, owned_reference)?;
            let hints = allocation::pages(&mut final_reader, hint_reference)?;
            final_reader.work(states.len() + owned.len() + hints.len())?;
            if owned.len() != states.iter().filter(|state| state.family == family).count()
                || hints.len()
                    != states
                        .iter()
                        .filter(|state| state.family == family && state.hinted)
                        .count()
            {
                return Err(EditError::Preservation);
            }
            for state in states.iter().filter(|state| state.family == family) {
                final_reader.tick()?;
                final_reader.work(owned.len() + hints.len())?;
                if !owned.contains(&state.page) || hints.contains(&state.page) != state.hinted {
                    return Err(EditError::Preservation);
                }
            }
        }

        Ok(())
    }
}
