//! Paid SELECT leaf rendering shared by distinct native source declarations.
use super::{SavedSelectQueryDeclarationError as Error, vector};
use crate::saved::{context::Context, declaration::comparison_text, render};
use tablecraft_ace::{
    LocalSelectField, SelectQueryDistinct, SelectQueryParameter, SelectQueryPredicate,
    SelectQueryProjection, SelectQuerySort, SelectQueryTop,
};
use tablecraft_sql::{
    query::ReadQuery,
    select::{Expression, FieldReference, Name, Projection, Select, SelectPredicate},
};

/// This view borrows the one owning leaf buffers until native capture completes.
pub(super) struct Clauses<'a> {
    pub predicate: SelectQueryPredicate,
    pub parameters: &'a [SelectQueryParameter<'a>],
    pub projections: &'a [SelectQueryProjection<'a>],
    pub selection: Option<&'a str>,
    pub group_by: &'a [&'a str],
    pub having: Option<&'a str>,
    pub order_by: &'a [SelectQuerySort<'a>],
}

pub(super) fn projection_bodies(
    projections: &[Projection],
    context: &mut Context<'_>,
) -> Result<Vec<String>, Error> {
    let mut bodies = vector(projections.len(), context)?;
    for projection in projections {
        let body = super::projection::projection_body(projection, context)?;
        // Rendered syntax pays both the later structural comparison's nodes and
        // retained text. The output alias is paid separately below.
        comparison_text(&body, context)?;
        bodies.push(body);
    }
    Ok(bodies)
}

pub(super) fn projections<'a>(
    projections: &'a [Projection],
    bodies: &'a [String],
    context: &mut Context<'_>,
    mut parameter: impl FnMut(&FieldReference, &mut Context<'_>) -> Result<bool, Error>,
) -> Result<Vec<SelectQueryProjection<'a>>, Error> {
    if projections.len() != bodies.len() {
        return Err(Error::Roundtrip);
    }
    let mut result = vector(projections.len(), context)?;
    for (projection, body) in projections.iter().zip(bodies) {
        context.check()?;
        result.push(match projection {
            Projection::Field { field, alias } => {
                if let Some(alias) = alias {
                    comparison_text(alias.as_str(), context)?;
                }
                if parameter(field, context)? {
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
    Ok(result)
}

pub(super) fn with_clauses<T>(
    read: &ReadQuery,
    select: &Select,
    parameters: &[SelectQueryParameter<'_>],
    projections: &[SelectQueryProjection<'_>],
    context: &mut Context<'_>,
    capture: impl FnOnce(Clauses<'_>) -> T,
) -> Result<T, Error> {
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
    Ok(capture(Clauses {
        predicate: predicate(select.predicate),
        parameters,
        projections,
        selection: selection.as_deref(),
        group_by: &group_refs,
        having: having.as_deref(),
        order_by: &sorts,
    }))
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
