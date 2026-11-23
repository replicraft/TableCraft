//! Encode the actual DELETE body directly into its closed creation envelope.
use super::{
    Error, Intent,
    layout::{
        DISTINCT_ROW, HEADER, MAGIC, PARAMETER_HEADER, PROFILE, SOURCE_ALIAS, STAR, TARGET_HEADER,
        TEXT_LENGTH, WHERE,
    },
    validate,
};
use crate::{InspectError, header::check, transaction::intent::select_original::body};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(in crate::transaction::intent::query_creation::delete) fn encode(
    intent: &Intent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    validate(intent, budget, cancelled)?;

    let declaration = &intent.declaration;
    let mut length = HEADER;
    for value in [
        Some(declaration.name()),
        Some(declaration.table()),
        declaration.source_alias(),
        declaration.selection(),
    ]
    .into_iter()
    .flatten()
    {
        length = add(length, value.len())?;
    }

    for parameter in declaration.parameters() {
        check(budget, cancelled)?;
        length = add(add(length, PARAMETER_HEADER)?, parameter.name().len())?;
    }

    let targets = declaration.targets().unwrap_or_default();

    for target in targets {
        check(budget, cancelled)?;
        length = add(add(length, TARGET_HEADER)?, target.len())?;
    }

    let total = u32::try_from(length).map_err(|_| Error::InvalidRecord)?;
    let parameters =
        u32::try_from(declaration.parameters().len()).map_err(|_| Error::InvalidRecord)?;
    let target_count = u32::try_from(targets.len()).map_err(|_| Error::InvalidRecord)?;

    let names = [
        declaration.name(),
        declaration.table(),
        declaration.source_alias().unwrap_or(""),
    ];
    let mut name_lengths = [0_u16; 3];
    for (length, name) in name_lengths.iter_mut().zip(names) {
        *length = u16::try_from(name.len()).map_err(|_| Error::InvalidRecord)?;
    }

    let presence = if declaration.source_alias().is_some() {
        SOURCE_ALIAS
    } else {
        0
    } | if declaration.selection().is_some() {
        WHERE
    } else {
        0
    };
    let flags = if declaration.targets().is_none() {
        STAR
    } else {
        0
    } | if declaration.distinct_row() {
        DISTINCT_ROW
    } else {
        0
    };

    budget.charge_allocation(length as u64, 1)?;
    budget.charge(Resource::Steps, length as u64)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| InspectError::Allocation)?;

    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&total.to_le_bytes());
    bytes.extend_from_slice(&PROFILE.to_le_bytes());
    bytes.extend_from_slice(&presence.to_le_bytes());
    bytes.extend_from_slice(&intent.before_length.to_le_bytes());
    bytes.extend_from_slice(&intent.before_binding);
    bytes.extend_from_slice(&intent.native_id.to_le_bytes());
    bytes.extend_from_slice(&intent.source_id.to_le_bytes());
    bytes.extend_from_slice(&intent.source_definition.to_le_bytes());
    bytes.extend_from_slice(&declaration.captured_at().to_bits().to_le_bytes());
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&parameters.to_le_bytes());
    bytes.extend_from_slice(&target_count.to_le_bytes());
    bytes.extend_from_slice(&(declaration.selection().map_or(0, str::len) as u32).to_le_bytes());
    for length in name_lengths {
        bytes.extend_from_slice(&length.to_le_bytes());
    }
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    for name in names {
        bytes.extend_from_slice(name.as_bytes());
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

    for target in targets {
        check(budget, cancelled)?;
        bytes.extend_from_slice(&(target.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(target.as_bytes());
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
        .filter(|length| u32::try_from(*length).is_ok())
        .ok_or(Error::InvalidRecord)
}
