//! Inert relational declaration data, available without constructive support.
use crate::{
    NativeSelectQueryParameter, NativeSelectQueryProjection, NativeSelectQuerySort,
    RelationalSelectJoinKind, SelectQueryPredicate, queries::select::clauses::Clauses,
};
use tablecraft_core::values::LegacyDateTime;

/// An ordered local occurrence, independent of its later physical observation.
pub struct NativeRelationalSelectSource {
    pub(crate) table: String,
    pub(crate) alias: Option<String>,
}

impl NativeRelationalSelectSource {
    /// Actual requested physical local table name.
    pub fn table(&self) -> &str {
        &self.table
    }

    /// Optional distinct occurrence alias.
    pub fn alias(&self) -> Option<&str> {
        self.alias.as_deref()
    }

    /// Effective endpoint and field qualifier for this occurrence.
    pub fn label(&self) -> &str {
        self.alias().unwrap_or(self.table())
    }
}

/// Owned postorder topology; every join retains its complete child grouping.
pub enum NativeRelationalSelectNode {
    /// A unique occurrence in the ordered source list.
    Source {
        /// Source occurrence ordinal, not a native catalog identity.
        occurrence: u32,
    },
    /// A native-representable oriented merge of two complete subtrees.
    Join {
        /// Earlier left child node ordinal.
        left_node: u32,
        /// Earlier right child node ordinal.
        right_node: u32,
        /// Source occurrence belonging to the left child.
        left_endpoint_occurrence: u32,
        /// Source occurrence belonging to the right child.
        right_endpoint_occurrence: u32,
        /// Native join orientation.
        kind: RelationalSelectJoinKind,
        /// Inert complete ON expression.
        condition: String,
    },
}

/// Immutable relational SELECT data, never a query execution or write authority.
pub struct NativeRelationalSelectDeclaration {
    pub(crate) name: String,
    pub(crate) sources: Vec<NativeRelationalSelectSource>,
    pub(crate) nodes: Vec<NativeRelationalSelectNode>,
    pub(crate) roots: Vec<u32>,
    pub(crate) clauses: Clauses,
    pub(crate) captured_at: LegacyDateTime,
}

impl NativeRelationalSelectDeclaration {
    /// Exact new or retained query name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Ordered source occurrences, including distinct self-join aliases.
    pub fn sources(&self) -> &[NativeRelationalSelectSource] {
        &self.sources
    }

    /// Exact owned postorder relation forest.
    pub fn nodes(&self) -> &[NativeRelationalSelectNode] {
        &self.nodes
    }

    /// Ordered roots matching actual native forest reconstruction.
    pub fn roots(&self) -> &[u32] {
        &self.roots
    }

    /// Existing native membership and TOP metadata.
    pub const fn predicate(&self) -> SelectQueryPredicate {
        self.clauses.predicate
    }

    /// Ordered explicitly declared query parameters.
    pub fn parameters(&self) -> &[NativeSelectQueryParameter] {
        &self.clauses.parameters
    }

    /// Ordered projections, retaining written wildcard scope.
    pub fn projections(&self) -> &[NativeSelectQueryProjection] {
        &self.clauses.projections
    }

    /// Optional inert WHERE expression.
    pub fn selection(&self) -> Option<&str> {
        self.clauses.selection.as_deref()
    }

    /// Ordered grouping expressions.
    pub fn group_by(&self) -> &[String] {
        &self.clauses.group_by
    }

    /// Optional inert HAVING expression.
    pub fn having(&self) -> Option<&str> {
        self.clauses.having.as_deref()
    }

    /// Ordered native sort expressions.
    pub fn order_by(&self) -> &[NativeSelectQuerySort] {
        &self.clauses.order_by
    }

    /// Exact caller-captured catalog DATE.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.captured_at
    }

    #[cfg(feature = "ace16-create")]
    pub(crate) fn fragment_count(&self) -> Option<usize> {
        crate::queries::select::view::SelectView::from(self).fragment_count()
    }
}
