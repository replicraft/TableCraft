//! The original constant creation profile remains closed and nominal.
use super::{SavedQueryCreationError, SavedQueryCreationOptions};
use crate::saved::{SavedReadError, context::Context, reconstruct_saved_read, render};
use std::io::Cursor;
use tablecraft_ace::{
    NativeImage, QueryAttribute, QueryCreationDefinition, QueryCreationIntentError,
    RecoverableNativeQueryCreationPlan, read_saved_query_definition,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_sql::{
    query::{Query, ReadBody, Statement},
    select::{Expression, Projection, SelectPredicate},
};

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
    let (projection, alias, value) = constant(query)?;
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

fn constant(query: &Query) -> Result<(&Projection, &str, i32), SavedQueryCreationError> {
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
        || !select.from.is_empty()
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
    let [
        projection @ Projection::Expression {
            expression: Expression::Integer(value),
            alias: Some(alias),
        },
    ] = select.projection.as_slice()
    else {
        return Err(SavedQueryCreationError::Unsupported);
    };
    let value = i32::try_from(*value).map_err(|_| SavedQueryCreationError::Unsupported)?;
    Ok((projection, alias.as_str(), value))
}
