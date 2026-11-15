//! Inert UPDATE candidate lowering and fresh complete-model readback.
mod readback;
#[cfg(test)]
mod tests;

use super::{
    SavedReadError, context::Context, creation::SavedQueryCreationOptions, declaration, render,
    update::declaration as update_declaration,
};
use tablecraft_ace::{
    InspectError, NativeImage, NativeUpdateQueryCreationCandidate, QueryCreationError,
    RecoverableNativeUpdateQueryCreationPlan, UpdateQueryCreationDefinition,
};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::query::Query;
use thiserror::Error;

/// Failure before an inert UPDATE candidate can be returned. No variant grants
/// native recovery, normal Save or row-action execution authority.
#[derive(Debug, Error)]
pub enum SavedUpdateQueryCandidateError {
    /// Fresh native observation or its cumulative caller pool failed.
    #[error(transparent)]
    Native(#[from] InspectError),
    /// SQL-owner formatting, metadata reconstruction, allocation or work failed.
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    /// Native declaration/source/storage/full-image preservation proof refused.
    #[error(transparent)]
    Construction(#[from] QueryCreationError),
    /// Syntax or declarations are outside this one-local-source UPDATE profile.
    #[error("query is outside the one-table UPDATE declaration profile")]
    Unsupported,
    /// Actual native reconstruction differs from the complete supplied model.
    #[error("UPDATE candidate does not retain the supplied owned model")]
    Roundtrip,
}

impl From<render::Error> for SavedUpdateQueryCandidateError {
    fn from(error: render::Error) -> Self {
        match error {
            render::Error::Metadata(error) => Self::Metadata(error),
            render::Error::Unsupported => Self::Unsupported,
            render::Error::Roundtrip => Self::Roundtrip,
        }
    }
}

impl From<declaration::Error> for SavedUpdateQueryCandidateError {
    fn from(error: declaration::Error) -> Self {
        match error {
            declaration::Error::Metadata(error) => Self::Metadata(error),
            declaration::Error::Unsupported => Self::Unsupported,
        }
    }
}

/// Lower one local UPDATE into a separate, non-journalable native candidate.
///
/// The actual owned SQL AST supplies all assignments, WHERE and declarations.
/// Targets/RHS stay inert metadata, including unbound source qualifiers; this
/// does not bind a data action, resolve functions, prompt, evaluate query inputs,
/// sample a clock or acquire a normal save actor. Native source/index protection
/// retains its independent storage checks. The caller captures the DATE once.
///
/// # Errors
/// Refuses unsupported source/leaf/type profiles, incomplete model readback,
/// actual native source restrictions, allocation, cancellation or either pool.
pub fn prepare_saved_update_query_creation_candidate(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeUpdateQueryCreationCandidate, SavedUpdateQueryCandidateError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_update_candidate").entered();
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let definition = capture(query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let candidate = image.prepare_update_query_creation(definition, native, cancelled)?;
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

// Both factories capture the same borrowed declaration; only their actual
// native constructor and resulting authority differ.
fn capture(
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
) -> Result<UpdateQueryCreationDefinition, SavedUpdateQueryCandidateError> {
    let definition =
        update_declaration::with_spec(query, native, context, |spec, native, cancel| {
            UpdateQueryCreationDefinition::capture(
                options.destination,
                spec,
                options.captured_at,
                native,
                cancel,
            )
        })??;
    Ok(definition)
}

pub(super) fn prepare(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeUpdateQueryCreationPlan, super::creation::SavedQueryCreationError> {
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let definition = capture(query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let plan = image.plan_recoverable_update_query_creation(definition, native, cancelled)?;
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

impl From<SavedUpdateQueryCandidateError> for super::creation::SavedQueryCreationError {
    fn from(error: SavedUpdateQueryCandidateError) -> Self {
        match error {
            SavedUpdateQueryCandidateError::Native(error) => Self::Native(error),
            SavedUpdateQueryCandidateError::Metadata(error) => Self::Metadata(error),
            SavedUpdateQueryCandidateError::Construction(error) => Self::UpdateIntent(error.into()),
            SavedUpdateQueryCandidateError::Unsupported => Self::Unsupported,
            SavedUpdateQueryCandidateError::Roundtrip => Self::Roundtrip,
        }
    }
}

impl From<update_declaration::Error> for SavedUpdateQueryCandidateError {
    fn from(error: update_declaration::Error) -> Self {
        match error {
            update_declaration::Error::Metadata(error) => Self::Metadata(error),
            update_declaration::Error::Unsupported => Self::Unsupported,
            update_declaration::Error::Roundtrip => Self::Roundtrip,
        }
    }
}
