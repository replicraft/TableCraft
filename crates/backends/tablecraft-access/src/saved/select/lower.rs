use super::{SavedSelectQueryDeclarationError as Error, clauses, source::ProjectionSource};
use crate::saved::{
    context::Context,
    declaration::{self, comparison_text},
};
use tablecraft_ace::{NativeImage, SelectQuerySource, SelectQuerySpec};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::{
    query::{Query, ReadBody, ReadQuery, Statement},
    select::{Name, Select, SelectPredicate, TableSource},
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
    let bodies = clauses::projection_bodies(&select.projection, context)?;
    let mut source = ProjectionSource::new(image, table.name.as_str(), native);
    let projections =
        clauses::projections(&select.projection, &bodies, context, |field, context| {
            source.parameter(field, &query.parameters, context)
        })?;
    drop(source);

    let cancelled = context.cancelled;
    clauses::with_clauses(
        read,
        select,
        &parameters,
        &projections,
        context,
        |clauses| {
            capture(
                SelectQuerySpec {
                    source: SelectQuerySource {
                        table: table.name.as_str(),
                        alias: table.alias.as_ref().map(Name::as_str),
                    },
                    predicate: clauses.predicate,
                    parameters: clauses.parameters,
                    projections: clauses.projections,
                    selection: clauses.selection,
                    group_by: clauses.group_by,
                    having: clauses.having,
                    order_by: clauses.order_by,
                },
                native,
                cancelled,
            )
        },
    )
}

pub(in crate::saved) fn shape(query: &Query) -> Result<(&ReadQuery, &Select), Error> {
    let (read, select) = body(query)?;
    let [TableSource::Table(table)] = select.from.as_slice() else {
        return Err(Error::Unsupported);
    };
    if table.database.is_some() {
        return Err(Error::Unsupported);
    }
    Ok((read, select))
}

pub(super) fn body(query: &Query) -> Result<(&ReadQuery, &Select), Error> {
    let Statement::Read(read) = &query.statement else {
        return Err(Error::Unsupported);
    };
    let ReadBody::Select(select) = &read.body else {
        return Err(Error::Unsupported);
    };
    if select.projection.is_empty()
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
