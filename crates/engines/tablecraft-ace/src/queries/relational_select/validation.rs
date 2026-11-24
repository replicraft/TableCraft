//! Paid validation of decoded owned data without granting constructive authority.
use super::{NativeRelationalSelectDeclaration, NativeRelationalSelectNode, validate_parts};
use crate::{
    InspectError, RelationalSelectQueryNode, SelectQuerySource,
    header::check,
    queries::select::{
        validation::{self, Error},
        view::SelectView,
    },
};
use tablecraft_core::limits::ResourceBudget;

pub(crate) fn validate(
    value: &NativeRelationalSelectDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    validation::name(value.name(), budget, cancelled)?;
    // These paid carriers borrow every existing string. No declaration payload
    // or schema snapshot is copied while checking a decoded data owner.
    let mut sources = vector(value.sources().len(), budget, cancelled)?;
    for source in value.sources() {
        check(budget, cancelled)?;
        sources.push(SelectQuerySource {
            table: source.table(),
            alias: source.alias(),
        });
    }
    let mut nodes = vector(value.nodes().len(), budget, cancelled)?;
    for node in value.nodes() {
        check(budget, cancelled)?;
        nodes.push(match node {
            NativeRelationalSelectNode::Source { occurrence } => {
                RelationalSelectQueryNode::Source {
                    occurrence: *occurrence,
                }
            }
            NativeRelationalSelectNode::Join {
                left_node,
                right_node,
                left_endpoint_occurrence,
                right_endpoint_occurrence,
                kind,
                condition,
            } => RelationalSelectQueryNode::Join {
                left_node: *left_node,
                right_node: *right_node,
                left_endpoint_occurrence: *left_endpoint_occurrence,
                right_endpoint_occurrence: *right_endpoint_occurrence,
                kind: *kind,
                condition,
            },
        });
    }
    validate_parts(&sources, &nodes, value.roots(), budget, cancelled)?;
    validation::validate_clauses(SelectView::from(value), budget, cancelled)
}

fn vector<T>(
    count: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<T>, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(count as u64, size_of::<T>() as u64)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    Ok(result)
}
