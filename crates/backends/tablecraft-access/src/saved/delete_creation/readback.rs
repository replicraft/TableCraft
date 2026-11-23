//! Actual native readback binds the complete DELETE body and semantic declarations.
use super::SavedDeleteQueryCandidateError as Error;
use crate::saved::{
    context::Context, creation::SavedQueryCreationOptions, declaration, reconstruct_saved_delete,
};
use std::io::Cursor;
use tablecraft_ace::read_saved_query_definition;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_model::CatalogScope;
use tablecraft_sql::query::Query;

pub(super) fn verify(
    bytes: &[u8],
    native_id: i32,
    scope: CatalogScope,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
) -> Result<(), Error> {
    let observed = read_saved_query_definition(
        &mut Cursor::new(bytes),
        scope,
        options.destination,
        native,
        context.cancelled,
    )?;
    let actual =
        reconstruct_saved_delete(observed, options.limits, context.budget, context.cancelled)?;
    if actual.definition().origin().native_id() != native_id
        || !declaration::matches(query, actual.query(), context)?
    {
        return Err(Error::Roundtrip);
    }
    Ok(())
}
