//! Positive owned syntax selection into distinct native QueryDef originals.
mod constant;
mod local;
mod plan;
mod relational;
mod select;
#[cfg(test)]
mod tests;

pub use plan::SavedQueryCreationPlan;
pub use relational::{
    SavedRelationalSelectQueryCandidateError,
    prepare_saved_relational_select_query_creation_candidate,
};
pub use select::{SavedSelectQueryCandidateError, prepare_saved_select_query_creation_candidate};

use super::{
    SavedReadError, context::Context, delete_creation, render, select as declaration,
    update_creation,
};
use tablecraft_ace::{
    DeleteQueryCreationIntentError, InspectError, LocalSelectQueryCreationIntentError, NativeImage,
    QueryCreationIntentError, RelationalSelectQueryCreationIntentError,
    SelectQueryCreationIntentError, UpdateQueryCreationIntentError,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_sql::{
    ParseLimits,
    query::{Query, ReadBody, ReadQuery, Statement},
    select::{Projection, Select, SelectPredicate, TableSource},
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
    /// Native clause-bearing SELECT original, source or complete-image proof.
    #[error(transparent)]
    SelectIntent(#[from] SelectQueryCreationIntentError),
    /// Relational SELECT original, all-source identity or complete proof refused.
    #[error(transparent)]
    RelationalIntent(#[from] RelationalSelectQueryCreationIntentError),
    /// UPDATE original, native source or complete-image proof refused.
    #[error(transparent)]
    UpdateIntent(#[from] UpdateQueryCreationIntentError),
    /// DELETE original, native source or complete-image proof refused.
    #[error(transparent)]
    DeleteIntent(#[from] DeleteQueryCreationIntentError),
    /// The owned syntax is outside the selected native creation declarations.
    #[error("query is outside the native query creation profiles")]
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
/// Positively select the closed signed-LONG constant declaration, the existing
/// unadorned direct-field/wildcard family, or the qualified clause-bearing local
/// SELECT family, relational local SELECT, or complete one-local-source
/// UPDATE/DELETE declarations. External and other unsupported shapes refuse. Actions are
/// metadata here; preparing or saving a definition never executes its rows.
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
    if matches!(&query.statement, Statement::Update(_)) {
        return update_creation::prepare(image, query, options, native, syntax, cancelled)
            .map(SavedQueryCreationPlan::Update);
    }
    if matches!(&query.statement, Statement::Delete(_)) {
        return delete_creation::prepare(image, query, options, native, syntax, cancelled)
            .map(SavedQueryCreationPlan::Delete);
    }
    let (read, selected) = read_select(query)?;
    if selected.from.is_empty() {
        select(query)?;
        return constant::prepare(image, query, options, native, syntax, cancelled)
            .map(SavedQueryCreationPlan::Constant);
    }
    if selected.from.len() > 1
        || matches!(
            selected.from.as_slice(),
            [TableSource::Join { .. } | TableSource::Group { .. }]
        )
    {
        // Written relation shape selects TCQC6 before consuming the image.
        // Lowering must establish actual local sources/topology before planning;
        // native failure never retries an older single-source original.
        return relational::prepare(image, query, options, native, syntax, cancelled)
            .map(SavedQueryCreationPlan::Relational);
    }
    if unadorned(query, read, selected)
        && selected.projection.iter().all(|projection| {
            matches!(
                projection,
                Projection::Field { .. } | Projection::Wildcard(_)
            )
        })
    {
        return local::prepare(image, query, selected, options, native, syntax, cancelled)
            .map(SavedQueryCreationPlan::Local);
    }
    // This is positive written shape admission before consuming the source.
    // Native failure remains terminal; no older family is retried.
    declaration::lower::shape(query).map_err(SavedSelectQueryCandidateError::from)?;
    select::prepare(image, query, options, native, syntax, cancelled)
        .map(SavedQueryCreationPlan::Select)
}

fn read_select(query: &Query) -> Result<(&ReadQuery, &Select), SavedQueryCreationError> {
    let Statement::Read(read) = &query.statement else {
        return Err(SavedQueryCreationError::Unsupported);
    };
    let ReadBody::Select(select) = &read.body else {
        return Err(SavedQueryCreationError::Unsupported);
    };
    Ok((read, select))
}

fn unadorned(query: &Query, read: &ReadQuery, select: &Select) -> bool {
    query.parameters.is_empty()
        && read.order_by.is_empty()
        && !read.owner_access
        && select.predicate == SelectPredicate::All
        && select.selection.is_none()
        && select.group_by.is_empty()
        && select.having.is_none()
        && select.order_by.is_empty()
        && !select.owner_access
        && select.into.is_none()
        && select.into_external.is_none()
        && select.external.is_none()
}

fn select(query: &Query) -> Result<&Select, SavedQueryCreationError> {
    let (read, selected) = read_select(query)?;
    if !unadorned(query, read, selected) {
        return Err(SavedQueryCreationError::Unsupported);
    }
    Ok(selected)
}
