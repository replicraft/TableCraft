//! Distinct relational declaration capture over shared SELECT clause owners.
use super::super::{
    declaration::{copy_optional, name, vector},
    select::clauses::{self, Input},
    text::copy_text,
};
use crate::{
    NativeRelationalSelectDeclaration, NativeRelationalSelectNode, NativeRelationalSelectSource,
    QueryAttribute, QueryCreationError, RelationalSelectQueryNode, RelationalSelectQuerySpec,
    header::check, queries::relational_select::validate_topology,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

const BASE_BOUNDARY_FRAGMENTS: usize = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::End,
]
.len();

/// Captured relational creation input; actual source admission happens on consume.
pub struct RelationalSelectQueryCreationDefinition {
    pub(crate) declaration: NativeRelationalSelectDeclaration,
}

impl RelationalSelectQueryCreationDefinition {
    /// Capture exact local relations and shared clauses without running SQL.
    ///
    /// # Errors
    /// Refuses invalid labels, unrepresentable native topology, wrong qualifiers,
    /// unsupported clause carriers, count overflow, allocation, limits or cancellation.
    pub fn capture(
        destination: &str,
        spec: RelationalSelectQuerySpec<'_>,
        captured_at: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        Ok(Self {
            declaration: capture_declaration(destination, spec, captured_at, budget, cancelled)?,
        })
    }

    pub(crate) fn into_declaration(self) -> NativeRelationalSelectDeclaration {
        self.declaration
    }

    pub(crate) fn from_declaration(
        declaration: NativeRelationalSelectDeclaration,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        crate::queries::relational_select::validation::validate(&declaration, budget, cancelled)
            .map_err(clauses::validation_error)?;
        Ok(Self { declaration })
    }

    /// Exact immutable declaration retained for independent native proof.
    pub fn declaration(&self) -> &NativeRelationalSelectDeclaration {
        &self.declaration
    }
}

pub(crate) fn capture_declaration(
    destination: &str,
    spec: RelationalSelectQuerySpec<'_>,
    captured_at: LegacyDateTime,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeRelationalSelectDeclaration, QueryCreationError> {
    name(destination, budget, cancelled)?;
    validate_topology(&spec, budget, cancelled).map_err(clauses::validation_error)?;
    let mut labels = vector(spec.sources.len(), budget, cancelled)?;
    for source in spec.sources {
        check(budget, cancelled)?;
        labels.push(source.alias.unwrap_or(source.table));
    }
    let mut joins = 0_usize;
    for node in spec.nodes {
        check(budget, cancelled)?;
        if matches!(node, RelationalSelectQueryNode::Join { .. }) {
            joins = joins.checked_add(1).ok_or(QueryCreationError::Definition)?;
        }
    }
    let base_fragments = spec
        .sources
        .len()
        .checked_add(joins)
        .and_then(|count| count.checked_add(BASE_BOUNDARY_FRAGMENTS))
        .ok_or(QueryCreationError::Definition)?;
    let clauses = clauses::capture(
        Input {
            predicate: spec.predicate,
            parameters: spec.parameters,
            projections: spec.projections,
            selection: spec.selection,
            group_by: spec.group_by,
            having: spec.having,
            order_by: spec.order_by,
        },
        &labels,
        base_fragments,
        budget,
        cancelled,
    )?
    .finish(budget, cancelled)?;
    drop(labels);

    let mut sources = vector(spec.sources.len(), budget, cancelled)?;
    for source in spec.sources {
        check(budget, cancelled)?;
        sources.push(NativeRelationalSelectSource {
            table: copy_text(source.table, budget, cancelled)?,
            alias: copy_optional(source.alias, budget, cancelled)?,
        });
    }
    let mut nodes = vector(spec.nodes.len(), budget, cancelled)?;
    for node in spec.nodes {
        check(budget, cancelled)?;
        nodes.push(match *node {
            RelationalSelectQueryNode::Source { occurrence } => {
                NativeRelationalSelectNode::Source { occurrence }
            }
            RelationalSelectQueryNode::Join {
                left_node,
                right_node,
                left_endpoint_occurrence,
                right_endpoint_occurrence,
                kind,
                condition,
            } => NativeRelationalSelectNode::Join {
                left_node,
                right_node,
                left_endpoint_occurrence,
                right_endpoint_occurrence,
                kind,
                condition: copy_text(condition, budget, cancelled)?,
            },
        });
    }
    let mut roots = vector(spec.roots.len(), budget, cancelled)?;
    for root in spec.roots {
        check(budget, cancelled)?;
        roots.push(*root);
    }
    let declaration = NativeRelationalSelectDeclaration {
        name: copy_text(destination, budget, cancelled)?,
        sources,
        nodes,
        roots,
        clauses,
        captured_at,
    };
    declaration
        .fragment_count()
        .ok_or(QueryCreationError::Definition)?;
    Ok(declaration)
}
