//! Complete borrowed preflight before allocating any owned UPDATE leaves.
use super::{
    Data, Error, Original, data_error, identity,
    layout::{
        ASSIGNMENT_HEADER, BEFORE_LENGTH, BINDING, BODY_KIND, DATE, Format, GROUPS, HAVING_LENGTH,
        PARAMETER_HEADER, PREDICATE, PRESENCE, PROFILE_AT, QUERY_ID, SORTS, SOURCE_ALIAS,
        SOURCE_DEFINITION, SOURCE_ID, TOP, TOTAL, UPDATE_KIND, WHERE,
    },
    optional, parameter_error, read, text,
};
use crate::{
    InspectError, NativeSelectQueryParameter, NativeUpdateQueryAssignment,
    NativeUpdateQueryDeclaration, QueryAttribute,
    header::check,
    queries::{select::validation, update::validation as update_validation},
    transaction::intent::select_original::body,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_schema::NameComparison;

const BASE_ROWS: usize = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Table,
    QueryAttribute::End,
]
.len();

struct Frame<'a> {
    name: &'a str,
    table: &'a str,
    alias: Option<&'a str>,
    selection: Option<&'a str>,
    parameters: usize,
    parameters_at: usize,
    assignments: usize,
    assignments_at: usize,
    date: LegacyDateTime,
    before_length: u64,
    binding: [u8; super::binding::DIGEST_BYTES],
    query_id: i32,
    source_id: i32,
    definition: u32,
}

pub(in crate::transaction::intent) fn decode<T: Original>(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<T, Error> {
    let frame = preflight::<T>(bytes, budget, cancelled)?;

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

    let mut assignments = vector(frame.assignments, budget, cancelled)?;
    cursor = frame.assignments_at;
    for _ in 0..frame.assignments {
        let (target, expression, end) = assignment(bytes, cursor, budget, cancelled)?;
        assignments.push(NativeUpdateQueryAssignment {
            target: own(target, budget, cancelled)?,
            expression: own(expression, budget, cancelled)?,
        });
        cursor = end;
    }

    let declaration = NativeUpdateQueryDeclaration {
        name: own(frame.name, budget, cancelled)?,
        table: own(frame.table, budget, cancelled)?,
        source_alias: own_optional(frame.alias, budget, cancelled)?,
        parameters,
        assignments,
        selection: own_optional(frame.selection, budget, cancelled)?,
        captured_at: frame.date,
    };

    check(budget, cancelled)?;
    Ok(T::from_data(Data {
        declaration,
        native_id: frame.query_id,
        source_id: frame.source_id,
        source_definition: frame.definition,
        before_length: frame.before_length,
        before_binding: frame.binding,
    }))
}

fn preflight<'a, T: Original>(
    bytes: &'a [u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Frame<'a>, Error> {
    check(budget, cancelled)?;
    let layout = T::FORMAT.layout();
    if bytes.len() < layout.header
        || u32::try_from(bytes.len()).is_err()
        || bytes.get(..T::PREFIX.len()) != Some(T::PREFIX)
    {
        return Err(Error::InvalidRecord);
    }
    if bytes.get(..T::MAGIC.len()) != Some(T::MAGIC) {
        return Err(Error::UnsupportedVersion);
    }

    budget.charge(Resource::Steps, bytes.len() as u64)?;
    let presence = u16::from_le_bytes(read(bytes, PRESENCE)?);
    if u32::from_le_bytes(read(bytes, TOTAL)?) as usize != bytes.len()
        || u16::from_le_bytes(read(bytes, PROFILE_AT)?) != T::PROFILE
        || presence & !(SOURCE_ALIAS | WHERE) != 0
        || u16::from_le_bytes(read(bytes, layout.reserved)?) != 0
    {
        return Err(Error::InvalidRecord);
    }

    if matches!(T::FORMAT, Format::Definition)
        && (u16::from_le_bytes(read(bytes, PREDICATE)?) != 0
            || u16::from_le_bytes(read(bytes, BODY_KIND)?) != UPDATE_KIND
            || u32::from_le_bytes(read(bytes, TOP)?) != 0
            || u32::from_le_bytes(read(bytes, GROUPS)?) != 0
            || u32::from_le_bytes(read(bytes, SORTS)?) != 0
            || u32::from_le_bytes(read(bytes, HAVING_LENGTH)?) != 0)
    {
        return Err(Error::InvalidRecord);
    }

    let before_length = u64::from_le_bytes(read(bytes, BEFORE_LENGTH)?);
    let query_id = i32::from_le_bytes(read(bytes, QUERY_ID)?);
    let source_id = i32::from_le_bytes(read(bytes, SOURCE_ID)?);
    let definition = u32::from_le_bytes(read(bytes, SOURCE_DEFINITION)?);
    identity::<T>(before_length, query_id, source_id, definition)?;
    let date = LegacyDateTime::from_bits(u64::from_le_bytes(read(bytes, DATE)?))
        .map_err(|_| Error::InvalidRecord)?;
    let parameters = u32::from_le_bytes(read(bytes, layout.parameters)?) as usize;
    let assignments = u32::from_le_bytes(read(bytes, layout.assignments)?) as usize;
    let mut cursor = layout.header;
    let name = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, layout.name_length)?) as usize,
    )?;
    let table = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, layout.table_length)?) as usize,
    )?;
    let alias = optional(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, layout.alias_length)?) as usize,
        presence & SOURCE_ALIAS != 0,
    )?;
    for name in [Some(name), Some(table), alias].into_iter().flatten() {
        validation::name(name, budget, cancelled).map_err(data_error)?;
    }
    let minimum = parameters
        .checked_mul(PARAMETER_HEADER)
        .and_then(|n| n.checked_add(assignments.checked_mul(ASSIGNMENT_HEADER)?))
        .ok_or(Error::InvalidRecord)?;
    if assignments == 0 || minimum > bytes.len() - cursor {
        return Err(Error::InvalidRecord);
    }
    let rows = BASE_ROWS
        .checked_add(parameters)
        .and_then(|n| n.checked_add(assignments))
        .and_then(|n| n.checked_add(usize::from(presence & WHERE != 0)))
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

    let assignments_at = cursor;
    for _ in 0..assignments {
        cursor = assignment(bytes, cursor, budget, cancelled)?.2;
    }

    let selection = optional(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, layout.where_length)?) as usize,
        presence & WHERE != 0,
    )?;
    if let Some(selection) = selection {
        validation::expression(selection, budget, cancelled).map_err(data_error)?;
    }
    if cursor != bytes.len() {
        return Err(Error::InvalidRecord);
    }

    Ok(Frame {
        name,
        table,
        alias,
        selection,
        parameters,
        parameters_at,
        assignments,
        assignments_at,
        date,
        before_length,
        binding: read(bytes, BINDING)?,
        query_id,
        source_id,
        definition,
    })
}

fn assignment<'a>(
    bytes: &'a [u8],
    at: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(&'a str, &'a str, usize), Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Rows, 1)?;
    let mut cursor = at
        .checked_add(ASSIGNMENT_HEADER)
        .filter(|end| *end <= bytes.len())
        .ok_or(Error::InvalidRecord)?;
    if u16::from_le_bytes(read(bytes, at + size_of::<u16>())?) != 0 {
        return Err(Error::InvalidRecord);
    }
    let target = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at)?) as usize,
    )?;
    let expression = text(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, at + 2 * size_of::<u16>())?) as usize,
    )?;
    update_validation::target(target, budget, cancelled).map_err(data_error)?;
    validation::expression(expression, budget, cancelled).map_err(data_error)?;
    Ok((target, expression, cursor))
}

fn vector<T>(
    count: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<T>, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(count as u64, size_of::<T>() as u64)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    Ok(result)
}

fn own(
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(text.len() as u64, 1)?;
    budget.charge(Resource::Steps, text.len() as u64)?;
    // NO_CLONE: The immutable original must outlive the borrowed wire buffer;
    // its semantic leaves move into fresh reconstruction without further copies.
    let mut result = String::new();
    result
        .try_reserve_exact(text.len())
        .map_err(|_| InspectError::Allocation)?;
    result.push_str(text);
    Ok(result)
}

fn own_optional(
    text: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, Error> {
    text.map(|text| own(text, budget, cancelled)).transpose()
}
