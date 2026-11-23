//! Inert DELETE candidate lowering and fresh complete-model native readback.
mod readback;
#[cfg(test)]
mod tests;

use super::{
    SavedReadError, context::Context, creation::SavedQueryCreationOptions, declaration,
    delete::declaration as delete_declaration,
};
use tablecraft_ace::{
    DeleteQueryCreationDefinition, InspectError, NativeDeleteQueryCreationCandidate, NativeImage,
    QueryCreationError, RecoverableNativeDeleteQueryCreationPlan,
};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::query::Query;

/// Failure before an inert DELETE definition candidate can be returned.
/// This error does not grant saving, execution, recovery or row-action authority.
#[derive(Debug, thiserror::Error)]
pub enum SavedDeleteQueryCandidateError {
    /// Native inspection, allocation, cancellation or caller resource failure.
    #[error(transparent)]
    Native(#[from] InspectError),
    /// Owned syntax reconstruction or metadata resource failure.
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    /// Native source, declaration, placement or preservation refused.
    #[error(transparent)]
    Construction(#[from] QueryCreationError),
    /// The owned DELETE shape is outside the selected serializer.
    #[error("query is outside the one-table DELETE declaration profile")]
    Unsupported,
    /// Complete reconstructed native syntax differs from the requested model.
    #[error("DELETE candidate does not retain the supplied owned model")]
    Roundtrip,
}

impl From<declaration::Error> for SavedDeleteQueryCandidateError {
    fn from(error: declaration::Error) -> Self {
        match error {
            declaration::Error::Metadata(error) => Self::Metadata(error),
            declaration::Error::Unsupported => Self::Unsupported,
        }
    }
}

impl From<delete_declaration::Error> for SavedDeleteQueryCandidateError {
    fn from(error: delete_declaration::Error) -> Self {
        match error {
            delete_declaration::Error::Metadata(error) => Self::Metadata(error),
            delete_declaration::Error::Unsupported => Self::Unsupported,
            delete_declaration::Error::Roundtrip => Self::Roundtrip,
        }
    }
}

/// Lower a one-local-source DELETE into a separate non-journalable candidate.
/// The actual owned model supplies target wildcards, WHERE and ordered semantic
/// parameter declarations. This does not bind targets, resolve functions, sample
/// a clock, prompt for values, execute rows or acquire a normal save actor.
///
/// # Errors
/// Refuses unsupported source/leaf/type profiles, native source or preservation
/// failures, incomplete full-model readback, allocation, cancellation or either pool.
pub fn prepare_saved_delete_query_creation_candidate(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeDeleteQueryCreationCandidate, SavedDeleteQueryCandidateError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_delete_candidate").entered();
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let definition = capture(query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let candidate = image.prepare_delete_query_creation(definition, native, cancelled)?;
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

fn capture(
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
) -> Result<DeleteQueryCreationDefinition, SavedDeleteQueryCandidateError> {
    let definition =
        delete_declaration::with_spec(query, native, context, |spec, native, cancelled| {
            DeleteQueryCreationDefinition::capture(
                options.destination,
                spec,
                options.captured_at,
                native,
                cancelled,
            )
        })??;
    Ok(definition)
}

// Both factories capture the same actual DELETE declaration. The normal route
// calls the original planner directly, never promotes a disposable candidate.
pub(super) fn prepare(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeDeleteQueryCreationPlan, super::creation::SavedQueryCreationError> {
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let definition = capture(query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let plan = image.plan_recoverable_delete_query_creation(definition, native, cancelled)?;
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

impl From<SavedDeleteQueryCandidateError> for super::creation::SavedQueryCreationError {
    fn from(error: SavedDeleteQueryCandidateError) -> Self {
        match error {
            SavedDeleteQueryCandidateError::Native(error) => Self::Native(error),
            SavedDeleteQueryCandidateError::Metadata(error) => Self::Metadata(error),
            SavedDeleteQueryCandidateError::Construction(error) => Self::DeleteIntent(error.into()),
            SavedDeleteQueryCandidateError::Unsupported => Self::Unsupported,
            SavedDeleteQueryCandidateError::Roundtrip => Self::Roundtrip,
        }
    }
}
