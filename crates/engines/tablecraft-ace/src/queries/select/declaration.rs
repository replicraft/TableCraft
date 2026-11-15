//! Owned SELECT metadata shared by creation and its semantic original.
use super::{
    NativeSelectQueryParameter, NativeSelectQueryProjection, NativeSelectQuerySort,
    SelectQueryPredicate,
};
use tablecraft_core::values::LegacyDateTime;

const BASE_FRAGMENT_COUNT: usize = [
    crate::QueryAttribute::Start,
    crate::QueryAttribute::Type,
    crate::QueryAttribute::Flags,
    crate::QueryAttribute::Table,
    crate::QueryAttribute::End,
]
.len();

/// Inert owned declaration data, without native construction or save authority.
/// Getters borrow the exact captured role payloads; no executable AST is retained.
pub struct NativeSelectQueryDeclaration {
    pub(crate) name: String,
    pub(crate) table: String,
    pub(crate) source_alias: Option<String>,
    pub(crate) predicate: SelectQueryPredicate,
    pub(crate) parameters: Vec<NativeSelectQueryParameter>,
    pub(crate) projections: Vec<NativeSelectQueryProjection>,
    pub(crate) selection: Option<String>,
    pub(crate) group_by: Vec<String>,
    pub(crate) having: Option<String>,
    pub(crate) order_by: Vec<NativeSelectQuerySort>,
    pub(crate) captured_at: LegacyDateTime,
}

impl NativeSelectQueryDeclaration {
    /// Destination query name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Written local table name.
    pub fn table(&self) -> &str {
        &self.table
    }

    /// Optional source alias.
    pub fn source_alias(&self) -> Option<&str> {
        self.source_alias.as_deref()
    }

    /// Closed SELECT modifier declaration.
    pub const fn predicate(&self) -> SelectQueryPredicate {
        self.predicate
    }

    /// Ordered logical prompt declarations.
    pub fn parameters(&self) -> &[NativeSelectQueryParameter] {
        &self.parameters
    }

    /// Ordered projections, with wildcards unexpanded.
    pub fn projections(&self) -> &[NativeSelectQueryProjection] {
        &self.projections
    }

    /// Optional WHERE metadata.
    pub fn selection(&self) -> Option<&str> {
        self.selection.as_deref()
    }

    /// Ordered grouping metadata.
    pub fn group_by(&self) -> &[String] {
        &self.group_by
    }

    /// Optional HAVING metadata.
    pub fn having(&self) -> Option<&str> {
        self.having.as_deref()
    }

    /// Ordered sort metadata.
    pub fn order_by(&self) -> &[NativeSelectQuerySort] {
        &self.order_by
    }

    /// Exact captured creation/update DATE, without a clock dependency.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.captured_at
    }
    pub(crate) fn fragment_count(&self) -> Option<usize> {
        let count = [
            self.parameters.len(),
            self.projections.len(),
            self.group_by.len(),
            self.order_by.len(),
            usize::from(self.selection.is_some()),
            usize::from(self.having.is_some()),
        ]
        .into_iter()
        .try_fold(BASE_FRAGMENT_COUNT, usize::checked_add)?;
        u32::try_from(count).ok()?;
        Some(count)
    }
}
