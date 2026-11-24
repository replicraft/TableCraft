//! Ordered local source occurrences and their exact native join-forest topology.
mod declaration;
pub(crate) mod source_identity;
pub(crate) mod validation;
pub use declaration::{
    NativeRelationalSelectDeclaration, NativeRelationalSelectNode, NativeRelationalSelectSource,
};
pub use source_identity::{NativeRelationalProjectionBinding, NativeRelationalSourceObservation};

use crate::{
    SelectQueryParameter, SelectQueryPredicate, SelectQueryProjection, SelectQuerySort,
    SelectQuerySource,
    header::check,
    queries::select::validation::{self as select_validation, Error},
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

const INNER_JOIN_FLAG: i16 = 1;
const LEFT_JOIN_FLAG: i16 = 2;
const RIGHT_JOIN_FLAG: i16 = 3;

/// Native join orientation; source occurrences remain distinct in self-joins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationalSelectJoinKind {
    /// Retain rows whose ON expression matches across both source subtrees.
    Inner,
    /// Preserve the declared left source subtree when the right side is absent.
    Left,
    /// Preserve the declared right source subtree when the left side is absent.
    Right,
}

impl RelationalSelectJoinKind {
    pub(crate) const fn from_native_flag(flag: i16) -> Option<Self> {
        match flag {
            INNER_JOIN_FLAG => Some(Self::Inner),
            LEFT_JOIN_FLAG => Some(Self::Left),
            RIGHT_JOIN_FLAG => Some(Self::Right),
            _ => None,
        }
    }

    pub(crate) const fn native_flag(self) -> i16 {
        match self {
            Self::Inner => INNER_JOIN_FLAG,
            Self::Left => LEFT_JOIN_FLAG,
            Self::Right => RIGHT_JOIN_FLAG,
        }
    }
}

/// One postorder relation node, with endpoints referring to source occurrences.
/// The sequence is data; capture validates its complete native representability.
#[derive(Clone, Copy)]
pub enum RelationalSelectQueryNode<'a> {
    /// One exact occurrence in the ordered source list.
    Source {
        /// Source occurrence ordinal, not a physical native ID or TDEF page.
        occurrence: u32,
    },
    /// A grouped join whose children precede this node in the sequence.
    Join {
        /// Node ordinal of the complete left source subtree.
        left_node: u32,
        /// Node ordinal of the complete right source subtree.
        right_node: u32,
        /// Source occurrence within the declared left subtree.
        left_endpoint_occurrence: u32,
        /// Source occurrence within the declared right subtree.
        right_endpoint_occurrence: u32,
        /// Exact native join orientation.
        kind: RelationalSelectJoinKind,
        /// Nonempty inert ON expression, without executing or binding it.
        condition: &'a str,
    },
}

/// Complete borrowed relational SELECT input; no source or save authority.
/// All clause leaves use the existing single-source SELECT data vocabulary.
#[derive(Clone, Copy)]
pub struct RelationalSelectQuerySpec<'a> {
    /// Ordered local occurrences; repeated physical tables retain distinct aliases.
    pub sources: &'a [SelectQuerySource<'a>],
    /// Complete postorder relation forest, retaining grouping and orientation.
    pub nodes: &'a [RelationalSelectQueryNode<'a>],
    /// Ordered root node ordinals, matching actual native forest reconstruction.
    pub roots: &'a [u32],
    /// Existing closed native membership and TOP declaration.
    pub predicate: SelectQueryPredicate,
    /// Ordered logical prompt declarations, retaining their native families.
    pub parameters: &'a [SelectQueryParameter<'a>],
    /// Ordered source fields, unexpanded wildcards and inert expression leaves.
    pub projections: &'a [SelectQueryProjection<'a>],
    /// Optional WHERE expression, separate from every ON expression.
    pub selection: Option<&'a str>,
    /// Ordered grouping expressions, including hidden QBE keys.
    pub group_by: &'a [&'a str],
    /// Optional HAVING expression.
    pub having: Option<&'a str>,
    /// Ordered sort expressions, including hidden QBE keys.
    pub order_by: &'a [SelectQuerySort<'a>],
}

/// Validate only source labels and representable forest topology. Shared SELECT
/// clause validation and actual physical source capture remain separate owners.
#[cfg(feature = "ace16-create")]
pub(crate) fn validate_topology(
    spec: &RelationalSelectQuerySpec<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    validate_parts(spec.sources, spec.nodes, spec.roots, budget, cancelled)
}

pub(crate) fn validate_parts(
    sources: &[SelectQuerySource<'_>],
    nodes: &[RelationalSelectQueryNode<'_>],
    declared_roots: &[u32],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    if sources.is_empty() || nodes.is_empty() || declared_roots.is_empty() {
        return Err(Error::Invalid);
    }
    u32::try_from(sources.len()).map_err(|_| Error::Invalid)?;
    u32::try_from(nodes.len()).map_err(|_| Error::Invalid)?;
    for (index, source) in sources.iter().enumerate() {
        select_validation::name(source.table, budget, cancelled)?;
        if let Some(alias) = source.alias {
            select_validation::name(alias, budget, cancelled)?;
        }
        let label = source.alias.unwrap_or(source.table);
        for earlier in &sources[..index] {
            check(budget, cancelled)?;
            let earlier = earlier.alias.unwrap_or(earlier.table);
            budget.charge(Resource::Steps, label.len().max(earlier.len()) as u64)?;
            if NameComparison::AsciiInsensitive.equals(label, earlier) {
                return Err(Error::Invalid);
            }
        }
    }

    budget.charge_allocation(nodes.len() as u64, size_of::<Option<usize>>() as u64)?;
    let mut parents = Vec::new();
    parents
        .try_reserve_exact(nodes.len())
        .map_err(|_| crate::InspectError::Allocation)?;
    parents.resize(nodes.len(), None);
    budget.charge_allocation(sources.len() as u64, size_of::<Option<usize>>() as u64)?;
    let mut leaves = Vec::new();
    leaves
        .try_reserve_exact(sources.len())
        .map_err(|_| crate::InspectError::Allocation)?;
    leaves.resize(sources.len(), None);
    for (position, node) in nodes.iter().enumerate() {
        check(budget, cancelled)?;
        if let RelationalSelectQueryNode::Source { occurrence } = node {
            let occurrence = ordinal(*occurrence, leaves.len())?;
            if leaves[occurrence].replace(position).is_some() {
                return Err(Error::Invalid);
            }
        }
    }
    if leaves.iter().any(Option::is_none) {
        return Err(Error::Invalid);
    }

    budget.charge_allocation(sources.len() as u64, size_of::<usize>() as u64)?;
    let mut roots = Vec::new();
    roots
        .try_reserve_exact(sources.len())
        .map_err(|_| crate::InspectError::Allocation)?;
    for leaf in &leaves {
        check(budget, cancelled)?;
        roots.push(leaf.ok_or(Error::Invalid)?);
    }
    for (position, node) in nodes.iter().enumerate() {
        check(budget, cancelled)?;
        let RelationalSelectQueryNode::Join {
            left_node,
            right_node,
            left_endpoint_occurrence,
            right_endpoint_occurrence,
            condition,
            ..
        } = node
        else {
            continue;
        };
        select_validation::expression(condition, budget, cancelled)?;
        let left = ordinal(*left_node, position)?;
        let right = ordinal(*right_node, position)?;
        if left == right || parents[left].is_some() || parents[right].is_some() {
            return Err(Error::Invalid);
        }
        if endpoint_root(
            *left_endpoint_occurrence,
            &leaves,
            &parents,
            budget,
            cancelled,
        )? != left
            || endpoint_root(
                *right_endpoint_occurrence,
                &leaves,
                &parents,
                budget,
                cancelled,
            )? != right
        {
            return Err(Error::Invalid);
        }
        let mut left_active = false;
        let mut right_active = false;
        for root in &roots {
            check(budget, cancelled)?;
            left_active |= *root == left;
            right_active |= *root == right;
        }
        if !left_active || !right_active {
            return Err(Error::Invalid);
        }
        parents[left] = Some(position);
        parents[right] = Some(position);
        // Match the actual retained QueryImpl/Access reconstruction owner:
        // remove the merged groups and append their new root at the end.
        budget.charge(Resource::Steps, roots.len() as u64)?;
        roots.retain(|root| *root != left && *root != right);
        roots.push(position);
    }
    if roots.len() != declared_roots.len() {
        return Err(Error::Invalid);
    }
    for (actual, expected) in roots.iter().zip(declared_roots) {
        check(budget, cancelled)?;
        if *actual != ordinal(*expected, nodes.len())? {
            return Err(Error::Invalid);
        }
    }
    Ok(())
}

fn ordinal(value: u32, length: usize) -> Result<usize, Error> {
    let value = usize::try_from(value).map_err(|_| Error::Invalid)?;
    if value >= length {
        return Err(Error::Invalid);
    }
    Ok(value)
}

fn endpoint_root(
    occurrence: u32,
    leaves: &[Option<usize>],
    parents: &[Option<usize>],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<usize, Error> {
    let occurrence = ordinal(occurrence, leaves.len())?;
    let mut node = leaves[occurrence].ok_or(Error::Invalid)?;
    while let Some(parent) = parents[node] {
        check(budget, cancelled)?;
        node = parent;
    }
    Ok(node)
}
