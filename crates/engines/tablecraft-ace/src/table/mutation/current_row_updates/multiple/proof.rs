//! Independent original record assembly and complete-image placement proof.
use super::{Family, Kind, binding, family};
use crate::{
    EditError, FittedColumnUpdates, InspectError, NativeImage, TableSchema, WriteBlocker,
    format::row::{COLUMN_COUNT_BYTES, MASK_BITS, OFFSET_MASK, RELOCATED_MASK},
    header::check,
    preservation::COPY_CHUNK_BYTES,
    table::{
        mutation::{preserved_source::validation, record_placement::proof as placement},
        record_layout,
    },
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};

pub(super) fn prove(
    image: &NativeImage,
    table: &str,
    groups: &[FittedColumnUpdates<'_>],
    kinds: &[Kind],
    after: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), EditError> {
    let source = Family::Retained.capture(image, table, budget, cancelled)?;
    source
        .facts()
        .require_preserved_definition_tail(image, after, budget, cancelled)?;
    let bound = binding::capture(image, &source, groups, kinds, budget, cancelled)?;
    let schema = source.facts().table.schema();
    let captured = Family::Retained.roots(image, schema, &bound.rows, budget, cancelled)?;
    let space = Family::Retained.space(image, schema, &captured.owned, budget, cancelled)?;
    let mut physical =
        placement::Placement::capture(image, &space, &captured.owned, budget, cancelled)?;
    let mut expected = Family::Retained.copy_image(image, budget, cancelled)?;
    for root in &captured.selected {
        check(budget, cancelled)?;
        if !matches!(root.word & !OFFSET_MASK, 0 | RELOCATED_MASK) {
            return Err(EditError::Unsupported(WriteBlocker::RowLayout));
        }
        let original = source
            .facts()
            .records
            .get(root.update.ordinal)
            .ok_or(EditError::Conflict)?;
        if original.offset != root.final_record.offset || original.data != root.final_record.data {
            return Err(EditError::Preservation);
        }
        if !root.update.changed {
            continue;
        }
        let record = reconstruct(
            schema,
            &root.final_record.data,
            &bound.assignments[root.update.assignments.start..root.update.assignments.end],
            budget,
            cancelled,
        )?;
        let choice = physical.reserve(root, &record, budget, cancelled)?;
        placement::apply(
            image,
            &space,
            root,
            &record,
            &choice,
            &mut expected,
            budget,
            cancelled,
        )?;
    }
    space.audit(image.as_bytes(), &expected, budget, cancelled)?;
    if expected.len() != after.len() {
        return Err(EditError::Preservation);
    }
    for (original, actual) in expected
        .chunks(COPY_CHUNK_BYTES)
        .zip(after.chunks(COPY_CHUNK_BYTES))
    {
        check(budget, cancelled)?;
        budget
            .charge(Resource::Steps, original.len() as u64)
            .map_err(InspectError::from)?;
        if original != actual {
            return Err(EditError::Preservation);
        }
    }
    validation::expected(
        image,
        table,
        &source.facts().table,
        &expected,
        budget,
        cancelled,
    )?;
    Ok(())
}

fn reconstruct(
    schema: &TableSchema,
    before: &[u8],
    assignments: &[binding::Assignment<'_>],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, EditError> {
    let (first, remaining) = assignments.split_first().ok_or(EditError::Preservation)?;
    // Existing append-based proof owns the shared frame reconstruction. This
    // path never calls the producer record builder or its scalar byte encoder.
    let mut expected = family(first.kind).reconstruct_record(
        schema,
        first.selected.column,
        before,
        first.value,
        budget,
        cancelled,
    )?;
    let layout = record_layout::parse(&expected, schema, budget)?;
    let mask = layout.mask_start;
    for assignment in remaining {
        check(budget, cancelled)?;
        let field = schema
            .columns()
            .get(assignment.selected.column)
            .ok_or(EditError::Preservation)?;
        if Kind::from_native_type(field.native_type()) != Some(assignment.kind)
            || !assignment.kind.accepts(assignment.value)
        {
            return Err(EditError::Preservation);
        }
        let start = COLUMN_COUNT_BYTES
            .checked_add(field.physical_field().offset)
            .ok_or(InspectError::StructureLimit)?;
        let end = start
            .checked_add(field.storage_length())
            .ok_or(InspectError::StructureLimit)?;
        let target = expected
            .get_mut(start..end)
            .ok_or(EditError::Preservation)?;
        match assignment.value {
            Value::Null => {}
            Value::Byte(value) => copy(target, &[*value])?,
            Value::Int16(value) => copy(target, &value.to_le_bytes())?,
            Value::Int32(value) => copy(target, &value.to_le_bytes())?,
            Value::Int64(value) => copy(target, &value.to_le_bytes())?,
            Value::Currency(value) => copy(target, &value.scaled().to_le_bytes())?,
            Value::Single(value) => copy(target, &value.to_bits().to_le_bytes())?,
            Value::Double(value) => copy(target, &value.to_bits().to_le_bytes())?,
            Value::DateTime(value) => copy(target, &value.to_bits().to_le_bytes())?,
            Value::Guid(value) => {
                let mut native = value.to_bytes();
                native[..4].reverse();
                native[4..6].reverse();
                native[6..8].reverse();
                copy(target, &native)?;
            }
            _ => return Err(EditError::Preservation),
        }
        let number = field.number();
        let present = !matches!(assignment.value, Value::Null);
        let bit = 1 << (number % MASK_BITS);
        let byte = expected
            .get_mut(mask + number / MASK_BITS)
            .ok_or(EditError::Preservation)?;
        *byte = (*byte & !bit) | if present { bit } else { 0 };
    }
    record_layout::parse(&expected, schema, budget)?;
    Ok(expected)
}

fn copy(target: &mut [u8], bytes: &[u8]) -> Result<(), EditError> {
    if target.len() != bytes.len() {
        return Err(EditError::Preservation);
    }
    target.copy_from_slice(bytes);
    Ok(())
}
