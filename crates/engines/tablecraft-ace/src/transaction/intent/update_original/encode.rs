//! Encode validated UPDATE facts without native byte or execution inputs.
use super::{
    Error, Original, View,
    layout::{
        ASSIGNMENT_HEADER, Format, PARAMETER_HEADER, SOURCE_ALIAS, TEXT_LENGTH, UPDATE_KIND, WHERE,
    },
    validate,
};
use crate::{InspectError, header::check, transaction::intent::select_original::body};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(in crate::transaction::intent) fn encode<T: Original>(
    value: View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    validate::<T>(&value, budget, cancelled)?;

    let declaration = value.declaration;
    let mut length = T::FORMAT.layout().header;
    for text in [
        Some(declaration.name()),
        Some(declaration.table()),
        declaration.source_alias(),
        declaration.selection(),
    ]
    .into_iter()
    .flatten()
    {
        length = add(length, text.len())?;
    }

    for parameter in declaration.parameters() {
        check(budget, cancelled)?;
        length = add(add(length, PARAMETER_HEADER)?, parameter.name().len())?;
    }

    for assignment in declaration.assignments() {
        check(budget, cancelled)?;
        length = add(
            add(add(length, ASSIGNMENT_HEADER)?, assignment.target().len())?,
            assignment.expression().len(),
        )?;
    }

    let total = u32::try_from(length).map_err(|_| Error::InvalidRecord)?;
    // Every narrowing conversion and complete body validation precedes allocation.
    let lengths = [
        declaration.name(),
        declaration.table(),
        declaration.source_alias().unwrap_or(""),
    ]
    .map(|text| u16::try_from(text.len()).map_err(|_| Error::InvalidRecord));
    let [name_length, table_length, alias_length] = lengths;
    let lengths = [name_length?, table_length?, alias_length?];
    let parameters =
        u32::try_from(declaration.parameters().len()).map_err(|_| Error::InvalidRecord)?;
    let assignments =
        u32::try_from(declaration.assignments().len()).map_err(|_| Error::InvalidRecord)?;

    budget.charge_allocation(length as u64, 1)?;
    budget.charge(Resource::Steps, length as u64)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| InspectError::Allocation)?;

    let presence = if declaration.source_alias().is_some() {
        SOURCE_ALIAS
    } else {
        0
    } | if declaration.selection().is_some() {
        WHERE
    } else {
        0
    };
    bytes.extend_from_slice(T::MAGIC);
    bytes.extend_from_slice(&total.to_le_bytes());
    bytes.extend_from_slice(&T::PROFILE.to_le_bytes());
    bytes.extend_from_slice(&presence.to_le_bytes());
    bytes.extend_from_slice(&value.before_length.to_le_bytes());
    bytes.extend_from_slice(value.before_binding);
    bytes.extend_from_slice(&value.native_id.to_le_bytes());
    bytes.extend_from_slice(&value.source_id.to_le_bytes());
    bytes.extend_from_slice(&value.source_definition.to_le_bytes());
    bytes.extend_from_slice(&declaration.captured_at().to_bits().to_le_bytes());
    if matches!(T::FORMAT, Format::Definition) {
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&UPDATE_KIND.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
    }
    bytes.extend_from_slice(&parameters.to_le_bytes());
    bytes.extend_from_slice(&assignments.to_le_bytes());
    if matches!(T::FORMAT, Format::Definition) {
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
    }
    bytes.extend_from_slice(&(declaration.selection().map_or(0, str::len) as u32).to_le_bytes());
    if matches!(T::FORMAT, Format::Definition) {
        bytes.extend_from_slice(&0_u32.to_le_bytes());
    }
    for length in lengths {
        bytes.extend_from_slice(&length.to_le_bytes());
    }
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    for text in [
        Some(declaration.name()),
        Some(declaration.table()),
        declaration.source_alias(),
    ]
    .into_iter()
    .flatten()
    {
        bytes.extend_from_slice(text.as_bytes());
    }

    for parameter in declaration.parameters() {
        check(budget, cancelled)?;
        let (tag, extra) = body::parameter_tag(parameter.data_type());
        bytes.extend_from_slice(&tag.to_le_bytes());
        bytes.extend_from_slice(&(if extra.is_some() { TEXT_LENGTH } else { 0 }).to_le_bytes());
        bytes.extend_from_slice(&extra.unwrap_or(0).to_le_bytes());
        bytes.extend_from_slice(&(parameter.name().len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(parameter.name().as_bytes());
    }

    for assignment in declaration.assignments() {
        check(budget, cancelled)?;
        bytes.extend_from_slice(&(assignment.target().len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&(assignment.expression().len() as u32).to_le_bytes());
        bytes.extend_from_slice(assignment.target().as_bytes());
        bytes.extend_from_slice(assignment.expression().as_bytes());
    }

    if let Some(selection) = declaration.selection() {
        bytes.extend_from_slice(selection.as_bytes());
    }
    if bytes.len() != length {
        return Err(Error::InvalidRecord);
    }
    check(budget, cancelled)?;
    Ok(bytes)
}

fn add(left: usize, right: usize) -> Result<usize, Error> {
    left.checked_add(right)
        .filter(|n| u32::try_from(*n).is_ok())
        .ok_or(Error::InvalidRecord)
}
