//! Inert saved DELETE syntax, separate from retrieval and row-action authority.
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub(super) mod declaration;
mod fragments;
#[cfg(test)]
mod tests;

use super::{
    SavedReadError, context::Context, fragments::expression, ordering, parameters, relations,
};
use tablecraft_ace::{QueryAttribute, SavedQueryDefinition};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::{
    ParseLimits,
    query::{Delete, Query, Statement},
    select::Projection,
};

pub(super) const FAMILY: u32 = 0x20;

const DELETE_CARRIER: &str = "DELETE FROM [t]";
const DELETE_CARRIER_TOKENS: usize = 3;

/// Owned DELETE syntax and its unchanged original native definition.
pub struct SavedDelete {
    definition: SavedQueryDefinition,
    query: Query,
}

impl SavedDelete {
    /// Actual scoped identity and preserved native catalog/fragment metadata.
    pub fn definition(&self) -> &SavedQueryDefinition {
        &self.definition
    }

    /// Inert owned DELETE model and ordered parameter declarations.
    pub fn query(&self) -> &Query {
        &self.query
    }
}

/// Reconstruct DELETE metadata without source binding, prompting or execution.
/// Global star and ordered qualified table wildcards retain their distinct native
/// representation. Arbitrary native field-list targets have no equivalent in
/// the owned DELETE model and explicitly refuse rather than become wildcards.
///
/// # Errors
/// Refuses inconsistent/unsupported metadata, unrepresentable target expressions,
/// syntax, allocation, cancellation and cumulative caller-resource failures.
pub fn reconstruct_saved_delete(
    definition: SavedQueryDefinition,
    limits: ParseLimits,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<SavedDelete, SavedReadError> {
    let _span = tracing::debug_span!("access.saved_delete.reconstruct").entered();
    let mut context = Context::new(budget, cancelled, limits);
    context.check()?;
    let rows = ordering::read(&definition, &mut context)?;
    let fragments = fragments::validate(&definition, &rows, &mut context)?;
    let mut targets = context.reserve(fragments.targets)?;
    for &row in &rows {
        context.check()?;
        if row.attribute() != Some(QueryAttribute::Column) {
            continue;
        }
        let Projection::Wildcard(Some(target)) = context.projection(expression(row)?)? else {
            return Err(SavedReadError::Unsupported);
        };
        targets.push(target);
    }
    let sources = relations::read(&fragments.relations, &mut context)?;
    let parameters = parameters::read(&rows, fragments.parameters, &mut context)?;
    let selection = fragments
        .selection
        .map(|row| context.expression(expression(row)?))
        .transpose()?;
    context.construction(DELETE_CARRIER.len(), DELETE_CARRIER_TOKENS)?;
    let query = Query {
        parameters,
        statement: Statement::Delete(Box::new(Delete {
            distinct_row: fragments.distinct_row,
            targets,
            sources,
            selection,
        })),
    };
    context.check()?;
    Ok(SavedDelete { definition, query })
}
