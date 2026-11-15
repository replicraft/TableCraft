//! TCQC3 envelope and complete borrowed declaration framing.
mod body;
pub(super) mod decode;
pub(super) mod encode;
mod layout;

use super::{
    NativeSelectQueryCreationIntent as Intent, SelectQueryCreationIntentError as Error, binding,
};
use crate::{
    NativeLocalSelectProjectionKind, NativeSelectQueryProjection, header::check,
    queries::select::validation,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(super) fn validate(
    intent: &Intent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    identity(
        intent.before_length,
        intent.native_id,
        intent.source_id,
        intent.source_definition,
    )?;
    validation::validate(&intent.declaration, budget, cancelled).map_err(declaration_error)?;
    if intent.numbers.len() != intent.declaration.projections().len() {
        return Err(Error::InvalidRecord);
    }

    for (projection, number) in intent.declaration.projections().iter().zip(&intent.numbers) {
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
