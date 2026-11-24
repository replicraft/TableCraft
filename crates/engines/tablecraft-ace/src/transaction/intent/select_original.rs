//! Shared typed SELECT-original framing; each operation retains nominal authority.
pub(in crate::transaction::intent) mod body;
mod decode;
mod encode;
pub(in crate::transaction::intent) mod layout;
pub(in crate::transaction::intent) mod records;

use super::{NativeIntentError, binding};
use crate::{
    InspectError, NativeLocalSelectProjectionKind, NativeSelectQueryDeclaration,
    NativeSelectQueryProjection, header::check, queries::select::validation,
};
use tablecraft_core::limits::{LimitError, Resource, ResourceBudget};

pub(super) use decode::decode;
pub(super) use encode::encode;
pub(super) const HEADER_BYTES: usize = layout::HEADER;
pub(super) const BODY_KIND_AT: usize = layout::RESERVED;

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

impl From<NativeIntentError> for Error {
    fn from(error: NativeIntentError) -> Self {
        Self::Binding(error)
    }
}

impl From<LimitError> for Error {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

/// Inert data-only bridge; implementing this does not construct a native plan.
pub(super) trait Original: Sized {
    const MAGIC: &'static [u8; 8];
    const PREFIX: &'static [u8; 4];
    const PROFILE: u16;
    const BODY_KIND: u16 = 0;
    fn admits_query_id(id: i32) -> bool;
    fn view(&self) -> View<'_>;
    fn from_data(data: Data) -> Self;
}

pub(super) struct View<'a> {
    pub declaration: &'a NativeSelectQueryDeclaration,
    pub numbers: &'a [Option<u16>],
    pub native_id: i32,
    pub source_id: i32,
    pub source_definition: u32,
    pub before_length: u64,
    pub before_binding: &'a [u8; binding::DIGEST_BYTES],
}

pub(super) struct Data {
    pub declaration: NativeSelectQueryDeclaration,
    pub numbers: Vec<Option<u16>>,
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
    identity::<T>(
        intent.before_length,
        intent.native_id,
        intent.source_id,
        intent.source_definition,
    )?;
    validation::validate(intent.declaration, budget, cancelled).map_err(declaration_error)?;
    if intent.numbers.len() != intent.declaration.projections().len() {
        return Err(Error::InvalidRecord);
    }
    for (projection, number) in intent.declaration.projections().iter().zip(intent.numbers) {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        let field = matches!(projection, NativeSelectQueryProjection::Source(source)
            if source.kind() == NativeLocalSelectProjectionKind::Field);
        if field != number.is_some() {
            return Err(Error::InvalidRecord);
        }
    }
    Ok(())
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
            .is_none_or(|offset| offset >= before)
    {
        return Err(Error::InvalidRecord);
    }
    Ok(())
}

fn declaration_error(error: validation::Error) -> Error {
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
