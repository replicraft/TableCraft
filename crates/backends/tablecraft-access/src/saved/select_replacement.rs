//! Existing-query identity retained through the shared typed SELECT serializer.
use super::{
    SavedReadError,
    context::Context,
    reconstruct_saved_read,
    select::{SavedSelectQueryDeclarationError, lower, parameters, readback},
};
use tablecraft_ace::{
    InspectError, NativeImage, RecoverableNativeSelectQueryReplacementPlan,
    SelectQueryReplacementDefinition, SelectQueryReplacementIntentError,
    read_saved_query_definition,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_sql::{ParseLimits, ParsedQuery, query::Query};

/// Full-definition replacement refusal before any offline target is acquired.
#[derive(Debug, thiserror::Error)]
pub enum SavedSelectQueryReplacementError {
    /// Native observation, cancellation or caller resources failed.
    #[error(transparent)]
    Native(#[from] InspectError),
    /// Fresh native reconstruction or bounded syntax failed.
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    /// Shared declaration formatting, parameter lowering or readback failed.
    #[error(transparent)]
    Declaration(#[from] SavedSelectQueryDeclarationError),
    /// The nominal TCQR original or complete native replacement was refused.
    #[error(transparent)]
    Intent(#[from] SelectQueryReplacementIntentError),
    /// The submitted original differs from this same-image native definition.
    #[error("original saved SQL no longer matches the captured definition")]
    OriginalChanged,
}

/// Capture full existing SELECT SQL with one required explicit DateUpdate.
///
/// Reuses actual paid SELECT rendering and semantic parameter comparison.
/// The engine independently binds the existing native identity, retains creation
/// metadata and proves the complete AFTER. This does not create a query, evaluate
/// expressions, acquire a target, observe a clock or retry a different family.
///
/// # Errors
/// Refuses stale originals, unsupported native sources or SQL, incomplete full
/// model readback, cancellation and either cumulative caller resource pool.
#[expect(
    clippy::too_many_arguments,
    reason = "Keep source, original/proposed witnesses, explicit DATE and both resource pools separate."
)]
pub fn prepare_saved_select_query_replacement(
    image: NativeImage,
    name: &str,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeSelectQueryReplacementPlan, SavedSelectQueryReplacementError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_select_replacement").entered();
    let scope = image.catalog().catalog().scope();
    let definition =
        read_saved_query_definition(&mut image.reader(), scope, name, native, cancelled)?;
    let actual = reconstruct_saved_read(definition, limits, syntax, cancelled)?;
    let native_id = actual.definition().origin().native_id();
    let mut context = Context::new(syntax, cancelled, limits);
    context.check()?;
    context
        .budget
        .charge(
            Resource::Steps,
            original.source().len() as u64 + proposed.source().len() as u64,
        )
        .map_err(SavedReadError::from)?;
    if !readback::matches(original.query(), actual.query(), &mut context)? {
        return Err(SavedSelectQueryReplacementError::OriginalChanged);
    }

    let definition = lower::with_spec(
        &image,
        proposed.query(),
        native,
        &mut context,
        |spec, native, cancelled| {
            SelectQueryReplacementDefinition::capture(
                name,
                spec,
                captured_update,
                native,
                cancelled,
            )
        },
    )?
    .map_err(SelectQueryReplacementIntentError::from)?;
    let plan = image.plan_recoverable_select_query_replacement(definition, native, cancelled)?;
    if plan.native_query_id() != native_id {
        return Err(SelectQueryReplacementIntentError::IdentityMismatch.into());
    }
    readback::verify(
        plan.after_bytes(),
        native_id,
        scope,
        proposed.query(),
        name,
        limits,
        native,
        &mut context,
    )?;
    Ok(plan)
}

/// Observe actual existing replacement source eligibility without capturing DATE.
/// The returned native identity is metadata, never a plan or source certificate.
/// Future proposed text, placement and complete AFTER require fresh review.
///
/// # Errors
/// Refuses unsupported SELECT shape, native parameter declarations or source,
/// cancellation and either cumulative caller pool. No clock is observed.
#[expect(
    clippy::too_many_arguments,
    reason = "Keep source, query identity/model, syntax limits and independent caller pools explicit."
)]
pub fn inspect_saved_select_query_replacement_source(
    image: &NativeImage,
    name: &str,
    query: &Query,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, SavedSelectQueryReplacementError> {
    let mut context = Context::new(syntax, cancelled, limits);
    context.check()?;
    lower::shape(query)?;
    drop(parameters::lower(&query.parameters, &mut context)?);
    image
        .inspect_select_query_replacement_source(name, native, cancelled)
        .map_err(SelectQueryReplacementIntentError::from)
        .map_err(SavedSelectQueryReplacementError::from)
}
