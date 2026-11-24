//! Shared DELETE declaration framing with operation-owned nominal profiles.
mod decode;
mod encode;
mod layout;

use super::{binding, select_original::Error};
use crate::{
    NativeDeleteQueryDeclaration,
    header::check,
    queries::{delete::validation as delete_validation, select::validation},
};
use tablecraft_core::limits::ResourceBudget;

pub(super) use decode::decode;
pub(super) use encode::encode;

/// Data-only nominal profile, never a native preparation capability.
pub(super) trait Original: Sized {
    const MAGIC: &'static [u8; 8];
    const PREFIX: &'static [u8; 4];
    const PROFILE: u16;
    const BODY_KIND: u16;

    fn admits_query_id(id: i32) -> bool;
    fn from_data(data: Data) -> Self;
}

pub(super) struct View<'a> {
    pub declaration: &'a NativeDeleteQueryDeclaration,
    pub native_id: i32,
    pub source_id: i32,
    pub source_definition: u32,
    pub before_length: u64,
    pub before_binding: &'a [u8; binding::DIGEST_BYTES],
}

pub(super) struct Data {
    pub declaration: NativeDeleteQueryDeclaration,
    pub native_id: i32,
    pub source_id: i32,
    pub source_definition: u32,
    pub before_length: u64,
    pub before_binding: [u8; binding::DIGEST_BYTES],
}

pub(super) fn validate<T: Original>(
    intent: &View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    identity::<T>(
        intent.before_length,
        intent.native_id,
        intent.source_id,
        intent.source_definition,
    )?;
    delete_validation::validate(intent.declaration, budget, cancelled).map_err(data_error)
}

fn identity<T: Original>(
    before: u64,
    query: i32,
    source: i32,
    definition: u32,
) -> Result<(), Error> {
    binding::retained_length(before)?;
    if !T::admits_query_id(query)
        || source == query
        || definition == 0
        || u64::from(definition)
            .checked_mul(crate::format::page::PAGE_BYTES as u64)
            .is_none_or(|at| at >= before)
    {
        return Err(Error::InvalidRecord);
    }
    Ok(())
}

fn data_error(error: validation::Error) -> Error {
    match error {
        validation::Error::Inspect(error) => Error::Inspect(error),
        validation::Error::Invalid => Error::InvalidRecord,
    }
}

fn read<const N: usize>(bytes: &[u8], at: usize) -> Result<[u8; N], Error> {
    bytes
        .get(at..at.checked_add(N).ok_or(Error::InvalidRecord)?)
        .ok_or(Error::InvalidRecord)?
        .try_into()
        .map_err(|_| Error::InvalidRecord)
}

fn text<'a>(bytes: &'a [u8], cursor: &mut usize, length: usize) -> Result<&'a str, Error> {
    let end = cursor
        .checked_add(length)
        .filter(|end| *end <= bytes.len())
        .ok_or(Error::InvalidRecord)?;
    let value = std::str::from_utf8(&bytes[*cursor..end]).map_err(|_| Error::InvalidRecord)?;
    *cursor = end;
    Ok(value)
}

fn optional<'a>(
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
