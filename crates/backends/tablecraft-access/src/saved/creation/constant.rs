//! The original constant creation profile remains closed and nominal.
use super::{SavedQueryCreationError, SavedQueryCreationOptions};
use crate::saved::{SavedReadError, constant, context::Context, reconstruct_saved_read, render};
use std::io::Cursor;
use tablecraft_ace::{
    NativeImage, QueryAttribute, QueryCreationDefinition, QueryCreationIntentError,
    RecoverableNativeQueryCreationPlan, read_saved_query_definition,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_sql::query::Query;

pub(super) fn prepare(
    image: NativeImage,
    query: &Query,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeQueryCreationPlan, SavedQueryCreationError> {
    let _span = tracing::debug_span!("access.saved_query.prepare_creation").entered();
    let mut context = Context::new(syntax, cancelled, options.limits);
    context.check()?;
    let (projection, alias, value) =
        constant::declaration(query).ok_or(SavedQueryCreationError::Unsupported)?;
    context
        .budget
        .charge(Resource::Steps, alias.len() as u64 + 1)
        .map_err(SavedReadError::from)?;
    let body = render::projection(projection, &mut context)?;

    let definition = QueryCreationDefinition::capture(
        options.destination,
        alias,
        value,
        options.captured_at,
        native,
        cancelled,
    )
    .map_err(QueryCreationIntentError::from)?;
    let scope = image.catalog().catalog().scope();
    let plan = image.plan_recoverable_query_creation(definition, native, cancelled)?;
    context.check()?;
    let observed = read_saved_query_definition(
        &mut Cursor::new(plan.after_bytes()),
        scope,
        plan.intent().name(),
        native,
        cancelled,
    )?;
    let actual = reconstruct_saved_read(observed, options.limits, context.budget, cancelled)?;
    context.check()?;
    context
        .budget
        .charge(
            Resource::Steps,
            (alias.len() + body.len() + actual.definition().rows().len()) as u64 + 1,
        )
        .map_err(SavedReadError::from)?;
    let column = actual
        .definition()
        .rows()
        .iter()
        .find(|row| row.attribute() == Some(QueryAttribute::Column));
    if actual.query() != query
        || column.and_then(|row| row.expression()) != Some(body.as_str())
        || actual.definition().origin().native_id() != plan.native_query_id()
    {
        return Err(SavedQueryCreationError::Roundtrip);
    }
    Ok(plan)
}
