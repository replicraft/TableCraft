//! Inert DELETE declaration metadata; saving never binds targets or removes rows.
#[cfg(feature = "ace16-create")]
use crate::QueryAttribute;
use crate::{NativeSelectQueryParameter, SelectQueryParameter};
use tablecraft_core::values::LegacyDateTime;

#[cfg(feature = "ace16-create")]
pub(crate) const BASE_DELETE_FRAGMENT_COUNT: usize = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Table,
    QueryAttribute::End,
]
.len();

/// Native target representation, separate from executable deletion admission.
#[derive(Clone, Copy)]
pub enum DeleteQueryTargets<'a> {
    /// Unqualified star, stored in the selection Flags role without Column rows.
    All,
    /// Ordered exact Column.Expression payloads, including qualified wildcards.
    Expressions(&'a [&'a str]),
}

/// Complete inert DELETE body over one actual declared local source.
#[derive(Clone, Copy)]
pub struct DeleteQuerySpec<'a> {
    /// Declared local source name; physical admission is performed by the factory.
    pub table: &'a str,
    /// Optional exact occurrence alias.
    pub source_alias: Option<&'a str>,
    /// Ordered native parameter declarations, not acquired execution values.
    pub parameters: &'a [SelectQueryParameter<'a>],
    /// Exact global-star or ordered native Column expression representation.
    pub targets: DeleteQueryTargets<'a>,
    /// Explicit UniqueRecords / DISTINCTROW declaration.
    pub distinct_row: bool,
    /// Complete inert WHERE expression.
    pub selection: Option<&'a str>,
}

/// Paid immutable native role data, never a row-action or save capability.
pub struct NativeDeleteQueryDeclaration {
    pub(crate) name: String,
    pub(crate) table: String,
    pub(crate) source_alias: Option<String>,
    pub(crate) parameters: Vec<NativeSelectQueryParameter>,
    pub(crate) targets: Option<Vec<String>>,
    pub(crate) distinct_row: bool,
    pub(crate) selection: Option<String>,
    pub(crate) captured_at: LegacyDateTime,
}

impl NativeDeleteQueryDeclaration {
    #[cfg(feature = "ace16-create")]
    pub(crate) fn fragment_count(&self) -> Option<usize> {
        BASE_DELETE_FRAGMENT_COUNT
            .checked_add(self.parameters.len())
            .and_then(|count| count.checked_add(self.targets.as_ref().map_or(0, Vec::len)))
            .and_then(|count| count.checked_add(usize::from(self.selection.is_some())))
    }

    /// Exact captured catalog name, independent of target-expression spelling.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Declared local source name, without resolving inert target expressions.
    pub fn table(&self) -> &str {
        &self.table
    }

    /// Exact optional source occurrence alias.
    pub fn source_alias(&self) -> Option<&str> {
        self.source_alias.as_deref()
    }

    /// Ordered native parameter declarations, without execution values.
    pub fn parameters(&self) -> &[NativeSelectQueryParameter] {
        &self.parameters
    }

    /// None represents unqualified star; Some retains every ordered target payload.
    pub fn targets(&self) -> Option<&[String]> {
        self.targets.as_deref()
    }

    /// Whether the stored selection declares DISTINCTROW.
    pub const fn distinct_row(&self) -> bool {
        self.distinct_row
    }

    /// Complete stored WHERE text, without expression evaluation.
    pub fn selection(&self) -> Option<&str> {
        self.selection.as_deref()
    }

    /// Captured catalog DATE reused by construction and recovery.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.captured_at
    }
}
