//! Complete owned-model proof for the distinct selected-relational candidate.
use super::{
    Profile, SavedQueryDefinitionReplacementError as Error, capture_definition, observe_original,
    validate_body_syntax, verify,
};
use crate::saved::{context::Context, select::relational};
use tablecraft_ace::{
    NativeImage, NativeQueryRelationalReplacementCandidate, QueryRelationalReplacementDefinition,
    QueryRelationalReplacementIntentError, RecoverableNativeQueryRelationalReplacementPlan,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_sql::{ParseLimits, ParsedQuery, query::Query};

/// Replace a genuinely observed saved body with ordinary or local relational SQL.
///
/// The original native definition is reconstructed and compared in full before
/// the proposed declaration is captured. Ordinary Constant/SELECT/UPDATE/DELETE
/// bodies reuse their existing capture owners; relational SELECT retains every
/// logical occurrence and source field binding. Fresh native readback must retain
/// the complete proposed Statement and the exact selected native query identity.
/// This distinct candidate grants no journal, normal Save or execution authority.
///
/// # Errors
/// Refuses stale originals, unsupported sources/topology/clauses, incomplete model
/// readback, native preservation failures, cancellation and either resource pool.
#[expect(
    clippy::too_many_arguments,
    reason = "Retain independent original/proposed models, captured DATE, source selector and both cumulative pools."
)]
pub fn prepare_saved_query_relational_replacement_candidate(
    image: NativeImage,
    name: &str,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeQueryRelationalReplacementCandidate, Error> {
    let _span = tracing::debug_span!("access.saved_query.prepare_relational_replacement_candidate")
        .entered();
    let scope = image.catalog().catalog().scope();
    let captured = capture(
        &image,
        name,
        original,
        proposed,
        captured_update,
        limits,
        native,
        syntax,
        cancelled,
    )?;
    let native_id = captured.native_id;
    let candidate =
        image.prepare_query_relational_replacement(captured.definition, native, cancelled)?;
    if candidate.native_query_id() != native_id {
        return Err(Error::Roundtrip);
    }
    verify(
        candidate.after_bytes(),
        native_id,
        scope,
        name,
        proposed,
        limits,
        native,
        syntax,
        cancelled,
    )?;
    Ok(candidate)
}

/// Observe complete supported ordinary or relational metadata without a DATE.
/// This issues eligibility facts only, not a proposed body, Save plan or action.
///
/// # Errors
/// Refuses unsupported syntax/native sources, cancellation and either caller pool.
pub fn inspect_saved_query_relational_replacement_source(
    image: &NativeImage,
    name: &str,
    query: &Query,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, Error> {
    let _span = tracing::debug_span!("access.saved_query.inspect_relational_replacement").entered();
    let mut context = Context::new(syntax, cancelled, limits);
    context.check()?;
    if relational::has_relational_source(query) {
        relational::with_spec(image, query, native, &mut context, |_, _, _| ())?;
    } else {
        validate_body_syntax(image, query, native, &mut context)?;
    }
    image
        .inspect_query_relational_replacement_source(name, native, cancelled)
        .map_err(Error::from)
}

/// Build the actual full-body semantic original from the complete observed model.
/// Ordinary and relational capture/readback are shared with the distinct inert
/// candidate, but the native plan is constructed independently from declaration
/// data. No candidate can be promoted, and no failed older plan is retried.
///
/// # Errors
/// Refuses stale originals, native identity/source/placement/proof failures,
/// unsupported syntax, full-model mismatches, cancellation and either pool.
#[expect(
    clippy::too_many_arguments,
    reason = "Retain source/original/proposed identity, explicit DATE and independent native/syntax pools."
)]
pub fn prepare_saved_query_relational_replacement(
    image: NativeImage,
    name: &str,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeQueryRelationalReplacementPlan, Error> {
    let _span = tracing::debug_span!("access.saved_query.prepare_relational_replacement").entered();
    let scope = image.catalog().catalog().scope();
    let before_length = image.as_bytes().len();
    let captured = capture(
        &image,
        name,
        original,
        proposed,
        captured_update,
        limits,
        native,
        syntax,
        cancelled,
    )?;
    let native_id = captured.native_id;
    let plan = image.plan_recoverable_query_relational_replacement(
        captured.definition,
        native,
        cancelled,
    )?;
    if plan.native_query_id() != native_id || plan.before_bytes().len() != before_length {
        return Err(QueryRelationalReplacementIntentError::IdentityMismatch.into());
    }
    verify(
        plan.after_bytes(),
        native_id,
        scope,
        name,
        proposed,
        limits,
        native,
        syntax,
        cancelled,
    )?;
    Ok(plan)
}

struct Captured {
    native_id: i32,
    definition: QueryRelationalReplacementDefinition,
}

#[expect(
    clippy::too_many_arguments,
    reason = "Share exact original observation and one proposed declaration across candidate and normal-plan owners."
)]
fn capture(
    image: &NativeImage,
    name: &str,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Captured, Error> {
    let native_id = observe_original(image, name, original, limits, native, syntax, cancelled)?;
    let definition = if relational::has_relational_source(proposed.query()) {
        let mut context = Context::new(syntax, cancelled, limits);
        context.check()?;
        relational::with_spec(
            image,
            proposed.query(),
            native,
            &mut context,
            |spec, native, cancelled| {
                QueryRelationalReplacementDefinition::capture_relational_select(
                    name,
                    spec,
                    captured_update,
                    native,
                    cancelled,
                )
            },
        )??
    } else {
        QueryRelationalReplacementDefinition::from_ordinary(capture_definition(
            image,
            name,
            proposed,
            captured_update,
            limits,
            native,
            syntax,
            cancelled,
            Profile::QueryBody,
        )?)
    };

    Ok(Captured {
        native_id,
        definition,
    })
}
