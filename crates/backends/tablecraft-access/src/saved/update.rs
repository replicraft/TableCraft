//! Inert saved UPDATE syntax; no retrieval, source binding or action capability.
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
    query::{Assignment, Query, Statement, Update},
    select::Expression,
};

pub(super) const FAMILY: u32 = 0x30;

const UPDATE_CARRIER: &str = "UPDATE [t] SET [c]=0";
const UPDATE_CARRIER_TOKENS: usize = 6;

/// Reconstructed UPDATE syntax and its original immutable native fragments.
/// This is neither a retrieval query nor permission to execute an action.
pub struct SavedUpdate {
    definition: SavedQueryDefinition,
    query: Query,
}

impl SavedUpdate {
    /// Actual scoped native identity, catalog flags and unchanged stored rows.
    pub fn definition(&self) -> &SavedQueryDefinition {
        &self.definition
    }

    /// Owned SQL UPDATE and declarations; names and values remain unbound.
    pub fn query(&self) -> &Query {
        &self.query
    }
}

/// Reconstruct qualified UPDATE fragments without binding, prompting or execution.
/// Ordered assignments retain Name2 targets, right-hand expressions, parameters,
/// named/derived sources and the existing guarded join-forest profile. Unsupported
/// modifiers and unrelated role payloads refuse rather than become SELECT syntax.
///
/// # Errors
/// Returns typed metadata, syntax, allocation, cancellation and caller-budget
/// failures. This never opens providers, reads user records or grants write rights.
pub fn reconstruct_saved_update(
    definition: SavedQueryDefinition,
    limits: ParseLimits,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<SavedUpdate, SavedReadError> {
    let _span = tracing::debug_span!("access.saved_update.reconstruct").entered();
    let mut context = Context::new(budget, cancelled, limits);
    context.check()?;
    let rows = ordering::read(&definition, &mut context)?;
    let fragments = fragments::validate(&definition, &rows, &mut context)?;
    let mut assignments = context.reserve(fragments.assignments)?;
    for &row in &rows {
        context.check()?;
        if row.attribute() != Some(QueryAttribute::Column) {
            continue;
        }
        let target = row.name2().ok_or(SavedReadError::InvalidMetadata)?;
        let Expression::Field(target) = context.expression(target)? else {
            return Err(SavedReadError::InvalidMetadata);
        };
        assignments.push(Assignment {
            target,
            value: context.expression(expression(row)?)?,
        });
    }
    let sources = relations::read(&fragments.relations, &mut context)?;
    let parameters = parameters::read(&rows, fragments.parameters, &mut context)?;
    let selection = fragments
        .selection
        .map(|row| context.expression(expression(row)?))
        .transpose()?;
    context.construction(UPDATE_CARRIER.len(), UPDATE_CARRIER_TOKENS)?;
    let query = Query {
        parameters,
        statement: Statement::Update(Box::new(Update {
            sources,
            assignments,
            selection,
        })),
    };
    context.check()?;
    Ok(SavedUpdate { definition, query })
}
