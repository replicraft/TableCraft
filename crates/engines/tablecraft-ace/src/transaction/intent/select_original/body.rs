//! Borrowed role records and their reusable declaration-data grammar.
use super::{Error, declaration_error, layout::*, read};
use crate::{
    LocalSelectField, SelectQueryDistinct, SelectQueryParameterType, SelectQueryPredicate,
    SelectQueryProjection, SelectQueryTop,
    format::data_type,
    header::check,
    queries::{select::validation, select_flags},
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const VALUE_TAG: u8 = select_flags::VALUE_PARAMETER as u8;
const PARAMETER_FLAGS_AT: usize = size_of::<u16>();
const PARAMETER_LENGTH_AT: usize = PARAMETER_FLAGS_AT + size_of::<u16>();
const PARAMETER_NAME_AT: usize = PARAMETER_LENGTH_AT + size_of::<u32>();
const PARAMETER_RESERVED_AT: usize = PARAMETER_NAME_AT + size_of::<u16>();
const PROJECTION_KIND_AT: usize = size_of::<u16>();
const PROJECTION_FLAGS_AT: usize = PROJECTION_KIND_AT + size_of::<u8>();
const PROJECTION_LENGTH_AT: usize = PROJECTION_FLAGS_AT + size_of::<u8>();
const PROJECTION_QUALIFIER_AT: usize = PROJECTION_LENGTH_AT + size_of::<u32>();
const PROJECTION_ALIAS_AT: usize = PROJECTION_QUALIFIER_AT + size_of::<u16>();
const PROJECTION_RESERVED_AT: usize = PROJECTION_ALIAS_AT + size_of::<u16>();
const SORT_DIRECTION_AT: usize = size_of::<u32>();
const SORT_RESERVED_AT: usize = SORT_DIRECTION_AT + size_of::<u16>();

pub(in crate::transaction::intent) struct Parameter<'a> {
    pub name: &'a str,
    pub data_type: SelectQueryParameterType,
    pub end: usize,
}

pub(super) struct Projection<'a> {
    pub value: SelectQueryProjection<'a>,
    pub number: Option<u16>,
    pub end: usize,
}

pub(super) struct Sort<'a> {
    pub expression: &'a str,
    pub descending: bool,
    pub end: usize,
}

pub(super) fn predicate(flags: u16, count: u32) -> Result<SelectQueryPredicate, Error> {
    let distinct = select_flags::DISTINCT as u16;
    let distinct_row = select_flags::DISTINCT_ROW as u16;
    let top = select_flags::TOP as u16;
    let percent = select_flags::PERCENT as u16;
    if flags & !(distinct | distinct_row | top | percent) != 0
        || flags & (distinct | distinct_row) == (distinct | distinct_row)
        || flags & top == 0 && (flags & percent != 0 || count != 0)
    {
        return Err(Error::InvalidRecord);
    }

    let value = SelectQueryPredicate {
        distinct: if flags & distinct != 0 {
            SelectQueryDistinct::Distinct
        } else if flags & distinct_row != 0 {
            SelectQueryDistinct::DistinctRow
        } else {
            SelectQueryDistinct::All
        },
        top: (flags & top != 0).then_some(SelectQueryTop {
            count,
            percent: flags & percent != 0,
        }),
    };
    validation::predicate(value).map_err(declaration_error)?;
    Ok(value)
}

pub(super) fn flags(predicate: SelectQueryPredicate) -> u16 {
    let mut value = match predicate.distinct {
        SelectQueryDistinct::All => 0,
        SelectQueryDistinct::Distinct => select_flags::DISTINCT,
        SelectQueryDistinct::DistinctRow => select_flags::DISTINCT_ROW,
    };
    if let Some(top) = predicate.top {
        value |= select_flags::TOP;
        if top.percent {
            value |= select_flags::PERCENT;
        }
    }
    value as u16
}

pub(in crate::transaction::intent) fn parameter_tag(
    value: SelectQueryParameterType,
) -> (u16, Option<u32>) {
    let (tag, length) = match value {
        SelectQueryParameterType::Value => (select_flags::VALUE_PARAMETER as u8, None),
        SelectQueryParameterType::Boolean => (data_type::BOOLEAN, None),
        SelectQueryParameterType::Byte => (data_type::BYTE, None),
        SelectQueryParameterType::Int16 => (data_type::INT16, None),
        SelectQueryParameterType::Int32 => (data_type::INT32, None),
        SelectQueryParameterType::Currency => (data_type::CURRENCY, None),
        SelectQueryParameterType::Single => (data_type::SINGLE, None),
        SelectQueryParameterType::Double => (data_type::DOUBLE, None),
        SelectQueryParameterType::DateTime => (data_type::DATE_TIME, None),
        SelectQueryParameterType::Binary => (data_type::SHORT_BINARY, None),
        SelectQueryParameterType::Text { length } => (data_type::SHORT_TEXT, length),
        SelectQueryParameterType::LongBinary => (data_type::OLE, None),
        SelectQueryParameterType::Guid => (data_type::GUID, None),
    };
    (u16::from(tag), length)
}

pub(in crate::transaction::intent) fn parameter<'a>(
    bytes: &'a [u8],
    at: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Parameter<'a>, Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Rows, 1)?;
    let mut cursor = end(bytes, at, PARAMETER_HEADER)?;
    let tag = u16::from_le_bytes(read(bytes, at)?);
    let flags = u16::from_le_bytes(read(bytes, at + PARAMETER_FLAGS_AT)?);
    let length = u32::from_le_bytes(read(bytes, at + PARAMETER_LENGTH_AT)?);
    if flags & !TEXT_LENGTH != 0
        || u16::from_le_bytes(read(bytes, at + PARAMETER_RESERVED_AT)?) != 0
        || (flags & TEXT_LENGTH != 0) != (length != 0)
    {
        return Err(Error::InvalidRecord);
    }

    let extra = (flags & TEXT_LENGTH != 0).then_some(length);
    let tag = u8::try_from(tag).map_err(|_| Error::InvalidRecord)?;
    let data_type = match tag {
        VALUE_TAG => SelectQueryParameterType::Value,
        data_type::BOOLEAN => SelectQueryParameterType::Boolean,
        data_type::BYTE => SelectQueryParameterType::Byte,
        data_type::INT16 => SelectQueryParameterType::Int16,
        data_type::INT32 => SelectQueryParameterType::Int32,
        data_type::CURRENCY => SelectQueryParameterType::Currency,
        data_type::SINGLE => SelectQueryParameterType::Single,
        data_type::DOUBLE => SelectQueryParameterType::Double,
        data_type::DATE_TIME => SelectQueryParameterType::DateTime,
        data_type::SHORT_BINARY => SelectQueryParameterType::Binary,
        data_type::SHORT_TEXT => SelectQueryParameterType::Text { length: extra },
        data_type::OLE => SelectQueryParameterType::LongBinary,
        data_type::GUID => SelectQueryParameterType::Guid,
        _ => return Err(Error::InvalidRecord),
    };
    if extra.is_some() && !matches!(data_type, SelectQueryParameterType::Text { .. }) {
        return Err(Error::InvalidRecord);
    }

    let name = text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at + PARAMETER_NAME_AT)?) as usize,
    )?;
    validation::parameter(name, data_type, budget, cancelled).map_err(declaration_error)?;
    Ok(Parameter {
        name,
        data_type,
        end: cursor,
    })
}

pub(super) fn projection<'a>(
    bytes: &'a [u8],
    at: usize,
    source: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Projection<'a>, Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Rows, 1)?;
    let mut cursor = end(bytes, at, PROJECTION_HEADER)?;
    let number = u16::from_le_bytes(read(bytes, at)?);
    let kind = read::<1>(bytes, at + PROJECTION_KIND_AT)?[0];
    let flags = read::<1>(bytes, at + PROJECTION_FLAGS_AT)?[0];
    if flags & !(QUALIFIER | OUTPUT_ALIAS) != 0
        || u32::from_le_bytes(read(bytes, at + PROJECTION_RESERVED_AT)?) != 0
    {
        return Err(Error::InvalidRecord);
    }

    let body = text(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, at + PROJECTION_LENGTH_AT)?) as usize,
    )?;
    let qualifier = optional(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at + PROJECTION_QUALIFIER_AT)?) as usize,
        flags & QUALIFIER != 0,
    )?;
    let alias = optional(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at + PROJECTION_ALIAS_AT)?) as usize,
        flags & OUTPUT_ALIAS != 0,
    )?;
    let (value, number) = match kind {
        FIELD => (
            SelectQueryProjection::Field(LocalSelectField {
                name: body,
                qualifier,
                alias,
            }),
            Some(number),
        ),
        WILDCARD if body.is_empty() && number == 0 && alias.is_none() => {
            (SelectQueryProjection::Wildcard { qualifier }, None)
        }
        EXPRESSION if number == 0 && qualifier.is_none() => (
            SelectQueryProjection::Expression {
                expression: body,
                alias,
            },
            None,
        ),
        _ => return Err(Error::InvalidRecord),
    };
    validation::projection(value, source, budget, cancelled).map_err(declaration_error)?;
    Ok(Projection {
        value,
        number,
        end: cursor,
    })
}

pub(super) fn group<'a>(
    bytes: &'a [u8],
    at: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(&'a str, usize), Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Rows, 1)?;
    let mut cursor = end(bytes, at, GROUP_HEADER)?;
    if u32::from_le_bytes(read(bytes, at + size_of::<u32>())?) != 0 {
        return Err(Error::InvalidRecord);
    }

    let expression = text(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, at)?) as usize,
    )?;
    validation::expression(expression, budget, cancelled).map_err(declaration_error)?;
    Ok((expression, cursor))
}

pub(super) fn sort<'a>(
    bytes: &'a [u8],
    at: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Sort<'a>, Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Rows, 1)?;
    let mut cursor = end(bytes, at, SORT_HEADER)?;
    let direction = u16::from_le_bytes(read(bytes, at + SORT_DIRECTION_AT)?);
    if direction > 1 || u16::from_le_bytes(read(bytes, at + SORT_RESERVED_AT)?) != 0 {
        return Err(Error::InvalidRecord);
    }

    let expression = text(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, at)?) as usize,
    )?;
    validation::expression(expression, budget, cancelled).map_err(declaration_error)?;
    Ok(Sort {
        expression,
        descending: direction != 0,
        end: cursor,
    })
}

pub(super) fn text<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    length: usize,
) -> Result<&'a str, Error> {
    let end = end(bytes, *cursor, length)?;
    let value = std::str::from_utf8(bytes.get(*cursor..end).ok_or(Error::InvalidRecord)?)
        .map_err(|_| Error::InvalidRecord)?;
    *cursor = end;
    Ok(value)
}

pub(super) fn optional<'a>(
    bytes: &'a [u8],
    cursor: &mut usize,
    length: usize,
    present: bool,
) -> Result<Option<&'a str>, Error> {
    if present != (length != 0) {
        return Err(Error::InvalidRecord);
    }

    if present {
        Ok(Some(text(bytes, cursor, length)?))
    } else {
        Ok(None)
    }
}

fn end(bytes: &[u8], at: usize, length: usize) -> Result<usize, Error> {
    at.checked_add(length)
        .filter(|end| *end <= bytes.len())
        .ok_or(Error::InvalidRecord)
}
