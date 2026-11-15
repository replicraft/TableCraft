use super::SavedSelectQueryDeclarationError as Error;
use crate::saved::reconstruct_saved_read;
use crate::saved::{context::Context, declaration};
use std::io::Cursor;
use tablecraft_ace::read_saved_query_definition;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, query::Query};

#[expect(
    clippy::too_many_arguments,
    reason = "Keep exact target identity, model, syntax bounds and independent native/syntax pools explicit."
)]
pub(in crate::saved) fn verify(
    bytes: &[u8],
    native_id: i32,
    scope: CatalogScope,
    query: &Query,
    name: &str,
    limits: ParseLimits,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
) -> Result<(), Error> {
    let observed = read_saved_query_definition(
        &mut Cursor::new(bytes),
        scope,
        name,
        native,
        context.cancelled,
    )?;
    let actual = reconstruct_saved_read(observed, limits, context.budget, context.cancelled)?;
    context.check()?;
    if actual.definition().origin().native_id() != native_id
        || !declaration::matches(query, actual.query(), context)?
    {
        return Err(Error::Roundtrip);
    }
    Ok(())
}
