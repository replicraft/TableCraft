//! Actual relational candidate capture and complete owned-statement readback.
use super::SavedQueryCreationOptions;
use crate::saved::{
    SavedReadError,
    context::Context,
    select::{SavedSelectQueryDeclarationError, readback, relational},
};
use tablecraft_ace::{
    InspectError, NativeImage, NativeRelationalSelectQueryCreationCandidate, QueryCreationError,
    RecoverableNativeRelationalSelectQueryCreationPlan, RelationalSelectQueryCreationDefinition,
};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::query::Query;
use thiserror::Error;

/// Relational SELECT syntax, source or complete candidate-model proof failure.
#[derive(Debug, Error)]
pub enum SavedRelationalSelectQueryCandidateError {
    /// Actual native metadata, cancellation or native resources failed.
    #[error(transparent)]
    Native(#[from] InspectError),
    /// Bounded SQL formatting, reconstruction, allocation or syntax work failed.
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    /// Native relation/source capture, storage or independent preservation failed.
    #[error(transparent)]
    Construction(#[from] QueryCreationError),
    /// Syntax, source references or parameters exceed the relational declaration.
    #[error("query is outside the relational SELECT declaration profile")]
    Unsupported,
    /// Fresh native identity or complete owned statement differs from the input.
    #[error("relational SELECT candidate does not retain the supplied owned model")]
    Roundtrip,
}

impl From<SavedSelectQueryDeclarationError> for SavedRelationalSelectQueryCandidateError {
    fn from(error: SavedSelectQueryDeclarationError) -> Self {
        match error {
            SavedSelectQueryDeclarationError::Native(error) => Self::Native(error),
            SavedSelectQueryDeclarationError::Metadata(error) => Self::Metadata(error),
            SavedSelectQueryDeclarationError::Unsupported => Self::Unsupported,
            SavedSelectQueryDeclarationError::Roundtrip => Self::Roundtrip,
        }
    }
}

/// Construct and fully reconstruct one actual local relational SELECT candidate.
///
/// Every source occurrence remains distinct, including aliases of one physical
/// table. Rendering, native source qualification and independent full-statement
/// readback spend separate cumulative syntax/native pools. It evaluates no
/// expression, supplies no parameter value, reads no clock and writes no source
/// file. The actual non-journalable native candidate grants no normal Save, original
/// replay, action or publication authority.
///
/// # Errors
/// Refuses unsupported sources, aliases, ambiguous field references, topology,
/// clauses, complete model mismatches, cancellation and either resource pool.
pub fn prepare_saved_relational_select_query_creation_candidate(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeRelationalSelectQueryCreationCandidate, SavedRelationalSelectQueryCandidateError>
{
    let _span =
        tracing::debug_span!("access.saved_query.prepare_relational_select_candidate").entered();
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let definition = capture(&image, query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let candidate =
        image.prepare_relational_select_query_creation(definition, native, cancelled)?;
    readback::verify(
        candidate.after_bytes(),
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

impl From<SavedRelationalSelectQueryCandidateError> for super::SavedQueryCreationError {
    fn from(error: SavedRelationalSelectQueryCandidateError) -> Self {
        match error {
            SavedRelationalSelectQueryCandidateError::Native(error) => Self::Native(error),
            SavedRelationalSelectQueryCandidateError::Metadata(error) => Self::Metadata(error),
            SavedRelationalSelectQueryCandidateError::Construction(error) => {
                Self::RelationalIntent(error.into())
            }
            SavedRelationalSelectQueryCandidateError::Unsupported => Self::Unsupported,
            SavedRelationalSelectQueryCandidateError::Roundtrip => Self::Roundtrip,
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
) -> Result<RecoverableNativeRelationalSelectQueryCreationPlan, super::SavedQueryCreationError> {
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let definition = capture(&image, query, options, native, &mut context)?;
    let scope = image.catalog().catalog().scope();
    let plan =
        image.plan_recoverable_relational_select_query_creation(definition, native, cancelled)?;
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
    .map_err(SavedRelationalSelectQueryCandidateError::from)?;
    Ok(plan)
}

fn capture(
    image: &NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
) -> Result<RelationalSelectQueryCreationDefinition, SavedRelationalSelectQueryCandidateError> {
    relational::with_spec(image, query, native, context, |spec, native, cancelled| {
        RelationalSelectQueryCreationDefinition::capture(
            options.destination,
            spec,
            options.captured_at,
            native,
            cancelled,
        )
    })?
    .map_err(SavedRelationalSelectQueryCandidateError::from)
}
