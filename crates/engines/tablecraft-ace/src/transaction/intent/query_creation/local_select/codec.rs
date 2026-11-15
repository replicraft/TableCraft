//! Complete borrowed TCQC2 framing before names or projection lists are allocated.
use super::{
    LocalSelectQueryCreationIntentError as Error, NativeLocalSelectQueryCreationIntent as Intent,
    binding,
};
use crate::{
    InspectError, NativeLocalSelectProjection, NativeLocalSelectProjectionKind as Kind,
    header::check, identifier,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_schema::NameComparison;

const MAGIC: &[u8; 8] = b"TCQC0002";
const PREFIX: &[u8; 4] = b"TCQC";
const PROFILE: u16 = 2;
const HEADER: usize = 88;
const FIELD_HEADER: usize = 12;
const SOURCE_ALIAS: u16 = 1;
const QUALIFIER: u16 = 1;
const OUTPUT_ALIAS: u16 = 2;
const WILDCARD: u16 = 4;
const MAX_NAME_BYTES: usize = identifier::MAX_NAME_UNITS * char::MAX.len_utf8();

struct Frame<'a> {
    name: &'a str,
    table: &'a str,
    alias: Option<&'a str>,
    fields_at: usize,
    count: usize,
    captured_at: LegacyDateTime,
    query_id: i32,
    source_id: i32,
    source_definition: u32,
    before_length: u64,
    binding: [u8; binding::DIGEST_BYTES],
}

struct Projection<'a> {
    name: Option<&'a str>,
    qualifier: Option<&'a str>,
    alias: Option<&'a str>,
    number: Option<u16>,
    end: usize,
}

pub(super) fn validate(
    intent: &Intent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    identity(
        intent.before_length,
        intent.native_id,
        intent.source_id,
        intent.source_definition,
    )?;
    if intent.projections.is_empty()
        || intent.projections.len() != intent.numbers.len()
        || u32::try_from(intent.projections.len()).is_err()
    {
        return Err(Error::InvalidRecord);
    }

    name(&intent.name, budget, cancelled)?;
    name(&intent.table, budget, cancelled)?;
    if let Some(alias) = &intent.source_alias {
        name(alias, budget, cancelled)?;
    }
    let source = intent.source_alias.as_deref().unwrap_or(&intent.table);
    for (projection, &number) in intent.projections.iter().zip(&intent.numbers) {
        check(budget, cancelled)?;
        budget.charge(Resource::Rows, 1)?;
        match (projection.kind(), projection.name(), number) {
            (Kind::Field, Some(field), Some(_)) if field != "*" => name(field, budget, cancelled)?,
            (Kind::Wildcard, None, None) if projection.alias().is_none() => {}
            _ => return Err(Error::InvalidRecord),
        }
        qualifier(projection.qualifier(), source, budget, cancelled)?;
        if let Some(alias) = projection.alias() {
            name(alias, budget, cancelled)?;
        }
    }
    Ok(())
}

fn identity(before: u64, query: i32, source: i32, definition: u32) -> Result<(), Error> {
    binding::retained_length(before)?;
    if !(i32::MIN + 1..0).contains(&query)
        || source == query
        || definition == 0
        || u64::from(definition)
            .checked_mul(crate::format::page::PAGE_BYTES as u64)
            .is_none_or(|offset| offset >= before)
    {
        return Err(Error::InvalidRecord);
    }
    Ok(())
}

pub(super) fn encode(
    intent: &Intent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    validate(intent, budget, cancelled)?;
    let mut length = HEADER
        .checked_add(intent.name.len())
        .and_then(|value| value.checked_add(intent.table.len()))
        .and_then(|value| value.checked_add(intent.source_alias.as_ref().map_or(0, String::len)))
        .ok_or(Error::InvalidRecord)?;
    for field in &intent.projections {
        check(budget, cancelled)?;
        length = length
            .checked_add(FIELD_HEADER)
            .and_then(|value| value.checked_add(field.name().map_or(0, str::len)))
            .and_then(|value| value.checked_add(field.qualifier().map_or(0, str::len)))
            .and_then(|value| value.checked_add(field.alias().map_or(0, str::len)))
            .ok_or(Error::InvalidRecord)?;
    }
    let total = u32::try_from(length).map_err(|_| Error::InvalidRecord)?;
    budget.charge_allocation(length as u64, 1)?;
    budget.charge(Resource::Steps, length as u64)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| InspectError::Allocation)?;
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&total.to_le_bytes());
    bytes.extend_from_slice(&PROFILE.to_le_bytes());
    bytes.extend_from_slice(&u16::from(intent.source_alias.is_some()).to_le_bytes());
    bytes.extend_from_slice(&intent.before_length.to_le_bytes());
    bytes.extend_from_slice(&intent.before_binding);
    bytes.extend_from_slice(&intent.native_id.to_le_bytes());
    bytes.extend_from_slice(&intent.source_id.to_le_bytes());
    bytes.extend_from_slice(&intent.source_definition.to_le_bytes());
    bytes.extend_from_slice(&intent.captured_at.to_bits().to_le_bytes());
    bytes.extend_from_slice(&(intent.projections.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(intent.name.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&(intent.table.len() as u16).to_le_bytes());
    bytes.extend_from_slice(
        &(intent.source_alias.as_ref().map_or(0, String::len) as u16).to_le_bytes(),
    );
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(intent.name.as_bytes());
    bytes.extend_from_slice(intent.table.as_bytes());
    if let Some(alias) = &intent.source_alias {
        bytes.extend_from_slice(alias.as_bytes());
    }
    for (field, &number) in intent.projections.iter().zip(&intent.numbers) {
        check(budget, cancelled)?;
        let mut flags = 0;
        if field.qualifier().is_some() {
            flags |= QUALIFIER;
        }
        if field.alias().is_some() {
            flags |= OUTPUT_ALIAS;
        }
        if field.kind() == Kind::Wildcard {
            flags |= WILDCARD;
        }
        bytes.extend_from_slice(&number.unwrap_or(0).to_le_bytes());
        bytes.extend_from_slice(&flags.to_le_bytes());
        for text in [field.name(), field.qualifier(), field.alias()] {
            bytes.extend_from_slice(&(text.map_or(0, str::len) as u16).to_le_bytes());
        }
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        for text in [field.name(), field.qualifier(), field.alias()]
            .into_iter()
            .flatten()
        {
            bytes.extend_from_slice(text.as_bytes());
        }
    }
    check(budget, cancelled)?;
    Ok(bytes)
}

pub(super) fn decode(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Intent, Error> {
    let frame = preflight(bytes, budget, cancelled)?;
    budget.charge_allocation(
        frame.count as u64,
        size_of::<NativeLocalSelectProjection>() as u64,
    )?;
    budget.charge_allocation(frame.count as u64, size_of::<Option<u16>>() as u64)?;
    let mut fields = Vec::new();
    let mut numbers = Vec::new();
    fields
        .try_reserve_exact(frame.count)
        .map_err(|_| InspectError::Allocation)?;
    numbers
        .try_reserve_exact(frame.count)
        .map_err(|_| InspectError::Allocation)?;
    let mut cursor = frame.fields_at;
    let source = frame.alias.unwrap_or(frame.table);
    for _ in 0..frame.count {
        let field = projection(bytes, cursor, source, budget, cancelled)?;
        // NO_CLONE: The decoded semantic owner outlives the caller's wire buffer;
        // only fully preflighted names become independently owned declaration data.
        let qualifier = field
            .qualifier
            .map(|text| own(text, budget, cancelled))
            .transpose()?;
        let captured = if let Some(name) = field.name {
            NativeLocalSelectProjection::field(
                own(name, budget, cancelled)?,
                qualifier,
                field
                    .alias
                    .map(|text| own(text, budget, cancelled))
                    .transpose()?,
            )
        } else {
            NativeLocalSelectProjection::wildcard(qualifier)
        };
        fields.push(captured);
        numbers.push(field.number);
        cursor = field.end;
    }
    Ok(Intent {
        name: own(frame.name, budget, cancelled)?,
        table: own(frame.table, budget, cancelled)?,
        source_alias: frame
            .alias
            .map(|text| own(text, budget, cancelled))
            .transpose()?,
        projections: fields,
        numbers,
        captured_at: frame.captured_at,
        native_id: frame.query_id,
        source_id: frame.source_id,
        source_definition: frame.source_definition,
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
    if bytes.len() < HEADER || u32::try_from(bytes.len()).is_err() || bytes.get(..4) != Some(PREFIX)
    {
        return Err(Error::InvalidRecord);
    }
    if bytes.get(..8) != Some(MAGIC) {
        return Err(Error::UnsupportedVersion);
    }

    budget.charge(Resource::Steps, bytes.len() as u64)?;
    let flags = u16::from_le_bytes(read(bytes, 14)?);
    if u32::from_le_bytes(read(bytes, 8)?) as usize != bytes.len()
        || u16::from_le_bytes(read(bytes, 12)?) != PROFILE
        || flags & !SOURCE_ALIAS != 0
        || u16::from_le_bytes(read(bytes, 86)?) != 0
    {
        return Err(Error::InvalidRecord);
    }
    let before_length = u64::from_le_bytes(read(bytes, 16)?);
    let query_id = i32::from_le_bytes(read(bytes, 56)?);
    let source_id = i32::from_le_bytes(read(bytes, 60)?);
    let source_definition = u32::from_le_bytes(read(bytes, 64)?);
    identity(before_length, query_id, source_id, source_definition)?;
    let captured_at = LegacyDateTime::from_bits(u64::from_le_bytes(read(bytes, 68)?))
        .map_err(|_| Error::InvalidRecord)?;
    let count = u32::from_le_bytes(read(bytes, 76)?) as usize;
    let mut cursor = HEADER;
    let name = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, 80)?) as usize,
        true,
        budget,
        cancelled,
    )?
    .ok_or(Error::InvalidRecord)?;
    let table = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, 82)?) as usize,
        true,
        budget,
        cancelled,
    )?
    .ok_or(Error::InvalidRecord)?;
    let alias = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, 84)?) as usize,
        flags & SOURCE_ALIAS != 0,
        budget,
        cancelled,
    )?;
    if count == 0
        || count
            .checked_mul(FIELD_HEADER)
            .is_none_or(|minimum| minimum > bytes.len() - cursor)
    {
        return Err(Error::InvalidRecord);
    }
    let fields_at = cursor;
    for _ in 0..count {
        budget.charge(Resource::Rows, 1)?;
        cursor = projection(bytes, cursor, alias.unwrap_or(table), budget, cancelled)?.end;
    }
    if cursor != bytes.len() {
        return Err(Error::InvalidRecord);
    }
    Ok(Frame {
        name,
        table,
        alias,
        fields_at,
        count,
        captured_at,
        query_id,
        source_id,
        source_definition,
        before_length,
        binding: read(bytes, 24)?,
    })
}

fn projection<'a>(
    bytes: &'a [u8],
    at: usize,
    source: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Projection<'a>, Error> {
    check(budget, cancelled)?;
    let mut cursor = at
        .checked_add(FIELD_HEADER)
        .filter(|value| *value <= bytes.len())
        .ok_or(Error::InvalidRecord)?;
    let number = u16::from_le_bytes(read(bytes, at)?);
    let flags = u16::from_le_bytes(read(bytes, at + 2)?);
    if flags & !(QUALIFIER | OUTPUT_ALIAS | WILDCARD) != 0
        || u16::from_le_bytes(read(bytes, at + 10)?) != 0
    {
        return Err(Error::InvalidRecord);
    }
    let wildcard = flags & WILDCARD != 0;
    let name = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at + 4)?) as usize,
        !wildcard,
        budget,
        cancelled,
    )?;
    let qualifier = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at + 6)?) as usize,
        flags & QUALIFIER != 0,
        budget,
        cancelled,
    )?;
    let alias = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at + 8)?) as usize,
        flags & OUTPUT_ALIAS != 0,
        budget,
        cancelled,
    )?;
    if (wildcard && (number != 0 || alias.is_some())) || name == Some("*") {
        return Err(Error::InvalidRecord);
    }
    self::qualifier(qualifier, source, budget, cancelled)?;
    Ok(Projection {
        name,
        qualifier,
        alias,
        number: (!wildcard).then_some(number),
        end: cursor,
    })
}

fn qualifier(
    value: Option<&str>,
    source: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    if let Some(value) = value {
        name(value, budget, cancelled)?;
        budget.charge(Resource::Steps, value.len().max(source.len()) as u64)?;
        if !NameComparison::AsciiInsensitive.equals(value, source) {
            return Err(Error::InvalidRecord);
        }
    }
    Ok(())
}

fn text<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    length: usize,
    present: bool,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<&'a str>, Error> {
    if present != (length != 0) {
        return Err(Error::InvalidRecord);
    }
    if !present {
        return Ok(None);
    }
    let end = cursor.checked_add(length).ok_or(Error::InvalidRecord)?;
    let value = std::str::from_utf8(bytes.get(*cursor..end).ok_or(Error::InvalidRecord)?)
        .map_err(|_| Error::InvalidRecord)?;
    name(value, budget, cancelled)?;
    *cursor = end;
    Ok(Some(value))
}

fn name(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    if value.len() > MAX_NAME_BYTES || !identifier::valid_name(value, budget, cancelled)? {
        return Err(Error::InvalidRecord);
    }
    Ok(())
}

fn own(
    value: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(value.len() as u64, 1)?;
    budget.charge(Resource::Steps, value.len() as u64)?;
    let mut text = String::new();
    text.try_reserve_exact(value.len())
        .map_err(|_| InspectError::Allocation)?;
    text.push_str(value);
    Ok(text)
}

fn read<const N: usize>(bytes: &[u8], at: usize) -> Result<[u8; N], Error> {
    bytes
        .get(at..at.checked_add(N).ok_or(Error::InvalidRecord)?)
        .ok_or(Error::InvalidRecord)?
        .try_into()
        .map_err(|_| Error::InvalidRecord)
}
