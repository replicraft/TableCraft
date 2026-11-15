use super::{SavedSelectQueryCandidateError as Error, parameters};
use crate::saved::context::Context;
use tablecraft_sql::query::Query;

pub(super) fn matches(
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
