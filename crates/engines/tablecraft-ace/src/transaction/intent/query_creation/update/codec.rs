//! Closed TCQC4 data framing, independent of native save authority.
mod decode;
mod encode;
mod layout;

use super::{NativeUpdateQueryCreationIntent as Intent, UpdateQueryCreationIntentError as Error};
use crate::{
    header::check,
    queries::{select::validation, update::validation as update_validation},
};
use tablecraft_core::limits::ResourceBudget;

pub(super) use decode::decode;
pub(super) use encode::encode;

pub(super) fn validate(
    value: &Intent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    identity(
        value.before_length,
        value.native_id,
        value.source_id,
        value.source_definition,
    )?;
    update_validation::validate(&value.declaration, budget, cancelled).map_err(data_error)
}

fn identity(before: u64, query: i32, source: i32, definition: u32) -> Result<(), Error> {
    super::binding::retained_length(before)?;
    if !(i32::MIN + 1..0).contains(&query)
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

fn parameter_error(error: crate::transaction::intent::select_original::Error) -> Error {
    use crate::transaction::intent::select_original::Error as ParameterError;
    match error {
        ParameterError::Inspect(error) => Error::Inspect(error),
        ParameterError::Binding(error) => Error::Binding(error),
        ParameterError::InvalidRecord => Error::InvalidRecord,
        ParameterError::UnsupportedVersion => Error::UnsupportedVersion,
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
