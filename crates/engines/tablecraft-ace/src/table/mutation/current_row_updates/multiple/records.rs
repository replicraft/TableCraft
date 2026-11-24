//! One owned record, assembled from the original and patched once per fixed field.
use super::{Kind, binding::Assignment, family};
use crate::{
    EditError, InspectError, TableSchema,
    format::row::{COLUMN_COUNT_BYTES, MASK_BITS},
    header::check,
    table::{record_layout, scalar_encoding},
};
use tablecraft_core::{limits::ResourceBudget, values::Value};

pub(super) fn build(
    schema: &TableSchema,
    before: &[u8],
    assignments: &[Assignment<'_>],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, EditError> {
    let (first, remaining) = assignments.split_first().ok_or(EditError::Preservation)?;
    // The existing scalar owner builds the shared expanded fixed/variable frame
    // from BEFORE once. Further fixed fields change no record geometry and never
    // feed modified bytes into a single-cell original-value binder.
    let mut after = family(first.kind).build_record(
        schema,
        first.selected.column,
        before,
        first.value,
        budget,
        cancelled,
    )?;
    let layout = record_layout::parse(&after, schema, budget)?;
    let mask = layout.mask_start;
    for assignment in remaining {
        check(budget, cancelled)?;
        let field = schema
            .columns()
            .get(assignment.selected.column)
            .ok_or(EditError::Preservation)?;
        if !assignment.kind.accepts(assignment.value) {
            return Err(EditError::Preservation);
        }
        if !matches!(assignment.value, Value::Null) {
            let start = COLUMN_COUNT_BYTES
                .checked_add(field.physical_field().offset)
                .ok_or(InspectError::StructureLimit)?;
            let end = start
                .checked_add(field.storage_length())
                .ok_or(InspectError::StructureLimit)?;
            let target = after.get_mut(start..end).ok_or(EditError::Preservation)?;
            let scalar = field.scalar_type().ok_or(EditError::Preservation)?;
            match field.storage_length() {
                1 => write::<1>(scalar, assignment.value, target)?,
                2 => write::<2>(scalar, assignment.value, target)?,
                4 => write::<4>(scalar, assignment.value, target)?,
                8 => write::<8>(scalar, assignment.value, target)?,
                16 if assignment.kind == Kind::Guid => {
                    write::<16>(scalar, assignment.value, target)?
                }
                _ => return Err(EditError::Preservation),
            }
        }
        let number = field.number();
        let bit = 1 << (number % MASK_BITS);
        let byte = after
            .get_mut(mask + number / MASK_BITS)
            .ok_or(EditError::Preservation)?;
        *byte = (*byte & !bit)
            | if matches!(assignment.value, Value::Null) {
                0
            } else {
                bit
            };
    }
    record_layout::parse(&after, schema, budget)?;
    Ok(after)
}

fn write<const WIDTH: usize>(
    kind: tablecraft_schema::ScalarType,
    value: &Value,
    target: &mut [u8],
) -> Result<(), EditError> {
    let encoded = scalar_encoding::encode::<WIDTH>(kind, value).ok_or(EditError::Preservation)?;
    if target.len() != WIDTH {
        return Err(EditError::Preservation);
    }
    target.copy_from_slice(&encoded);
    Ok(())
}
