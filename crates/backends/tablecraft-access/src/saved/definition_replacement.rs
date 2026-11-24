//! Shared complete-model lowering and independent native replacement authority.
mod relational;

pub use relational::{
    inspect_saved_query_relational_replacement_source, prepare_saved_query_relational_replacement,
    prepare_saved_query_relational_replacement_candidate,
};
#[cfg(test)]
mod tests;
use super::{
    SavedQueryObservationError, SavedReadError, constant,
    context::Context,
    delete::declaration as delete,
    reconstruct_saved_query_inspection, saved_query_original_matches,
    select::{SavedSelectQueryDeclarationError, lower as select},
    update::declaration as update,
};
use std::io::Cursor;
use tablecraft_ace::{
    InspectError, NativeImage, NativeQueryBodyReplacementCandidate,
    NativeQueryDefinitionReplacementCandidate, QueryBodyReplacementIntentError,
    QueryDefinitionReplacementDefinition, QueryDefinitionReplacementError,
    QueryDefinitionReplacementIntentError, QueryRelationalReplacementIntentError,
    RecoverableNativeQueryBodyReplacementPlan, RecoverableNativeQueryDefinitionReplacementPlan,
    read_saved_query_definition,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{
    ParseLimits, ParsedQuery,
    query::{Query, Statement},
};

/// Actual syntax, source, original or full native readback refusal.
#[derive(Debug, thiserror::Error)]
pub enum SavedQueryDefinitionReplacementError {
    /// Native metadata, cancellation or the native caller pool failed.
    #[error(transparent)]
    Native(#[from] InspectError),
    /// Metadata reconstruction, allocation or the syntax caller pool failed.
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    /// Actual native declaration, source, placement or preservation refused.
    #[error(transparent)]
    Construction(#[from] QueryDefinitionReplacementError),
    /// Actual retained-original construction or identity qualification failed.
    #[error(transparent)]
    Intent(#[from] QueryDefinitionReplacementIntentError),
    /// Four-body semantic original or native identity qualification failed.
    #[error(transparent)]
    BodyIntent(#[from] QueryBodyReplacementIntentError),
    /// Full ordinary/relational semantic original or source qualification failed.
    #[error(transparent)]
    RelationalIntent(#[from] QueryRelationalReplacementIntentError),
    /// Paid full-model comparison could not be completed.
    #[error(transparent)]
    Observation(#[from] SavedQueryObservationError),
    /// The declaration is outside the chosen native serialization profile.
    #[error("query is outside the saved definition replacement profile")]
    Unsupported,
    /// A rendered leaf or complete native readback differs from the proposed model.
    #[error("replacement does not retain the supplied owned query model")]
    Roundtrip,
    /// Authored original and actual same-image native definition disagree.
    #[error("original saved SQL no longer matches the captured definition")]
    OriginalChanged,
}

impl From<SavedSelectQueryDeclarationError> for SavedQueryDefinitionReplacementError {
    fn from(error: SavedSelectQueryDeclarationError) -> Self {
        match error {
            SavedSelectQueryDeclarationError::Native(error) => Self::Native(error),
            SavedSelectQueryDeclarationError::Metadata(error) => Self::Metadata(error),
            SavedSelectQueryDeclarationError::Unsupported => Self::Unsupported,
            SavedSelectQueryDeclarationError::Roundtrip => Self::Roundtrip,
        }
    }
}

impl From<update::Error> for SavedQueryDefinitionReplacementError {
    fn from(error: update::Error) -> Self {
        match error {
            update::Error::Metadata(error) => Self::Metadata(error),
            update::Error::Unsupported => Self::Unsupported,
            update::Error::Roundtrip => Self::Roundtrip,
        }
    }
}

impl From<delete::Error> for SavedQueryDefinitionReplacementError {
    fn from(error: delete::Error) -> Self {
        match error {
            delete::Error::Metadata(error) => Self::Metadata(error),
            delete::Error::Unsupported => Self::Unsupported,
            delete::Error::Roundtrip => Self::Roundtrip,
        }
    }
}

#[derive(Clone, Copy)]
enum Profile {
    SelectUpdate,
    QueryBody,
}

/// Inspect an existing SELECT/UPDATE/DELETE body without capturing a DATE or
/// issuing Save authority. Source-free signed-LONG SELECTs have no table binding.
///
/// # Errors
/// Refuses unsupported syntax or native metadata, cancellation and either pool.
pub fn inspect_saved_query_body_replacement_source(
    image: &NativeImage,
    name: &str,
    query: &Query,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, SavedQueryDefinitionReplacementError> {
    let _span = tracing::debug_span!("access.saved_query.inspect_body_replacement").entered();
    let mut context = Context::new(syntax, cancelled, limits);
    context.check()?;
    validate_body_syntax(image, query, native, &mut context)?;
    image
        .inspect_recoverable_query_body_replacement_source(name, native, cancelled)
        .map_err(SavedQueryDefinitionReplacementError::from)
}

fn validate_body_syntax(
    image: &NativeImage,
    query: &Query,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
) -> Result<(), SavedQueryDefinitionReplacementError> {
    match &query.statement {
        Statement::Read(_) if constant::declaration(query).is_some() => {
            constant_parts(query, context)?;
        }
        Statement::Read(_) => select::with_spec(image, query, native, context, |_, _, _| ())?,
        Statement::Update(_) => update::with_spec(query, native, context, |_, _, _| ())?,
        Statement::Delete(_) => delete::with_spec(query, native, context, |_, _, _| ())?,
        _ => return Err(SavedQueryDefinitionReplacementError::Unsupported),
    }
    Ok(())
}

/// Construct an inert, identity-preserving replacement from the complete actual
/// original and proposed models. The resulting body can be a source-free constant,
/// local SELECT, UPDATE or DELETE. Saving and row execution remain separate.
/// This candidate cannot be staged or promoted to a recoverable save plan.
///
/// # Errors
/// Refuses changed originals, unsupported declarations/sources, incomplete native
/// readback, placement or preservation failures, cancellation and either pool.
#[expect(
    clippy::too_many_arguments,
    reason = "Retain original/proposed models, captured DATE, source identity and independent cumulative pools."
)]
pub fn prepare_saved_query_body_replacement_candidate(
    image: NativeImage,
    name: &str,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeQueryBodyReplacementCandidate, SavedQueryDefinitionReplacementError> {
    let _span =
        tracing::debug_span!("access.saved_query.prepare_body_replacement_candidate").entered();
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
        Profile::QueryBody,
    )?;
    let candidate = image.prepare_query_body_replacement(captured.definition, native, cancelled)?;
    if candidate.native_query_id() != captured.native_id {
        return Err(SavedQueryDefinitionReplacementError::Roundtrip);
    }
    verify(
        candidate.candidate_bytes(),
        captured.native_id,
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

/// Observe the actual existing native target and complete supported syntax.
/// This captures neither a DATE nor a candidate or save capability. Future
/// proposed text and physical fit still require independent native construction.
///
/// # Errors
/// Refuses unsupported source/body/declaration profiles, cancellation and either
/// cumulative caller pool. No expression or query input is evaluated.
pub fn inspect_saved_query_definition_replacement_source(
    image: &NativeImage,
    name: &str,
    query: &Query,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, SavedQueryDefinitionReplacementError> {
    let _span = tracing::debug_span!("access.saved_query.inspect_definition_replacement").entered();
    let mut context = Context::new(syntax, cancelled, limits);
    context.check()?;
    match &query.statement {
        Statement::Read(_) => select::with_spec(image, query, native, &mut context, |_, _, _| ())?,
        Statement::Update(_) => update::with_spec(query, native, &mut context, |_, _, _| ())?,
        _ => return Err(SavedQueryDefinitionReplacementError::Unsupported),
    }
    image
        .inspect_query_definition_replacement_source(name, native, cancelled)
        .map_err(SavedQueryDefinitionReplacementError::from)
}

/// Replace complete SELECT/UPDATE metadata at its independently bound identity.
/// The caller supplies DateUpdate once. The native image owns target admission,
/// complete byte preservation and placement; this adapter compares actual full
/// SQL models before and after construction. No input is bound or executed.
/// The result remains a separate inert candidate, without journal/Save authority.
///
/// # Errors
/// Refuses a changed original, unsupported target/proposed body, incomplete
/// readback, source/placement/proof failure, cancellation or either caller pool.
#[expect(
    clippy::too_many_arguments,
    reason = "Retain distinct source, original/proposed models, explicit DATE and cumulative native/syntax pools."
)]
pub fn prepare_saved_query_definition_replacement_candidate(
    image: NativeImage,
    name: &str,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeQueryDefinitionReplacementCandidate, SavedQueryDefinitionReplacementError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_definition_replacement_candidate")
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
        Profile::SelectUpdate,
    )?;
    let native_id = captured.native_id;
    let definition = captured.definition;
    let candidate = image.prepare_query_definition_replacement(definition, native, cancelled)?;
    if candidate.native_query_id() != native_id {
        return Err(SavedQueryDefinitionReplacementError::Roundtrip);
    }
    verify(
        candidate.candidate_bytes(),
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

/// Prepare a normal identity-preserving definition Save through its own nominal
/// original and native recoverable plan. This never promotes candidate bytes,
/// retries another operation, evaluates query inputs or samples a clock.
///
/// # Errors
/// Refuses a changed original, unsupported declaration/source, placement/proof
/// failure, incomplete full-model readback, cancellation or either caller pool.
#[expect(
    clippy::too_many_arguments,
    reason = "Retain source, original/proposed models, captured DATE and both cumulative pools."
)]
pub fn prepare_saved_query_definition_replacement(
    image: NativeImage,
    name: &str,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeQueryDefinitionReplacementPlan, SavedQueryDefinitionReplacementError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_definition_replacement").entered();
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
        Profile::SelectUpdate,
    )?;
    let native_id = captured.native_id;
    let plan = image.plan_recoverable_query_definition_replacement(
        captured.definition,
        native,
        cancelled,
    )?;
    if plan.native_query_id() != native_id {
        return Err(QueryDefinitionReplacementIntentError::IdentityMismatch.into());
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

/// Prepare a four-body identity-preserving Save through its distinct TCQR3
/// original and native recoverable plan. This never promotes candidate bytes,
/// retries another operation, evaluates query inputs or samples a clock.
///
/// # Errors
/// Refuses a changed original, unsupported declaration/source, placement/proof
/// failure, incomplete full-model readback, cancellation or either caller pool.
#[expect(
    clippy::too_many_arguments,
    reason = "Retain source, original/proposed models, captured DATE and both cumulative pools."
)]
pub fn prepare_saved_query_body_replacement(
    image: NativeImage,
    name: &str,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeQueryBodyReplacementPlan, SavedQueryDefinitionReplacementError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_body_replacement").entered();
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
        Profile::QueryBody,
    )?;
    let native_id = captured.native_id;
    let plan =
        image.plan_recoverable_query_body_replacement(captured.definition, native, cancelled)?;
    if plan.native_query_id() != native_id || plan.before_bytes().len() != before_length {
        return Err(QueryBodyReplacementIntentError::IdentityMismatch.into());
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
    definition: QueryDefinitionReplacementDefinition,
}

#[expect(
    clippy::too_many_arguments,
    reason = "Share actual original comparison and declaration capture without combining independent models, DATE or resource pools."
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
    profile: Profile,
) -> Result<Captured, SavedQueryDefinitionReplacementError> {
    let native_id = observe_original(image, name, original, limits, native, syntax, cancelled)?;
    let definition = capture_definition(
        image,
        name,
        proposed,
        captured_update,
        limits,
        native,
        syntax,
        cancelled,
        profile,
    )?;
    Ok(Captured {
        native_id,
        definition,
    })
}

fn observe_original(
    image: &NativeImage,
    name: &str,
    original: &ParsedQuery,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<i32, SavedQueryDefinitionReplacementError> {
    let scope = image.catalog().catalog().scope();
    let stored = read_saved_query_definition(&mut image.reader(), scope, name, native, cancelled)?;
    let actual = reconstruct_saved_query_inspection(stored, limits, syntax, cancelled)?;
    let native_id = actual.definition().origin().native_id();
    if !saved_query_original_matches(original, &actual, limits, syntax, cancelled)? {
        return Err(SavedQueryDefinitionReplacementError::OriginalChanged);
    }
    drop(actual);
    Ok(native_id)
}

#[expect(
    clippy::too_many_arguments,
    reason = "Retain the actual model, chosen profile, captured DATE and independent native/syntax pools."
)]
fn capture_definition(
    image: &NativeImage,
    name: &str,
    proposed: &ParsedQuery,
    captured_update: LegacyDateTime,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
    profile: Profile,
) -> Result<QueryDefinitionReplacementDefinition, SavedQueryDefinitionReplacementError> {
    let mut context = Context::new(syntax, cancelled, limits);
    context.check()?;
    let definition = match &proposed.query().statement {
        Statement::Read(_)
            if matches!(profile, Profile::QueryBody)
                && constant::declaration(proposed.query()).is_some() =>
        {
            let (alias, value) = constant_parts(proposed.query(), &mut context)?;
            QueryDefinitionReplacementDefinition::capture_constant(
                name,
                alias,
                value,
                captured_update,
                native,
                cancelled,
            )?
        }
        Statement::Delete(_) if matches!(profile, Profile::QueryBody) => delete::with_spec(
            proposed.query(),
            native,
            &mut context,
            |spec, native, cancelled| {
                QueryDefinitionReplacementDefinition::capture_delete(
                    name,
                    spec,
                    captured_update,
                    native,
                    cancelled,
                )
            },
        )??,
        Statement::Read(_) => select::with_spec(
            image,
            proposed.query(),
            native,
            &mut context,
            |spec, native, cancelled| {
                QueryDefinitionReplacementDefinition::capture_select(
                    name,
                    spec,
                    captured_update,
                    native,
                    cancelled,
                )
            },
        )??,
        Statement::Update(_) => update::with_spec(
            proposed.query(),
            native,
            &mut context,
            |spec, native, cancelled| {
                QueryDefinitionReplacementDefinition::capture_update(
                    name,
                    spec,
                    captured_update,
                    native,
                    cancelled,
                )
            },
        )??,
        _ => return Err(SavedQueryDefinitionReplacementError::Unsupported),
    };
    Ok(definition)
}

fn constant_parts<'a>(
    query: &'a Query,
    context: &mut Context<'_>,
) -> Result<(&'a str, i32), SavedQueryDefinitionReplacementError> {
    let (_, alias, value) =
        constant::declaration(query).ok_or(SavedQueryDefinitionReplacementError::Unsupported)?;
    context.check()?;
    context
        .budget
        .charge(Resource::Steps, alias.len() as u64 + 1)
        .map_err(SavedReadError::from)?;
    Ok((alias, value))
}

#[expect(
    clippy::too_many_arguments,
    reason = "Bind actual immutable AFTER bytes, exact identity/model/profile and both caller pools in one shared readback owner."
)]
fn verify(
    bytes: &[u8],
    native_id: i32,
    scope: CatalogScope,
    name: &str,
    proposed: &ParsedQuery,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), SavedQueryDefinitionReplacementError> {
    let stored =
        read_saved_query_definition(&mut Cursor::new(bytes), scope, name, native, cancelled)?;
    let actual = reconstruct_saved_query_inspection(stored, limits, syntax, cancelled)?;
    if actual.definition().origin().native_id() != native_id
        || !saved_query_original_matches(proposed, &actual, limits, syntax, cancelled)?
    {
        return Err(SavedQueryDefinitionReplacementError::Roundtrip);
    }
    Ok(())
}
