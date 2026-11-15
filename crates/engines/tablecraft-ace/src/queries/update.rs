//! Inert UPDATE declaration facts; SQL syntax and execution belong to consumers.
pub(crate) mod validation;

use crate::{NativeSelectQueryParameter, QueryAttribute, SelectQueryParameter};
use tablecraft_core::values::LegacyDateTime;

pub(crate) const BASE_UPDATE_FRAGMENT_COUNT: usize = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Table,
    QueryAttribute::End,
]
.len();

/// One ordered native Column role, without source binding or row authority.
#[derive(Clone, Copy)]
pub struct UpdateQueryAssignment<'a> {
    /// Exact SQL-owner-rendered target stored in Column.Name2, not a native field ID.
    pub target: &'a str,
    /// Exact inert right-hand expression stored in Column.Expression.
    pub expression: &'a str,
}

/// Complete first UPDATE body over one declared local source.
/// This retains all assignments, WHERE and declarations in one family; join
/// persistence remains a separate source/role qualification target.
#[derive(Clone, Copy)]
pub struct UpdateQuerySpec<'a> {
    /// Actual named local table; selecting it grants no data mutation rights.
    pub table: &'a str,
    /// Optional source occurrence alias.
    pub source_alias: Option<&'a str>,
    /// Ordered declarations using the existing native parameter owner.
    pub parameters: &'a [SelectQueryParameter<'a>],
    /// All ordered assignments; targets remain inert syntax even when unresolved.
    pub assignments: &'a [UpdateQueryAssignment<'a>],
    /// Optional complete WHERE role expression.
    pub selection: Option<&'a str>,
}

/// One immutable captured assignment, with no syntax or binding authority.
pub struct NativeUpdateQueryAssignment {
    pub(crate) target: String,
    pub(crate) expression: String,
}

impl NativeUpdateQueryAssignment {
    /// Exact stored target role.
    pub fn target(&self) -> &str {
        &self.target
    }
    /// Exact stored right-hand expression role.
    pub fn expression(&self) -> &str {
        &self.expression
    }
}

/// Immutable complete UPDATE role data, never a native save capability.
pub struct NativeUpdateQueryDeclaration {
    pub(crate) name: String,
    pub(crate) table: String,
    pub(crate) source_alias: Option<String>,
    pub(crate) parameters: Vec<NativeSelectQueryParameter>,
    pub(crate) assignments: Vec<NativeUpdateQueryAssignment>,
    pub(crate) selection: Option<String>,
    pub(crate) captured_at: LegacyDateTime,
}

impl NativeUpdateQueryDeclaration {
    pub(crate) fn fragment_count(&self) -> Option<usize> {
        BASE_UPDATE_FRAGMENT_COUNT
            .checked_add(self.parameters.len())
            .and_then(|count| count.checked_add(self.assignments.len()))
            .and_then(|count| count.checked_add(usize::from(self.selection.is_some())))
    }

    /// Exact destination, not an executable statement.
    pub fn name(&self) -> &str {
        &self.name
    }
    /// Declared local source name.
    pub fn table(&self) -> &str {
        &self.table
    }
    /// Declared source alias.
    pub fn source_alias(&self) -> Option<&str> {
        self.source_alias.as_deref()
    }
    /// Ordered native parameter declarations.
    pub fn parameters(&self) -> &[NativeSelectQueryParameter] {
        &self.parameters
    }
    /// Ordered inert assignments.
    pub fn assignments(&self) -> &[NativeUpdateQueryAssignment] {
        &self.assignments
    }
    /// Optional WHERE expression.
    pub fn selection(&self) -> Option<&str> {
        self.selection.as_deref()
    }
    /// Exact caller-captured catalog DATE.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.captured_at
    }
}
