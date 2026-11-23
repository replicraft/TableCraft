//! Complete borrowed TCQC5 validation precedes every owned declaration allocation.
use super::{
    Error, Intent, data_error, identity,
    layout::{
        ALIAS_LENGTH, BEFORE_LENGTH, BINDING, DATE, DISTINCT_ROW, FLAGS, HEADER, MAGIC,
        NAME_LENGTH, PARAMETER_HEADER, PARAMETERS, PREFIX, PRESENCE, PROFILE, PROFILE_AT, QUERY_ID,
        RESERVED, SOURCE_ALIAS, SOURCE_DEFINITION, SOURCE_ID, STAR, TABLE_LENGTH, TAIL_RESERVED,
        TARGET_HEADER, TARGETS, TOTAL, WHERE, WHERE_LENGTH,
    },
    optional, parameter_error, read, text,
};
use crate::{
    InspectError, NativeDeleteQueryDeclaration, NativeSelectQueryParameter,
    header::check,
    queries::{delete::BASE_DELETE_FRAGMENT_COUNT, select::validation},
    transaction::intent::select_original::body,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_schema::NameComparison;

struct Frame<'a> {
    name: &'a str,
    table: &'a str,
    alias: Option<&'a str>,
    selection: Option<&'a str>,
    flags: u16,
    parameters: usize,
    parameters_at: usize,
    targets: usize,
    targets_at: usize,
    date: LegacyDateTime,
    before_length: u64,
    binding: [u8; super::binding::DIGEST_BYTES],
    query_id: i32,
    source_id: i32,
    definition: u32,
}

pub(in crate::transaction::intent::query_creation::delete) fn decode(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Intent, Error> {
    let frame = preflight(bytes, budget, cancelled)?;

    let mut parameters = vector(frame.parameters, budget, cancelled)?;
    let mut cursor = frame.parameters_at;
    for _ in 0..frame.parameters {
        let parameter =
            body::parameter(bytes, cursor, budget, cancelled).map_err(parameter_error)?;
        parameters.push(NativeSelectQueryParameter {
            name: own(parameter.name, budget, cancelled)?,
            data_type: parameter.data_type,
        });
        cursor = parameter.end;
    }

    let targets = if frame.flags & STAR != 0 {
        None
    } else {
        let mut targets = vector(frame.targets, budget, cancelled)?;
        cursor = frame.targets_at;
        for _ in 0..frame.targets {
            let (value, end) = target(bytes, cursor, budget, cancelled)?;
            targets.push(own(value, budget, cancelled)?);
            cursor = end;
        }
        Some(targets)
    };

    let declaration = NativeDeleteQueryDeclaration {
        name: own(frame.name, budget, cancelled)?,
        table: own(frame.table, budget, cancelled)?,
        source_alias: own_optional(frame.alias, budget, cancelled)?,
        parameters,
        targets,
        distinct_row: frame.flags & DISTINCT_ROW != 0,
        selection: own_optional(frame.selection, budget, cancelled)?,
        captured_at: frame.date,
    };
    check(budget, cancelled)?;
    Ok(Intent {
        declaration,
        native_id: frame.query_id,
        source_id: frame.source_id,
        source_definition: frame.definition,
        before_length: frame.before_length,
        before_binding: frame.binding,
    })
}

fn preflight<'a>(
    bytes: &'a [u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Frame<'a>, Error> {
    check(budget, cancelled)?;
    if bytes.len() < HEADER
        || u32::try_from(bytes.len()).is_err()
        || bytes.get(..PREFIX.len()) != Some(PREFIX)
    {
        return Err(Error::InvalidRecord);
    }
    if bytes.get(..MAGIC.len()) != Some(MAGIC) {
        return Err(Error::UnsupportedVersion);
    }
    budget.charge(Resource::Steps, bytes.len() as u64)?;
    let presence = u16::from_le_bytes(read(bytes, PRESENCE)?);
    let flags = u16::from_le_bytes(read(bytes, FLAGS)?);
    if u32::from_le_bytes(read(bytes, TOTAL)?) as usize != bytes.len()
        || u16::from_le_bytes(read(bytes, PROFILE_AT)?) != PROFILE
        || presence & !(SOURCE_ALIAS | WHERE) != 0
        || flags & !(STAR | DISTINCT_ROW) != 0
        || u16::from_le_bytes(read(bytes, RESERVED)?) != 0
        || u16::from_le_bytes(read(bytes, TAIL_RESERVED)?) != 0
    {
        return Err(Error::InvalidRecord);
    }

    let before_length = u64::from_le_bytes(read(bytes, BEFORE_LENGTH)?);
    let query_id = i32::from_le_bytes(read(bytes, QUERY_ID)?);
    let source_id = i32::from_le_bytes(read(bytes, SOURCE_ID)?);
    let definition = u32::from_le_bytes(read(bytes, SOURCE_DEFINITION)?);
    identity(before_length, query_id, source_id, definition)?;
    let date = LegacyDateTime::from_bits(u64::from_le_bytes(read(bytes, DATE)?))
        .map_err(|_| Error::InvalidRecord)?;
    let parameters = u32::from_le_bytes(read(bytes, PARAMETERS)?) as usize;
    let targets = u32::from_le_bytes(read(bytes, TARGETS)?) as usize;
    if (flags & STAR != 0) != (targets == 0) {
        return Err(Error::InvalidRecord);
    }

    let mut cursor = HEADER;
    let name = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, NAME_LENGTH)?) as usize,
    )?;
    let table = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, TABLE_LENGTH)?) as usize,
    )?;
    let alias = optional(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, ALIAS_LENGTH)?) as usize,
        presence & SOURCE_ALIAS != 0,
    )?;
    for value in [Some(name), Some(table), alias].into_iter().flatten() {
        validation::name(value, budget, cancelled).map_err(data_error)?;
    }

    let minimum = parameters
        .checked_mul(PARAMETER_HEADER)
        .and_then(|bytes| bytes.checked_add(targets.checked_mul(TARGET_HEADER)?))
        .ok_or(Error::InvalidRecord)?;
    if minimum > bytes.len() - cursor {
        return Err(Error::InvalidRecord);
    }
    let rows = BASE_DELETE_FRAGMENT_COUNT
        .checked_add(parameters)
        .and_then(|count| count.checked_add(targets))
        .and_then(|count| count.checked_add(usize::from(presence & WHERE != 0)))
        .ok_or(Error::InvalidRecord)?;
    u32::try_from(rows).map_err(|_| Error::InvalidRecord)?;

    let parameters_at = cursor;
    for position in 0..parameters {
        let current = body::parameter(bytes, cursor, budget, cancelled).map_err(parameter_error)?;
        let mut previous_at = parameters_at;
        for _ in 0..position {
            let previous =
                body::parameter(bytes, previous_at, budget, cancelled).map_err(parameter_error)?;
            budget.charge(
                Resource::Steps,
                previous.name.len().max(current.name.len()) as u64,
            )?;
            if NameComparison::AsciiInsensitive.equals(previous.name, current.name) {
                return Err(Error::InvalidRecord);
            }
            previous_at = previous.end;
        }
        cursor = current.end;
    }

    let targets_at = cursor;
    for _ in 0..targets {
        cursor = target(bytes, cursor, budget, cancelled)?.1;
    }

    let selection = optional(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, WHERE_LENGTH)?) as usize,
        presence & WHERE != 0,
    )?;
    if let Some(value) = selection {
        validation::expression(value, budget, cancelled).map_err(data_error)?;
    }
    if cursor != bytes.len() {
        return Err(Error::InvalidRecord);
    }

    Ok(Frame {
        name,
        table,
        alias,
        selection,
        flags,
        parameters,
        parameters_at,
        targets,
        targets_at,
        date,
        before_length,
        binding: read(bytes, BINDING)?,
        query_id,
        source_id,
        definition,
    })
}

fn target<'a>(
    bytes: &'a [u8],
    at: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(&'a str, usize), Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Rows, 1)?;
    let mut cursor = at
        .checked_add(TARGET_HEADER)
        .filter(|end| *end <= bytes.len())
        .ok_or(Error::InvalidRecord)?;
    if u32::from_le_bytes(read(bytes, at + size_of::<u32>())?) != 0 {
        return Err(Error::InvalidRecord);
    }
    let value = text(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, at)?) as usize,
    )?;
    validation::expression(value, budget, cancelled).map_err(data_error)?;
    Ok((value, cursor))
}

fn vector<T>(
    count: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<T>, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(count as u64, size_of::<T>() as u64)?;
    let mut values = Vec::new();
    values
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    Ok(values)
}

fn own(
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(text.len() as u64, 1)?;
    budget.charge(Resource::Steps, text.len() as u64)?;
    // NO_CLONE: The immutable declaration must outlive this borrowed wire frame
    // and moves its leaves into fresh reconstruction without another payload copy.
    let mut value = String::new();
    value
        .try_reserve_exact(text.len())
        .map_err(|_| InspectError::Allocation)?;
    value.push_str(text);
    Ok(value)
}

fn own_optional(
    text: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, Error> {
    text.map(|value| own(value, budget, cancelled)).transpose()
}
