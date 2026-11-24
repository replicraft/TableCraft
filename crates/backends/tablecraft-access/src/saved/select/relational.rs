//! Relational SELECT lowering borrows one exact syntax model and rendered leaves.
mod source;
mod topology;

use super::{SavedSelectQueryDeclarationError as Error, clauses, lower};
use crate::saved::{context::Context, declaration};
use source::ProjectionSources;
use tablecraft_ace::{NativeImage, RelationalSelectQuerySpec};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::{
    query::{Query, ReadBody, Statement},
    select::TableSource,
};
use topology::Topology;

/// Choose the distinct native relation profile from written syntax before I/O.
/// Actual local source qualification remains the consuming lowerer's job.
pub(in crate::saved) fn has_relational_source(query: &Query) -> bool {
    let Statement::Read(read) = &query.statement else {
        return false;
    };
    let ReadBody::Select(selected) = &read.body else {
        return false;
    };
    selected.from.len() > 1
        || matches!(
            selected.from.as_slice(),
            [TableSource::Join { .. } | TableSource::Group { .. }]
        )
}

pub(in crate::saved) fn with_spec<T>(
    image: &NativeImage,
    query: &Query,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
    capture: impl FnOnce(RelationalSelectQuerySpec<'_>, &mut ResourceBudget, &dyn Fn() -> bool) -> T,
) -> Result<T, Error> {
    let (read, select) = lower::body(query)?;
    let topology = Topology::capture(&select.from, context)?;
    let nodes = topology.nodes(context)?;
    let parameters = declaration::parameters(&query.parameters, context)?;
    let bodies = clauses::projection_bodies(&select.projection, context)?;
    let mut sources = ProjectionSources::new(image, &topology.sources, native, context)?;
    let projections =
        clauses::projections(&select.projection, &bodies, context, |field, context| {
            sources.parameter(field, &query.parameters, context)
        })?;
    drop(sources);

    let cancelled = context.cancelled;
    clauses::with_clauses(
        read,
        select,
        &parameters,
        &projections,
        context,
        |clauses| {
            capture(
                RelationalSelectQuerySpec {
                    sources: &topology.sources,
                    nodes: &nodes,
                    roots: &topology.roots,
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
