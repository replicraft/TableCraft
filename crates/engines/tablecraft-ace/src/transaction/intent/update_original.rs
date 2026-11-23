//! Shared inert UPDATE-original payloads with explicit nominal envelope policies.
mod decode;
mod encode;
pub(super) mod layout;

use super::{NativeIntentError, binding};
use crate::{
    InspectError, NativeUpdateQueryDeclaration,
    header::check,
    queries::{select::validation, update::validation as update_validation},
};
use tablecraft_core::limits::{LimitError, ResourceBudget};

pub(super) enum Error {
    Inspect(InspectError),
    Binding(NativeIntentError),
    InvalidRecord,
    UnsupportedVersion,
}

impl From<InspectError> for Error {
    fn from(error: InspectError) -> Self {
        Self::Inspect(error)
    }
}

impl From<LimitError> for Error {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

impl From<NativeIntentError> for Error {
    fn from(error: NativeIntentError) -> Self {
        Self::Binding(error)
    }
}

pub(super) trait Original: Sized {
    const MAGIC: &'static [u8; 8];
    const PREFIX: &'static [u8; 4];
    const PROFILE: u16;
    const FORMAT: layout::Format;
    fn admits_query_id(id: i32) -> bool;
    fn view(&self) -> View<'_>;
    fn from_data(data: Data) -> Self;
}

pub(super) struct View<'a> {
    pub declaration: &'a NativeUpdateQueryDeclaration,
    pub native_id: i32,
    pub source_id: i32,
    pub source_definition: u32,
    pub before_length: u64,
    pub before_binding: &'a [u8; binding::DIGEST_BYTES],
}

pub(super) struct Data {
    pub declaration: NativeUpdateQueryDeclaration,
    pub native_id: i32,
    pub source_id: i32,
    pub source_definition: u32,
    pub before_length: u64,
    pub before_binding: [u8; binding::DIGEST_BYTES],
}

pub(super) use decode::decode;
pub(super) use encode::encode;

pub(super) fn validate<T: Original>(
    value: &View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    identity::<T>(
        value.before_length,
        value.native_id,
        value.source_id,
        value.source_definition,
    )?;
    update_validation::validate(value.declaration, budget, cancelled).map_err(data_error)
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
