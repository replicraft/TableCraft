//! Positive owned syntax selection into distinct native QueryDef originals.
mod constant;
mod local;
mod plan;
mod select;
#[cfg(test)]
mod tests;

pub use plan::SavedQueryCreationPlan;
pub use select::{SavedSelectQueryCandidateError, prepare_saved_select_query_creation_candidate};

use super::{SavedReadError, context::Context, render};
use tablecraft_ace::{
    InspectError, LocalSelectQueryCreationIntentError, NativeImage, QueryCreationIntentError,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_sql::{
    ParseLimits,
    query::{Query, ReadBody, Statement},
    select::{Select, SelectPredicate},
};
use thiserror::Error;

/// Explicit new-object facts and bounded SQL formatting policy.
///
/// The caller captures the date once. This adapter never reads a clock or
/// derives native identities, query results or timestamps from existing rows.
#[derive(Clone, Copy, Debug)]
pub struct SavedQueryCreationOptions<'a> {
    /// Exact requested destination name, validated by the native owner.
    pub destination: &'a str,
    /// Exact DATE fact for both catalog creation/update fields.
    pub captured_at: LegacyDateTime,
    /// SQL-owner parse/format bounds; cumulative work uses the separate syntax pool.
    pub limits: ParseLimits,
}

/// Failure before native query creation acquires any durable resources.
#[derive(Debug, Error)]
pub enum SavedQueryCreationError {
    /// Fresh native saved-definition observation, resource or cancellation error.
    #[error(transparent)]
    Native(#[from] InspectError),
    /// Bounded syntax formatting, reconstruction, allocation or cancellation error.
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    /// Native declaration, original binding, source, identity or full-image proof.
    #[error(transparent)]
    Intent(#[from] QueryCreationIntentError),
    /// Native local declaration, source binding or complete-image proof.
    #[error(transparent)]
    LocalIntent(#[from] LocalSelectQueryCreationIntentError),
    /// The owned syntax is outside the selected native creation declarations.
    #[error("query is outside the native SELECT creation profiles")]
    Unsupported,
    /// The complete freshly reconstructed native model differs from the request.
    #[error("created query does not retain the supplied owned model")]
    Roundtrip,
}

impl From<render::Error> for SavedQueryCreationError {
    fn from(error: render::Error) -> Self {
        match error {
            render::Error::Metadata(error) => Self::Metadata(error),
            render::Error::Unsupported => Self::Unsupported,
            render::Error::Roundtrip => Self::Roundtrip,
        }
    }
}

/// Construct a distinct native query original from an already-owned SQL model.
///
/// Positively select the closed signed-LONG constant declaration or one local
/// table with direct fields and genuine wildcards. Both refuse parameters,
/// clauses, modifiers, computed local projections and external selectors.
/// SQL callers pass their parsed Query; Save As callers can pass a real stored
/// definition's reconstructed Query from the same captured image. No AST is
/// cloned, expression evaluated, source expanded or durable namespace created.
/// Native construction and syntax/readback spend separate cumulative pools.
///
/// # Errors
/// Refuses unsupported syntax/native sources, mismatching complete readback,
/// cancellation, fallible allocation and caller-selected resource exhaustion.
/// The returned plan is not an applied save or permission to publish a QueryDef.
pub fn prepare_saved_query_creation(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<SavedQueryCreationPlan, SavedQueryCreationError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_creation").entered();
    Context::new(syntax, cancelled, options.limits).check()?;
    let select = select(query)?;
    if select.from.is_empty() {
        constant::prepare(image, query, options, native, syntax, cancelled)
            .map(SavedQueryCreationPlan::Constant)
    } else {
        local::prepare(image, query, select, options, native, syntax, cancelled)
            .map(SavedQueryCreationPlan::Local)
    }
}

fn select(query: &Query) -> Result<&Select, SavedQueryCreationError> {
    if !query.parameters.is_empty() {
        return Err(SavedQueryCreationError::Unsupported);
    }
    let Statement::Read(read) = &query.statement else {
        return Err(SavedQueryCreationError::Unsupported);
    };
    let ReadBody::Select(select) = &read.body else {
        return Err(SavedQueryCreationError::Unsupported);
    };
    if !read.order_by.is_empty()
        || read.owner_access
        || select.predicate != SelectPredicate::All
        || select.selection.is_some()
        || !select.group_by.is_empty()
        || select.having.is_some()
        || !select.order_by.is_empty()
        || select.owner_access
        || select.into.is_some()
        || select.into_external.is_some()
        || select.external.is_some()
    {
        return Err(SavedQueryCreationError::Unsupported);
    }
    Ok(select)
}
