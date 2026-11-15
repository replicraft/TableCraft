use super::{SavedSelectQueryDeclarationError as Error, source::ProjectionSource, vector};
use crate::saved::{
    context::Context,
    declaration::{self, comparison_text},
    render,
};
use tablecraft_ace::{
    LocalSelectField, NativeImage, SelectQueryDistinct, SelectQueryPredicate,
    SelectQueryProjection, SelectQuerySort, SelectQuerySource, SelectQuerySpec, SelectQueryTop,
};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::{
    query::{Query, ReadBody, ReadQuery, Statement},
    select::{Expression, Name, Projection, Select, SelectPredicate, TableSource},
};

/// The borrowed declaration exists only while paid rendered leaves are alive.
/// Its actual consumer chooses the nominal creation or replacement constructor;
/// no intermediate creation definition, AST copy or native effect is promoted.
pub(in crate::saved) fn with_spec<T>(
    image: &NativeImage,
    query: &Query,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
    capture: impl FnOnce(SelectQuerySpec<'_>, &mut ResourceBudget, &dyn Fn() -> bool) -> T,
) -> Result<T, Error> {
    let (read, select) = shape(query)?;
    let [TableSource::Table(table)] = select.from.as_slice() else {
        return Err(Error::Unsupported);
    };
    comparison_text(table.name.as_str(), context)?;
    if let Some(alias) = &table.alias {
        comparison_text(alias.as_str(), context)?;
    }

    let parameters = declaration::parameters(&query.parameters, context)?;
    let mut bodies = vector(select.projection.len(), context)?;
    for projection in &select.projection {
        let body = super::projection::projection_body(projection, context)?;
        // Rendered syntax bounds both nodes and retained string bytes in the
        // later exact structural comparison; aliases are paid separately.
        comparison_text(&body, context)?;
        bodies.push(body);
    }
    let mut projections = vector(select.projection.len(), context)?;
    let mut source = ProjectionSource::new(image, table.name.as_str(), native);
    for (projection, body) in select.projection.iter().zip(&bodies) {
        context.check()?;
        projections.push(match projection {
            Projection::Field { field, alias } => {
                if let Some(alias) = alias {
                    comparison_text(alias.as_str(), context)?;
                }
                if source.parameter(field, &query.parameters, context)? {
                    SelectQueryProjection::Expression {
                        expression: body,
                        alias: alias.as_ref().map(Name::as_str),
                    }
                } else {
                    SelectQueryProjection::Field(LocalSelectField {
                        name: field.name.as_str(),
                        qualifier: field.qualifier.as_ref().map(Name::as_str),
                        alias: alias.as_ref().map(Name::as_str),
                    })
                }
            }
            Projection::Wildcard(qualifier) => SelectQueryProjection::Wildcard {
                qualifier: qualifier.as_ref().map(Name::as_str),
            },
            Projection::Expression { alias, .. } => {
                if let Some(alias) = alias {
                    comparison_text(alias.as_str(), context)?;
                }
                SelectQueryProjection::Expression {
                    expression: body,
                    alias: alias.as_ref().map(Name::as_str),
                }
            }
        });
    }

    drop(source);

    let selection = optional_expression(select.selection.as_ref(), context)?;
    let having = optional_expression(select.having.as_ref(), context)?;
    let mut groups = vector(select.group_by.len(), context)?;
    for expression in &select.group_by {
        let text = render::expression(expression, context)?;
        comparison_text(&text, context)?;
        groups.push(text);
    }
    let mut group_refs = vector(groups.len(), context)?;
    for expression in &groups {
        context.check()?;
        group_refs.push(expression.as_str());
    }
    let mut sort_bodies = vector(read.order_by.len(), context)?;
    for sort in &read.order_by {
        let text = render::expression(&sort.expression, context)?;
        comparison_text(&text, context)?;
        sort_bodies.push(text);
    }
    let mut sorts = vector(sort_bodies.len(), context)?;
    for (sort, body) in read.order_by.iter().zip(&sort_bodies) {
        context.check()?;
        sorts.push(SelectQuerySort {
            expression: body,
            descending: sort.descending,
        });
    }

    let spec = SelectQuerySpec {
        source: SelectQuerySource {
            table: table.name.as_str(),
            alias: table.alias.as_ref().map(Name::as_str),
        },
        predicate: predicate(select.predicate),
        parameters: &parameters,
        projections: &projections,
        selection: selection.as_deref(),
        group_by: &group_refs,
        having: having.as_deref(),
        order_by: &sorts,
    };
    Ok(capture(spec, native, context.cancelled))
}

pub(in crate::saved) fn shape(query: &Query) -> Result<(&ReadQuery, &Select), Error> {
    let Statement::Read(read) = &query.statement else {
        return Err(Error::Unsupported);
    };
    let ReadBody::Select(select) = &read.body else {
        return Err(Error::Unsupported);
    };
    let [TableSource::Table(table)] = select.from.as_slice() else {
        return Err(Error::Unsupported);
    };
    if table.database.is_some()
        || select.projection.is_empty()
        || read.owner_access
        || select.owner_access
        || select.into.is_some()
        || select.into_external.is_some()
        || select.external.is_some()
        || matches!(
            select.predicate,
            SelectPredicate::Top { count: 0, .. }
                | SelectPredicate::DistinctTop { count: 0, .. }
                | SelectPredicate::DistinctRowTop { count: 0, .. }
        )
        || !select.order_by.is_empty()
    {
        return Err(Error::Unsupported);
    }
    Ok((read, select))
}

fn optional_expression(
    expression: Option<&Expression>,
    context: &mut Context<'_>,
) -> Result<Option<String>, Error> {
    expression
        .map(|expression| {
            let text = render::expression(expression, context)?;
            comparison_text(&text, context)?;
            Ok(text)
        })
        .transpose()
}

fn predicate(value: SelectPredicate) -> SelectQueryPredicate {
    let (distinct, top) = match value {
        SelectPredicate::All => (SelectQueryDistinct::All, None),
        SelectPredicate::Distinct => (SelectQueryDistinct::Distinct, None),
        SelectPredicate::DistinctRow => (SelectQueryDistinct::DistinctRow, None),
        SelectPredicate::Top { count, percent } => (
            SelectQueryDistinct::All,
            Some(SelectQueryTop { count, percent }),
        ),
        SelectPredicate::DistinctTop { count, percent } => (
            SelectQueryDistinct::Distinct,
            Some(SelectQueryTop { count, percent }),
        ),
        SelectPredicate::DistinctRowTop { count, percent } => (
            SelectQueryDistinct::DistinctRow,
            Some(SelectQueryTop { count, percent }),
        ),
    };
    SelectQueryPredicate { distinct, top }
}
