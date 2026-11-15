//! Query-specific payload placement on actual declared Expression LVAL maps.
pub(super) mod proof;

use crate::{
    InspectError, LongValueMapReferences, NativeImage, QueryCreationError, TableSchema,
    format::{data_type::LONG_TEXT, page::PAGE_BYTES},
    header::check,
    table::{
        long_value::maps as declarations,
        mutation::{
            lval_ownership::Inventory,
            owned_lval::{
                maps::{EofAllocation, Family, Maps},
                placement::Plan,
            },
            record_serialization::long_value::Encoded,
        },
    },
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const LINK_BYTES: usize = size_of::<u32>();

pub(super) fn references(
    image: &NativeImage,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<LongValueMapReferences, QueryCreationError> {
    let field = schema
        .columns()
        .iter()
        .find(|field| field.name() == "Expression")
        .filter(|field| field.native_type() == LONG_TEXT && !field.fixed())
        .ok_or(QueryCreationError::Source)?;
    let mut input = image.reader();
    let mut reader = crate::format::reader::Reader {
        source: &mut input,
        header: image.catalog().header(),
        budget,
        cancelled,
        reads: 0,
    };
    let stored = declarations::declarations(&mut reader, schema)?;
    if !stored.complete {
        return Err(QueryCreationError::Source);
    }
    let mut selected = None;
    for declaration in stored.entries {
        reader.tick()?;
        if declaration.number == field.number()
            && selected.replace(declaration.references).is_some()
        {
            return Err(QueryCreationError::Source);
        }
    }
    selected
        .filter(|maps| maps.owned() != 0 && maps.candidate() != 0)
        .ok_or(QueryCreationError::Source)
}

pub(super) struct Memo<'a> {
    image: &'a NativeImage,
    schema: &'a TableSchema,
    plan: Option<Plan>,
}

impl<'a> Memo<'a> {
    pub fn new(image: &'a NativeImage, schema: &'a TableSchema) -> Self {
        Self {
            image,
            schema,
            plan: None,
        }
    }

    fn capture(
        &mut self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<&mut Plan, QueryCreationError> {
        if self.plan.is_none() {
            let references = references(self.image, self.schema, budget, cancelled)?;
            let maps = Maps::capture_with_eof_policy(
                self.image,
                self.schema,
                references,
                EofAllocation::RequireAllocated,
                budget,
                cancelled,
            )?;
            let inventory = Inventory::capture_retained(self.image, budget, cancelled)?;
            let field = self
                .schema
                .columns()
                .iter()
                .find(|field| field.name() == "Expression")
                .ok_or(QueryCreationError::Source)?;
            inventory.require_exclusive(
                self.schema,
                field.number(),
                maps.pages(Family::LongValue),
                budget,
                cancelled,
            )?;
            self.plan = Some(Plan::new_retained(
                self.image,
                self.schema.definition_page(),
                maps,
            )?);
        }
        self.plan.as_mut().ok_or(QueryCreationError::Preservation)
    }

    pub fn store(
        &mut self,
        encoded: Encoded,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>, QueryCreationError> {
        let choice = encoded.preferred();
        let chunks = encoded.chunks(choice, budget, cancelled)?;
        budget.charge_allocation(chunks.len() as u64, size_of::<usize>() as u64)?;
        let mut placed = Vec::new();
        placed
            .try_reserve_exact(chunks.len())
            .map_err(|_| InspectError::Allocation)?;
        let image = self.image;
        let plan = self.capture(budget, cancelled)?;
        for chunk in &chunks {
            let body = encoded.body(chunk, 0, budget, cancelled)?;
            placed.push(plan.append(image, Family::LongValue, &body, budget, cancelled)?);
        }
        for (position, chunk) in chunks.iter().enumerate() {
            check(budget, cancelled)?;
            if chunk.linked {
                let next = placed
                    .get(position + 1)
                    .map_or(0, |index| plan.appended[*index].reference);
                let start = plan.appended[placed[position]].range.start;
                plan.bytes_mut(start..start + LINK_BYTES, budget, cancelled)?
                    .copy_from_slice(&next.to_le_bytes());
            }
        }
        let first = placed.first().map(|index| plan.appended[*index].reference);
        encoded
            .descriptor(choice, first, budget, cancelled)
            .map_err(Into::into)
    }

    pub fn length(&self) -> usize {
        self.plan
            .as_ref()
            .map_or(self.image.as_bytes().len(), |plan| plan.length)
    }

    pub fn apply(
        &self,
        after: &mut [u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), QueryCreationError> {
        let Some(plan) = &self.plan else {
            return Ok(());
        };
        if after.len() != plan.length {
            return Err(QueryCreationError::Preservation);
        }
        for page in &plan.pages {
            check(budget, cancelled)?;
            if page.family != Family::LongValue {
                return Err(QueryCreationError::Preservation);
            }
            let start = page.number as usize * PAGE_BYTES;
            let end = start + PAGE_BYTES;
            if !page.before.is_empty()
                && self.image.as_bytes().get(start..end) != Some(page.before.as_slice())
            {
                return Err(QueryCreationError::Preservation);
            }
            budget.charge(Resource::Steps, PAGE_BYTES as u64)?;
            after
                .get_mut(start..end)
                .ok_or(QueryCreationError::Preservation)?
                .copy_from_slice(&page.after);
        }
        for edit in &plan.maps.edits {
            check(budget, cancelled)?;
            budget.charge(Resource::Steps, 1)?;
            let actual = after
                .get_mut(edit.offset)
                .ok_or(QueryCreationError::Preservation)?;
            if *actual != edit.before {
                return Err(QueryCreationError::Preservation);
            }
            *actual = edit.after;
        }
        Ok(())
    }
}
