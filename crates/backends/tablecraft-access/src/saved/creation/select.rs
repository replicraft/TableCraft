//! Nominal native SELECT creation candidates and recoverable plans.
#[cfg(test)]
mod tests;

use super::SavedQueryCreationOptions;
use crate::saved::{
    SavedReadError,
    context::Context,
    select::{SavedSelectQueryDeclarationError, lower, readback},
};
use tablecraft_ace::{
    InspectError, NativeImage, NativeSelectQueryCreationCandidate, QueryCreationError,
    RecoverableNativeSelectQueryCreationPlan, SelectQueryCreationDefinition,
};
use tablecraft_core::limits::ResourceBudget;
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

impl From<SavedSelectQueryDeclarationError> for SavedSelectQueryCandidateError {
    fn from(error: SavedSelectQueryDeclarationError) -> Self {
        match error {
            SavedSelectQueryDeclarationError::Native(error) => Self::Native(error),
            SavedSelectQueryDeclarationError::Metadata(error) => Self::Metadata(error),
            SavedSelectQueryDeclarationError::Unsupported => Self::Unsupported,
            SavedSelectQueryDeclarationError::Roundtrip => Self::Roundtrip,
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
    let definition = capture(&image, query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let candidate = image.prepare_select_query_creation(definition, native, cancelled)?;
    readback::verify(
        candidate.candidate_bytes(),
        candidate.native_query_id(),
        scope,
        query,
        options.destination,
        options.limits,
        native,
        &mut context,
    )?;
    Ok(candidate)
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
    let definition = capture(&image, query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let plan = image.plan_recoverable_select_query_creation(definition, native, cancelled)?;
    readback::verify(
        plan.after_bytes(),
        plan.native_query_id(),
        scope,
        query,
        options.destination,
        options.limits,
        native,
        &mut context,
    )
    .map_err(SavedSelectQueryCandidateError::from)?;
    Ok(plan)
}

fn capture(
    image: &NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
) -> Result<SelectQueryCreationDefinition, SavedSelectQueryCandidateError> {
    lower::with_spec(image, query, native, context, |spec, native, cancelled| {
        SelectQueryCreationDefinition::capture(
            options.destination,
            spec,
            options.captured_at,
            native,
            cancelled,
        )
    })?
    .map_err(SavedSelectQueryCandidateError::from)
}
