use super::{SavedSelectQueryDeclarationError as Error, parameters};
use crate::saved::context::Context;
use crate::saved::reconstruct_saved_read;
use std::io::Cursor;
use tablecraft_ace::read_saved_query_definition;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, query::Query};

pub(in crate::saved) fn matches(
    expected: &Query,
    actual: &Query,
    context: &mut Context<'_>,
) -> Result<bool, Error> {
    context.check()?;
    if expected.parameters.len() != actual.parameters.len() {
        return Ok(false);
    }
    for (expected, actual) in expected.parameters.iter().zip(&actual.parameters) {
        let expected_type = parameters::resolve(expected, context)?;
        let actual_type = parameters::resolve(actual, context)?;
        if expected.name != actual.name
            || expected_type.family().is_none()
            || expected_type.family() != actual_type.family()
            || expected_type.parameter_type() != actual_type.parameter_type()
        {
            return Ok(false);
        }
    }
    // Lowering already paid every expected statement node/string through bounded
    // leaf formatting, source names and aliases. Native reconstruction separately
    // paid its actual model. Only ordered parameter type spelling is normalized;
    // aliases, wildcard placement, predicates and every statement AST stay exact.
    context.check()?;
    Ok(expected.statement == actual.statement)
}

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
        || !matches(query, actual.query(), context)?
    {
        return Err(Error::Roundtrip);
    }
    Ok(())
}
