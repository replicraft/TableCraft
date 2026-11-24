//! Closed data-only relational SELECT originals; no effect or journal capability.
mod decode;
mod encode;
mod frame;
mod layout;
mod topology;

use super::{NativeIntentError, binding, select_original};
use crate::{
    InspectError, NativeLocalSelectProjectionKind, NativeRelationalProjectionBinding,
    NativeRelationalSelectDeclaration, NativeRelationalSourceObservation,
    queries::{relational_select::validation, select::validation::Error as DeclarationError},
};
use tablecraft_core::limits::{LimitError, Resource, ResourceBudget};

pub(super) use decode::decode;
pub(super) use encode::encode;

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

impl From<select_original::Error> for Error {
    fn from(error: select_original::Error) -> Self {
        match error {
            select_original::Error::Inspect(error) => Self::Inspect(error),
            select_original::Error::Binding(error) => Self::Binding(error),
            select_original::Error::InvalidRecord => Self::InvalidRecord,
            select_original::Error::UnsupportedVersion => Self::UnsupportedVersion,
        }
    }
}

pub(super) trait Original: Sized {
    const MAGIC: &'static [u8; 8];
    const PREFIX: &'static [u8; 4];
    const PROFILE: u16;
    fn admits_query_id(id: i32) -> bool;
    fn view(&self) -> View<'_>;
    fn from_data(data: Data) -> Self;
}

#[derive(Clone, Copy)]
pub(super) struct View<'a> {
    pub declaration: &'a NativeRelationalSelectDeclaration,
    pub occurrences: &'a [NativeRelationalSourceObservation],
    pub bindings: &'a [Option<NativeRelationalProjectionBinding>],
    pub native_id: i32,
    pub before_length: u64,
    pub before_binding: &'a [u8; binding::DIGEST_BYTES],
}

pub(super) struct Data {
    pub declaration: NativeRelationalSelectDeclaration,
    pub occurrences: Vec<NativeRelationalSourceObservation>,
    pub bindings: Vec<Option<NativeRelationalProjectionBinding>>,
    pub native_id: i32,
    pub before_length: u64,
    pub before_binding: [u8; binding::DIGEST_BYTES],
}

pub(super) fn validate<T: Original>(
    view: &View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    identity::<T>(view.before_length, view.native_id)?;
    validation::validate(view.declaration, budget, cancelled).map_err(declaration_error)?;
    if view.occurrences.len() != view.declaration.sources().len()
        || view.bindings.len() != view.declaration.projections().len()
    {
        return Err(Error::InvalidRecord);
    }
    for observation in view.occurrences {
        crate::header::check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        source_identity(
            view.before_length,
            view.native_id,
            observation.native_id(),
            observation.definition_page(),
        )?;
    }
    for (projection, observed) in view.declaration.projections().iter().zip(view.bindings) {
        crate::header::check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        match (projection.source(), observed) {
            (Some(field), Some(binding))
                if field.kind() == NativeLocalSelectProjectionKind::Field =>
            {
                let index =
                    usize::try_from(binding.occurrence()).map_err(|_| Error::InvalidRecord)?;
                let source = view
                    .declaration
                    .sources()
                    .get(index)
                    .ok_or(Error::InvalidRecord)?;
                if let Some(qualifier) = field.qualifier() {
                    budget.charge(
                        Resource::Steps,
                        qualifier.len().max(source.label().len()) as u64,
                    )?;
                    if !tablecraft_schema::NameComparison::AsciiInsensitive
                        .equals(qualifier, source.label())
                    {
                        return Err(Error::InvalidRecord);
                    }
                }
            }
            (Some(field), None) if field.kind() == NativeLocalSelectProjectionKind::Wildcard => {}
            (None, None) => {}
            _ => return Err(Error::InvalidRecord),
        }
    }
    Ok(())
}

fn identity<T: Original>(before: u64, query: i32) -> Result<(), Error> {
    binding::retained_length(before)?;
    if !T::admits_query_id(query) {
        return Err(Error::InvalidRecord);
    }
    Ok(())
}

fn source_identity(before: u64, query: i32, source: i32, definition: u32) -> Result<(), Error> {
    if source == query
        || definition == 0
        || u64::from(definition)
            .checked_mul(crate::format::page::PAGE_BYTES as u64)
            .is_none_or(|offset| offset >= before)
    {
        return Err(Error::InvalidRecord);
    }
    Ok(())
}

fn declaration_error(error: DeclarationError) -> Error {
    match error {
        DeclarationError::Inspect(error) => Error::Inspect(error),
        DeclarationError::Invalid => Error::InvalidRecord,
    }
}

fn read<const N: usize>(bytes: &[u8], at: usize) -> Result<[u8; N], Error> {
    bytes
        .get(at..at.checked_add(N).ok_or(Error::InvalidRecord)?)
        .ok_or(Error::InvalidRecord)?
        .try_into()
        .map_err(|_| Error::InvalidRecord)
}
