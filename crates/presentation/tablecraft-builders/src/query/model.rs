use tablecraft_schema::ScalarType;
use tablecraft_sql::{query::Parameter, select::SelectPredicate};

/// Actual query operation, with separate assignment and deletion semantics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DesignOperation {
    /// Project rows without changing native records.
    #[default]
    Select,
    /// Apply explicit SET assignments through the reviewed action service.
    Update,
    /// Delete complete matching records through the reviewed action service.
    Delete,
}

/// Native DELETE grid role, independent of SELECT projection and UPDATE assignment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DesignDeleteRole {
    /// A whole-table wildcard that explicitly selects records for deletion.
    From,
    /// An operand used by the criteria rows; never a field deletion target.
    #[default]
    Where,
}

/// Retained DELETE target spelling, distinct from a temporarily empty target list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DesignDeleteTargetMode {
    /// The one-source DELETE FROM form without qualified wildcard targets.
    #[default]
    Global,
    /// Ordered From columns supply explicit table/alias wildcards.
    Explicit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryDesignDraft {
    pub operation: DesignOperation,
    /// DELETE target mode remains dormant while another operation is selected.
    pub delete_target_mode: DesignDeleteTargetMode,
    /// DELETE Unique Records, separate from the dormant SELECT predicate.
    pub delete_distinct_row: bool,
    /// Exact SQL selection facts; custom Return and uniqueness share this owner.
    pub predicate: SelectPredicate,
    pub totals: bool,
    pub parameters: Vec<Parameter>,
    pub sources: Vec<DesignSource>,
    pub joins: Vec<DesignJoin>,
    pub columns: Vec<DesignColumn>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignSource {
    pub id: u64,
    pub table: String,
    pub alias: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignField {
    pub source_id: u64,
    pub column: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DesignExpression {
    Field(DesignField),
    AllFields(Option<u64>),
    Expression(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesignJoinKind {
    Inner,
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignJoin {
    pub left: DesignField,
    pub right: DesignField,
    pub kind: DesignJoinKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesignSort {
    Ascending,
    Descending,
}

/// Explicit query-design Total row choice, not a datasheet footer operation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DesignTotal {
    #[default]
    GroupBy,
    Sum,
    Avg,
    Min,
    Max,
    Count,
    First,
    Last,
    Expression,
    Where,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignColumn {
    /// DELETE From/Where role, retained independently of other operation choices.
    pub delete_role: DesignDeleteRole,
    /// Raw SQL assignment expression. Empty means no SET target, never NULL.
    pub update_to: String,
    pub total: DesignTotal,
    pub expression: DesignExpression,
    pub alias: Option<String>,
    pub show: bool,
    pub sort: Option<DesignSort>,
    /// Same row across columns is AND; distinct nonempty rows are OR.
    pub criteria: Vec<String>,
}

impl DesignColumn {
    pub fn field(source_id: u64, column: String) -> Self {
        Self {
            delete_role: DesignDeleteRole::Where,
            update_to: String::new(),
            total: DesignTotal::GroupBy,
            expression: DesignExpression::Field(DesignField { source_id, column }),
            alias: None,
            show: true,
            sort: None,
            criteria: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignFieldMetadata {
    pub name: String,
    pub scalar_type: Option<ScalarType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesignTableMetadata {
    pub table: String,
    pub fields: Vec<DesignFieldMetadata>,
}

pub struct BuiltQueryDesign {
    pub draft: QueryDesignDraft,
    pub sql: String,
}

impl Default for QueryDesignDraft {
    fn default() -> Self {
        Self {
            operation: DesignOperation::Select,
            delete_target_mode: DesignDeleteTargetMode::Global,
            delete_distinct_row: false,
            predicate: SelectPredicate::All,
            totals: false,
            parameters: Vec::new(),
            sources: Vec::new(),
            joins: Vec::new(),
            columns: Vec::new(),
        }
    }
}
