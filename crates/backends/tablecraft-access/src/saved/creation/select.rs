//! Shared SELECT lowering/readback; candidates and recoverable plans stay distinct.
pub(super) mod lower;
mod parameters;
mod readback;
mod source;
#[cfg(test)]
mod tests;

use super::SavedQueryCreationOptions;
use crate::saved::{SavedReadError, context::Context, render};
use tablecraft_ace::{
    InspectError, NativeImage, NativeSelectQueryCreationCandidate, QueryCreationError,
    RecoverableNativeSelectQueryCreationPlan,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_sql::query::Query;
use thiserror::Error;

/// Failure while constructing or independently observing a SELECT candidate.
#[derive(Debug, Error)]
pub enum SavedSelectQueryCandidateError {
    /// Fresh native observation failed or exceeded its native resource pool.
    #[error(transparent)]
    Native(#[from] InspectError),
    /// Bounded SQL formatting or reconstructed metadata failed.
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    /// Native declaration, source, storage or preservation proof failed.
    #[error(transparent)]
    Construction(#[from] QueryCreationError),
    /// Syntax or parameter declarations exceed this one-table candidate profile.
    #[error("query is outside the one-table SELECT declaration profile")]
    Unsupported,
    /// Fresh native reconstruction differs from the supplied declaration.
    #[error("SELECT candidate does not retain the supplied owned model")]
    Roundtrip,
}

impl From<render::Error> for SavedSelectQueryCandidateError {
    fn from(error: render::Error) -> Self {
        match error {
            render::Error::Metadata(error) => Self::Metadata(error),
            render::Error::Unsupported => Self::Unsupported,
            render::Error::Roundtrip => Self::Roundtrip,
        }
    }
}

/// Construct and fully read back one inert local SELECT declaration candidate.
///
/// This accepts the actual owned SQL model, including ordered parameters and
/// clauses. It never evaluates expressions, supplies parameter values, reads a
/// clock or acquires a save actor. Constant/Local recoverable creation remains a
/// separate API; this non-journalable candidate grants no normal Save authority.
/// TOP zero remains refused at this SQL-facing boundary even though inert
/// native metadata can represent it; that representation is not Access parity.
///
/// # Errors
/// Refuses unsupported sources/clauses/types, incomplete model readback, native
/// source restrictions, cancellation, allocation failure and either paid pool.
pub fn prepare_saved_select_query_creation_candidate(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeSelectQueryCreationCandidate, SavedSelectQueryCandidateError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_select_candidate").entered();
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let definition = lower::capture(&image, query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let candidate = image.prepare_select_query_creation(definition, native, cancelled)?;
    readback::verify(
        candidate.candidate_bytes(),
        candidate.native_query_id(),
        scope,
        query,
        options,
        native,
        &mut context,
    )?;
    Ok(candidate)
}

fn vector<T>(
    count: usize,
    context: &mut Context<'_>,
) -> Result<Vec<T>, SavedSelectQueryCandidateError> {
    context.check()?;
    context
        .budget
        .charge_allocation(count as u64, size_of::<T>() as u64)
        .map_err(SavedReadError::from)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| SavedReadError::Allocation)?;
    Ok(result)
}

fn comparison_text(
    text: &str,
    context: &mut Context<'_>,
) -> Result<(), SavedSelectQueryCandidateError> {
    context.check()?;
    context
        .budget
        .charge(Resource::Steps, text.len() as u64)
        .map_err(SavedReadError::from)?;
    Ok(())
}

impl From<SavedSelectQueryCandidateError> for super::SavedQueryCreationError {
    fn from(error: SavedSelectQueryCandidateError) -> Self {
        match error {
            SavedSelectQueryCandidateError::Native(error) => Self::Native(error),
            SavedSelectQueryCandidateError::Metadata(error) => Self::Metadata(error),
            SavedSelectQueryCandidateError::Construction(error) => Self::SelectIntent(error.into()),
            SavedSelectQueryCandidateError::Unsupported => Self::Unsupported,
            SavedSelectQueryCandidateError::Roundtrip => Self::Roundtrip,
        }
    }
}

pub(super) fn prepare(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeSelectQueryCreationPlan, super::SavedQueryCreationError> {
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let definition = lower::capture(&image, query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let plan = image.plan_recoverable_select_query_creation(definition, native, cancelled)?;
    readback::verify(
        plan.after_bytes(),
        plan.native_query_id(),
        scope,
        query,
        options,
        native,
        &mut context,
    )?;
    Ok(plan)
}
