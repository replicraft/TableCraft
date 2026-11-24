//! Exact SELECT-original role encoding after validation and complete reservation.
use super::{
    Error, body,
    layout::{EXPRESSION, FIELD, OUTPUT_ALIAS, QUALIFIER, TEXT_LENGTH, WILDCARD},
};
use crate::{
    NativeLocalSelectProjectionKind, NativeSelectQueryParameter, NativeSelectQueryProjection,
    NativeSelectQuerySort,
};

pub(in crate::transaction::intent) struct Projection<'a> {
    kind: u8,
    number: u16,
    pub body: &'a str,
    pub qualifier: Option<&'a str>,
    pub alias: Option<&'a str>,
}

pub(in crate::transaction::intent) fn parameter(
    bytes: &mut Vec<u8>,
    parameter: &NativeSelectQueryParameter,
) {
    let (tag, length) = body::parameter_tag(parameter.data_type());
    bytes.extend_from_slice(&tag.to_le_bytes());
    let flags = if length.is_some() { TEXT_LENGTH } else { 0 };
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes.extend_from_slice(&length.unwrap_or(0).to_le_bytes());
    bytes.extend_from_slice(&(parameter.name().len() as u16).to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(parameter.name().as_bytes());
}

pub(in crate::transaction::intent) fn projection(bytes: &mut Vec<u8>, projection: Projection<'_>) {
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

pub(in crate::transaction::intent) fn group(bytes: &mut Vec<u8>, group: &str) {
    bytes.extend_from_slice(&(group.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&0_u32.to_le_bytes());
    bytes.extend_from_slice(group.as_bytes());
}

pub(in crate::transaction::intent) fn sort(bytes: &mut Vec<u8>, sort: &NativeSelectQuerySort) {
    bytes.extend_from_slice(&(sort.expression().len() as u32).to_le_bytes());
    bytes.extend_from_slice(&u16::from(sort.descending()).to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(sort.expression().as_bytes());
}

pub(in crate::transaction::intent) fn parts(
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
