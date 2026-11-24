//! Complete owned-model proof for the distinct selected-relational candidate.
use super::{
    Profile, SavedQueryDefinitionReplacementError as Error, capture_definition, observe_original,
    verify,
};
use crate::saved::{context::Context, select::relational};
use tablecraft_ace::{
    NativeImage, NativeQueryRelationalReplacementCandidate, QueryRelationalReplacementDefinition,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_sql::{ParseLimits, ParsedQuery};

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
    let native_id = observe_original(&image, name, original, limits, native, syntax, cancelled)?;
    let definition = if relational::has_relational_source(proposed.query()) {
        let mut context = Context::new(syntax, cancelled, limits);
        context.check()?;
        relational::with_spec(
            &image,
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
            &image,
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
    let candidate = image.prepare_query_relational_replacement(definition, native, cancelled)?;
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
