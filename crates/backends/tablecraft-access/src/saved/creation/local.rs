//! Borrowed SQL fields and genuine wildcard syntax into the native local family.
use super::{SavedQueryCreationError as Error, SavedQueryCreationOptions};
use crate::saved::{SavedReadError, context::Context, reconstruct_saved_read, render};
use std::fmt::{self, Display, Write};
use std::io::Cursor;
use tablecraft_ace::{
    LocalSelectField, LocalSelectProjection, LocalSelectQueryCreationDefinition,
    LocalSelectQueryCreationIntentError, NativeImage, QueryAttribute,
    RecoverableNativeLocalSelectQueryCreationPlan, read_saved_query_definition,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_sql::{
    query::Query,
    select::{Name, Projection, Select, TableSource},
};

struct Wildcard<'a>(Option<&'a Name>);

impl Display for Wildcard<'_> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(qualifier) = self.0 {
            write!(output, "{qualifier}.")?;
        }
        output.write_char('*')
    }
}

pub(super) fn prepare(
    image: NativeImage,
    query: &Query,
    select: &Select,
    options: SavedQueryCreationOptions<'_>,
    native: &mut ResourceBudget,
    syntax: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<RecoverableNativeLocalSelectQueryCreationPlan, Error> {
    let [TableSource::Table(table)] = select.from.as_slice() else {
        return Err(Error::Unsupported);
    };
    if table.database.is_some() || select.projection.is_empty() {
        return Err(Error::Unsupported);
    }
    let mut context = Context::new(syntax, cancelled, options.limits);
    // Reject every unsupported projection before allocating declarations or
    // calling native metadata. A failed family is never retried as another one.
    for projection in &select.projection {
        context.check()?;
        if !matches!(
            projection,
            Projection::Field { .. } | Projection::Wildcard(_)
        ) {
            return Err(Error::Unsupported);
        }
    }
    context
        .budget
        .charge_allocation(
            select.projection.len() as u64,
            size_of::<LocalSelectProjection<'_>>() as u64,
        )
        .map_err(SavedReadError::from)?;
    let mut projections = Vec::new();
    projections
        .try_reserve_exact(select.projection.len())
        .map_err(|_| SavedReadError::Allocation)?;
    for projection in &select.projection {
        context.check()?;
        projections.push(match projection {
            Projection::Field { field, alias } => LocalSelectProjection::Field(LocalSelectField {
                name: field.name.as_str(),
                qualifier: field.qualifier.as_ref().map(Name::as_str),
                alias: alias.as_ref().map(Name::as_str),
            }),
            Projection::Wildcard(qualifier) => LocalSelectProjection::Wildcard {
                qualifier: qualifier.as_ref().map(Name::as_str),
            },
            Projection::Expression { .. } => return Err(Error::Unsupported),
        });
        // This is a syntax-only readback of the actual SQL-owned spelling.
        // The general expression-edit renderer retains its wildcard refusal.
        projection_body(projection, &mut context)?;
    }
    let definition = LocalSelectQueryCreationDefinition::capture(
        options.destination,
        table.name.as_str(),
        table.alias.as_ref().map(Name::as_str),
        &projections,
        options.captured_at,
        native,
        cancelled,
    )
    .map_err(LocalSelectQueryCreationIntentError::from)?;
    let scope = image.catalog().catalog().scope();
    let plan = image.plan_recoverable_local_select_query_creation(definition, native, cancelled)?;
    let observed = read_saved_query_definition(
        &mut Cursor::new(plan.after_bytes()),
        scope,
        plan.intent().name(),
        native,
        cancelled,
    )?;
    let actual = reconstruct_saved_read(observed, options.limits, context.budget, cancelled)?;
    context.check()?;
    if actual.definition().origin().native_id() != plan.native_query_id() {
        return Err(Error::Roundtrip);
    }
    let mut columns = actual
        .definition()
        .rows()
        .iter()
        .filter(|row| row.attribute() == Some(QueryAttribute::Column));
    for projection in &select.projection {
        context.check()?;
        let expected = projection_body(projection, &mut context)?;
        let Some(column) = columns.next() else {
            return Err(Error::Roundtrip);
        };
        context
            .budget
            .charge(Resource::Steps, expected.len() as u64)
            .map_err(SavedReadError::from)?;
        if column.expression() != Some(expected.as_str()) {
            return Err(Error::Roundtrip);
        }
    }
    if columns.next().is_some() {
        return Err(Error::Roundtrip);
    }
    // Pay complete structural comparison through the syntax owner, including
    // source/alias/ordered projection names, without evaluating or scanning rows.
    comparison_work(query, &mut context)?;
    if actual.query() != query {
        return Err(Error::Roundtrip);
    }
    Ok(plan)
}

pub(super) fn projection_body(
    value: &Projection,
    context: &mut Context<'_>,
) -> Result<String, render::Error> {
    match value {
        Projection::Wildcard(qualifier) => {
            let text = render::text(&Wildcard(qualifier.as_ref()), context)?;
            if context.projection(&text)? != *value {
                return Err(render::Error::Roundtrip);
            }
            Ok(text)
        }
        _ => render::projection(value, context),
    }
}

fn comparison_work(query: &Query, context: &mut Context<'_>) -> Result<(), Error> {
    let select = super::select(query)?;
    for source in &select.from {
        context.check()?;
        let TableSource::Table(table) = source else {
            return Err(Error::Unsupported);
        };
        context
            .budget
            .charge(
                Resource::Steps,
                table.name.as_str().len() as u64
                    + table.alias.as_ref().map_or(0, |name| name.as_str().len()) as u64
                    + 1,
            )
            .map_err(SavedReadError::from)?;
    }
    for projection in &select.projection {
        context.check()?;
        let length = match projection {
            Projection::Field { field, alias } => {
                field.name.as_str().len()
                    + field
                        .qualifier
                        .as_ref()
                        .map_or(0, |name| name.as_str().len())
                    + alias.as_ref().map_or(0, |name| name.as_str().len())
            }
            Projection::Wildcard(qualifier) => {
                qualifier.as_ref().map_or(0, |name| name.as_str().len())
            }
            Projection::Expression { .. } => return Err(Error::Unsupported),
        };
        context
            .budget
            .charge(Resource::Steps, length as u64 + 1)
            .map_err(SavedReadError::from)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
