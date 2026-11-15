//! Fresh native reconstruction proves the whole AST and semantic declarations.
use super::SavedUpdateQueryCandidateError as Error;
use crate::saved::{
    context::Context, creation::SavedQueryCreationOptions, declaration, reconstruct_saved_update,
};
use std::io::Cursor;
use tablecraft_ace::{NativeUpdateQueryCreationCandidate, read_saved_query_definition};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_model::CatalogScope;
use tablecraft_sql::query::Query;

pub(super) fn verify(
    candidate: &NativeUpdateQueryCreationCandidate,
    scope: CatalogScope,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
) -> Result<(), Error> {
    let observed = read_saved_query_definition(
        &mut Cursor::new(candidate.candidate_bytes()),
        scope,
        options.destination,
        native,
        context.cancelled,
    )?;
    let actual =
        reconstruct_saved_update(observed, options.limits, context.budget, context.cancelled)?;
    if actual.definition().origin().native_id() != candidate.native_query_id()
        || !declaration::matches(query, actual.query(), context)?
    {
        return Err(Error::Roundtrip);
    }
    Ok(())
}
