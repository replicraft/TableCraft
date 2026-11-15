//! Shared encoding from validated nominal SELECT-original data.
use super::{Error, Original, body, layout::*, validate};
use crate::{
    InspectError, NativeLocalSelectProjectionKind, NativeSelectQueryProjection, header::check,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

struct Projection<'a> {
    kind: u8,
    number: u16,
    body: &'a str,
    qualifier: Option<&'a str>,
    alias: Option<&'a str>,
}

pub(in crate::transaction::intent) fn encode<T: Original>(
    original: &T,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    validate(original, budget, cancelled)?;
    let intent = original.view();
    let declaration = intent.declaration;
    let mut length = HEADER;
    for text in [
        Some(declaration.name()),
        Some(declaration.table()),
        declaration.source_alias(),
    ] {
        length = add(length, text.map_or(0, str::len))?;
    }

    for parameter in declaration.parameters() {
        check(budget, cancelled)?;
        length = add(add(length, PARAMETER_HEADER)?, parameter.name().len())?;
    }

    for (projection, number) in declaration.projections().iter().zip(intent.numbers) {
        check(budget, cancelled)?;
        let projection = parts(projection, *number)?;
        length = add(length, PROJECTION_HEADER)?;
        for text in [
            Some(projection.body),
            projection.qualifier,
            projection.alias,
        ]
        .into_iter()
        .flatten()
        {
            length = add(length, text.len())?;
        }
    }

    for text in [declaration.selection(), declaration.having()]
        .into_iter()
        .flatten()
    {
        length = add(length, text.len())?;
    }

    for group in declaration.group_by() {
        length = add(add(length, GROUP_HEADER)?, group.len())?;
    }

    for sort in declaration.order_by() {
        length = add(add(length, SORT_HEADER)?, sort.expression().len())?;
    }

    let total = u32::try_from(length).map_err(|_| Error::InvalidRecord)?;
    budget.charge_allocation(length as u64, 1)?;
    budget.charge(Resource::Steps, length as u64)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| InspectError::Allocation)?;
    let mut presence = 0_u16;
    if declaration.source_alias().is_some() {
        presence |= SOURCE_ALIAS;
    }
    if declaration.selection().is_some() {
        presence |= WHERE;
    }
    if declaration.having().is_some() {
        presence |= HAVING;
    }

    bytes.extend_from_slice(T::MAGIC);
    bytes.extend_from_slice(&total.to_le_bytes());
    bytes.extend_from_slice(&T::PROFILE.to_le_bytes());
    bytes.extend_from_slice(&presence.to_le_bytes());
    bytes.extend_from_slice(&intent.before_length.to_le_bytes());
    bytes.extend_from_slice(intent.before_binding);
    bytes.extend_from_slice(&intent.native_id.to_le_bytes());
    bytes.extend_from_slice(&intent.source_id.to_le_bytes());
    bytes.extend_from_slice(&intent.source_definition.to_le_bytes());
    bytes.extend_from_slice(&declaration.captured_at().to_bits().to_le_bytes());
    bytes.extend_from_slice(&body::flags(declaration.predicate()).to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(
        &declaration
            .predicate()
            .top
            .map_or(0, |top| top.count)
            .to_le_bytes(),
    );
    for count in [
        declaration.parameters().len(),
        declaration.projections().len(),
        declaration.group_by().len(),
        declaration.order_by().len(),
    ] {
        bytes.extend_from_slice(&(count as u32).to_le_bytes());
    }

    for text in [declaration.selection(), declaration.having()] {
        bytes.extend_from_slice(&(text.map_or(0, str::len) as u32).to_le_bytes());
    }

    for text in [
        Some(declaration.name()),
        Some(declaration.table()),
        declaration.source_alias(),
    ] {
        bytes.extend_from_slice(&(text.map_or(0, str::len) as u16).to_le_bytes());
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
        let (tag, length) = body::parameter_tag(parameter.data_type());
        bytes.extend_from_slice(&tag.to_le_bytes());
        let flags = if length.is_some() { TEXT_LENGTH } else { 0 };
        bytes.extend_from_slice(&flags.to_le_bytes());
        bytes.extend_from_slice(&length.unwrap_or(0).to_le_bytes());
        bytes.extend_from_slice(&(parameter.name().len() as u16).to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(parameter.name().as_bytes());
    }

    for (projection, number) in declaration.projections().iter().zip(intent.numbers) {
        check(budget, cancelled)?;
        let projection = parts(projection, *number)?;
        let mut flags = 0_u8;
        if projection.qualifier.is_some() {
            flags |= QUALIFIER;
        }
        if projection.alias.is_some() {
            flags |= OUTPUT_ALIAS;
        }
        bytes.extend_from_slice(&projection.number.to_le_bytes());
        bytes.push(projection.kind);
        bytes.push(flags);
        bytes.extend_from_slice(&(projection.body.len() as u32).to_le_bytes());
        for text in [projection.qualifier, projection.alias] {
            bytes.extend_from_slice(&(text.map_or(0, str::len) as u16).to_le_bytes());
        }
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        for text in [
            Some(projection.body),
            projection.qualifier,
            projection.alias,
        ]
        .into_iter()
        .flatten()
        {
            bytes.extend_from_slice(text.as_bytes());
        }
    }

    if let Some(text) = declaration.selection() {
        bytes.extend_from_slice(text.as_bytes());
    }

    for group in declaration.group_by() {
        check(budget, cancelled)?;
        bytes.extend_from_slice(&(group.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(group.as_bytes());
    }

    if let Some(text) = declaration.having() {
        bytes.extend_from_slice(text.as_bytes());
    }

    for sort in declaration.order_by() {
        check(budget, cancelled)?;
        bytes.extend_from_slice(&(sort.expression().len() as u32).to_le_bytes());
        bytes.extend_from_slice(&u16::from(sort.descending()).to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(sort.expression().as_bytes());
    }

    if bytes.len() != length {
        return Err(Error::InvalidRecord);
    }

    check(budget, cancelled)?;
    Ok(bytes)
}

fn add(length: usize, extra: usize) -> Result<usize, Error> {
    length.checked_add(extra).ok_or(Error::InvalidRecord)
}

fn parts(
    value: &NativeSelectQueryProjection,
    number: Option<u16>,
) -> Result<Projection<'_>, Error> {
    match value {
        NativeSelectQueryProjection::Source(source) => match source.kind() {
            NativeLocalSelectProjectionKind::Field => Ok(Projection {
                kind: FIELD,
                number: number.ok_or(Error::InvalidRecord)?,
                body: source.name().ok_or(Error::InvalidRecord)?,
                qualifier: source.qualifier(),
                alias: source.alias(),
            }),
            NativeLocalSelectProjectionKind::Wildcard => Ok(Projection {
                kind: WILDCARD,
                number: 0,
                body: "",
                qualifier: source.qualifier(),
                alias: None,
            }),
        },
        NativeSelectQueryProjection::Expression { expression, alias } => Ok(Projection {
            kind: EXPRESSION,
            number: 0,
            body: expression,
            qualifier: None,
            alias: alias.as_deref(),
        }),
    }
}
