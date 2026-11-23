//! Validate every borrowed role and trailing byte before allocating owned data.
use super::{Data, Error, Original, binding, body, declaration_error, identity, layout::*, read};
use crate::{
    InspectError, LocalSelectField, NativeLocalSelectProjection, NativeSelectQueryDeclaration,
    NativeSelectQueryParameter, NativeSelectQueryProjection, NativeSelectQuerySort,
    SelectQueryPredicate, SelectQueryProjection, header::check, queries::select::validation,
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
    predicate: SelectQueryPredicate,
    parameters: usize,
    parameters_at: usize,
    projections: usize,
    projections_at: usize,
    selection: Option<&'a str>,
    groups: usize,
    groups_at: usize,
    having: Option<&'a str>,
    sorts: usize,
    sorts_at: usize,
    captured_at: LegacyDateTime,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
    query_id: i32,
    source_id: i32,
    source_definition: u32,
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
        let parameter = body::parameter(bytes, cursor, budget, cancelled)?;
        parameters.push(NativeSelectQueryParameter {
            name: own(parameter.name, budget, cancelled)?,
            data_type: parameter.data_type,
        });
        cursor = parameter.end;
    }

    let mut projections = vector(frame.projections, budget, cancelled)?;
    let mut numbers = vector(frame.projections, budget, cancelled)?;
    cursor = frame.projections_at;
    let source = frame.alias.unwrap_or(frame.table);
    for _ in 0..frame.projections {
        let projection = body::projection(bytes, cursor, source, budget, cancelled)?;
        projections.push(match projection.value {
            SelectQueryProjection::Field(LocalSelectField {
                name,
                qualifier,
                alias,
            }) => NativeSelectQueryProjection::Source(NativeLocalSelectProjection::field(
                own(name, budget, cancelled)?,
                optional_own(qualifier, budget, cancelled)?,
                optional_own(alias, budget, cancelled)?,
            )),
            SelectQueryProjection::Wildcard { qualifier } => NativeSelectQueryProjection::Source(
                NativeLocalSelectProjection::wildcard(optional_own(qualifier, budget, cancelled)?),
            ),
            SelectQueryProjection::Expression { expression, alias } => {
                NativeSelectQueryProjection::Expression {
                    expression: own(expression, budget, cancelled)?,
                    alias: optional_own(alias, budget, cancelled)?,
                }
            }
        });
        numbers.push(projection.number);
        cursor = projection.end;
    }

    let mut groups = vector(frame.groups, budget, cancelled)?;
    cursor = frame.groups_at;
    for _ in 0..frame.groups {
        let (expression, end) = body::group(bytes, cursor, budget, cancelled)?;
        groups.push(own(expression, budget, cancelled)?);
        cursor = end;
    }

    let mut sorts = vector(frame.sorts, budget, cancelled)?;
    cursor = frame.sorts_at;
    for _ in 0..frame.sorts {
        let sort = body::sort(bytes, cursor, budget, cancelled)?;
        sorts.push(NativeSelectQuerySort {
            expression: own(sort.expression, budget, cancelled)?,
            descending: sort.descending,
        });
        cursor = sort.end;
    }

    let declaration = NativeSelectQueryDeclaration {
        name: own(frame.name, budget, cancelled)?,
        table: own(frame.table, budget, cancelled)?,
        source_alias: optional_own(frame.alias, budget, cancelled)?,
        predicate: frame.predicate,
        parameters,
        projections,
        selection: optional_own(frame.selection, budget, cancelled)?,
        group_by: groups,
        having: optional_own(frame.having, budget, cancelled)?,
        order_by: sorts,
        captured_at: frame.captured_at,
    };
    check(budget, cancelled)?;
    Ok(T::from_data(Data {
        declaration,
        numbers,
        native_id: frame.query_id,
        source_id: frame.source_id,
        source_definition: frame.source_definition,
        before_length: frame.before_length,
        before_binding: frame.before_binding,
    }))
}

fn preflight<'a, T: Original>(
    bytes: &'a [u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Frame<'a>, Error> {
    check(budget, cancelled)?;
    if bytes.len() < HEADER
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
        || presence & !(SOURCE_ALIAS | WHERE | HAVING) != 0
        || u16::from_le_bytes(read(bytes, RESERVED)?) != T::BODY_KIND
        || u16::from_le_bytes(read(bytes, TAIL_RESERVED)?) != 0
    {
        return Err(Error::InvalidRecord);
    }

    let before_length = u64::from_le_bytes(read(bytes, BEFORE_LENGTH)?);
    let query_id = i32::from_le_bytes(read(bytes, QUERY_ID)?);
    let source_id = i32::from_le_bytes(read(bytes, SOURCE_ID)?);
    let source_definition = u32::from_le_bytes(read(bytes, SOURCE_DEFINITION)?);
    identity::<T>(before_length, query_id, source_id, source_definition)?;
    let captured_at = LegacyDateTime::from_bits(u64::from_le_bytes(read(bytes, DATE)?))
        .map_err(|_| Error::InvalidRecord)?;
    let predicate = body::predicate(
        u16::from_le_bytes(read(bytes, PREDICATE)?),
        u32::from_le_bytes(read(bytes, TOP)?),
    )?;
    let parameters = u32::from_le_bytes(read(bytes, PARAMETERS)?) as usize;
    let projections = u32::from_le_bytes(read(bytes, PROJECTIONS)?) as usize;
    let groups = u32::from_le_bytes(read(bytes, GROUPS)?) as usize;
    let sorts = u32::from_le_bytes(read(bytes, SORTS)?) as usize;
    let mut cursor = HEADER;
    let name = body::text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, NAME_LENGTH)?) as usize,
    )?;
    let table = body::text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, TABLE_LENGTH)?) as usize,
    )?;
    let alias = body::optional(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, ALIAS_LENGTH)?) as usize,
        presence & SOURCE_ALIAS != 0,
    )?;
    validation::name(name, budget, cancelled).map_err(declaration_error)?;
    validation::name(table, budget, cancelled).map_err(declaration_error)?;
    if let Some(alias) = alias {
        validation::name(alias, budget, cancelled).map_err(declaration_error)?;
    }

    let minimum = [
        (parameters, PARAMETER_HEADER),
        (projections, PROJECTION_HEADER),
        (groups, GROUP_HEADER),
        (sorts, SORT_HEADER),
    ]
    .into_iter()
    .try_fold(0usize, |sum, (count, width)| {
        sum.checked_add(count.checked_mul(width)?)
    })
    .ok_or(Error::InvalidRecord)?;
    if projections == 0 || minimum > bytes.len() - cursor {
        return Err(Error::InvalidRecord);
    }
    // Native fragment count is representable independently of wire byte count.
    let base_rows = [
        crate::QueryAttribute::Start,
        crate::QueryAttribute::Type,
        crate::QueryAttribute::Flags,
        crate::QueryAttribute::Table,
        crate::QueryAttribute::End,
    ]
    .len();
    let rows = [
        parameters,
        projections,
        groups,
        sorts,
        usize::from(presence & WHERE != 0),
        usize::from(presence & HAVING != 0),
    ]
    .into_iter()
    .try_fold(base_rows, usize::checked_add)
    .ok_or(Error::InvalidRecord)?;
    u32::try_from(rows).map_err(|_| Error::InvalidRecord)?;
    let parameters_at = cursor;
    for position in 0..parameters {
        let current = body::parameter(bytes, cursor, budget, cancelled)?;
        let mut previous_at = parameters_at;
        for _ in 0..position {
            let previous = body::parameter(bytes, previous_at, budget, cancelled)?;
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

    let projections_at = cursor;
    for _ in 0..projections {
        cursor = body::projection(bytes, cursor, alias.unwrap_or(table), budget, cancelled)?.end;
    }

    let selection = body::optional(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, WHERE_LENGTH)?) as usize,
        presence & WHERE != 0,
    )?;
    if let Some(expression) = selection {
        validation::expression(expression, budget, cancelled).map_err(declaration_error)?;
    }

    let groups_at = cursor;
    for _ in 0..groups {
        cursor = body::group(bytes, cursor, budget, cancelled)?.1;
    }

    let having = body::optional(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, HAVING_LENGTH)?) as usize,
        presence & HAVING != 0,
    )?;
    if let Some(expression) = having {
        validation::expression(expression, budget, cancelled).map_err(declaration_error)?;
    }

    let sorts_at = cursor;
    for _ in 0..sorts {
        cursor = body::sort(bytes, cursor, budget, cancelled)?.end;
    }

    if cursor != bytes.len() {
        return Err(Error::InvalidRecord);
    }

    Ok(Frame {
        name,
        table,
        alias,
        predicate,
        parameters,
        parameters_at,
        projections,
        projections_at,
        selection,
        groups,
        groups_at,
        having,
        sorts,
        sorts_at,
        captured_at,
        before_length,
        before_binding: read(bytes, BINDING)?,
        query_id,
        source_id,
        source_definition,
    })
}

fn vector<T>(
    count: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<T>, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(count as u64, size_of::<T>() as u64)?;
    let mut value = Vec::new();
    value
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    Ok(value)
}

fn own(
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(text.len() as u64, 1)?;
    budget.charge(Resource::Steps, text.len() as u64)?;
    // NO_CLONE: The decoded original must outlive the borrowed wire buffer and
    // independently own its immutable semantic leaves for later reconstruction.
    let mut owned = String::new();
    owned
        .try_reserve_exact(text.len())
        .map_err(|_| InspectError::Allocation)?;
    owned.push_str(text);
    Ok(owned)
}

fn optional_own(
    text: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, Error> {
    text.map(|text| own(text, budget, cancelled)).transpose()
}
