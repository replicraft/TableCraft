//! Bounded Access SELECT/UPDATE/DELETE design, preserving unsupported SQL by explicit refusal.
mod build;
mod criteria;
mod delete;
mod field_cell;
mod import;
mod model;
mod operation;
mod parameters;
mod predicate;
mod sort;
mod totals;
mod update;

pub use build::{build, build_ast, draft_text_bytes, expression_text, validate_metadata};
pub use delete::{
    delete_baseline_mode, set_delete_role, set_delete_target_mode, validate_delete_operand,
    validate_delete_restore,
};
pub use field_cell::{edit_field_operand, field_cell_complete, field_cell_text, parse_field_cell};
pub use import::{import, import_unbound};
pub use model::{
    BuiltQueryDesign, DesignColumn, DesignDeleteRole, DesignDeleteTargetMode, DesignExpression,
    DesignField, DesignFieldMetadata, DesignJoin, DesignJoinKind, DesignOperation, DesignSort,
    DesignSource, DesignTableMetadata, DesignTotal, QueryDesignDraft,
};
pub use operation::{delete_default_role, set_operation, validate_operation};

pub use parameters::{
    parameter_from_cells, parameter_text_bytes, parse_parameters, render_parameters,
};
pub use predicate::{
    parse_return_values, parse_select_predicate, render_select_predicate, return_values,
    set_unique_records, set_unique_values, unique_records, unique_values, with_return_values,
};
pub use totals::validate_totals_off;

use thiserror::Error;

pub const MAX_DESIGN_SOURCES: usize = 8;
pub const MAX_DESIGN_JOINS: usize = 7;
pub const MAX_DESIGN_COLUMNS: usize = 32;
pub const MAX_DESIGN_CRITERIA_ROWS: usize = 8;
pub const MAX_DESIGN_TEXT_BYTES: usize = 64 * 1024;
pub const MAX_DESIGN_METADATA_FIELDS: usize = 1024;
pub const MAX_DESIGN_METADATA_BYTES: usize = 1024 * 1024;

#[derive(Debug, Error)]
pub enum QueryDesignError {
    #[error("query design exceeds the bounded editor profile")]
    Limit,
    #[error("SQL cannot be represented by this query design without losing clauses")]
    Unsupported,
    #[error("query design contains an invalid or ambiguous source or field")]
    InvalidReference,
    #[error("query design must show at least one output field")]
    NoProjection,
    #[error("query design must supply at least one Update To expression")]
    NoAssignments,
    /// An Explicit DELETE has no retained whole-table wildcard target.
    #[error("query design must supply an explicit whole-table deletion target")]
    NoDeleteTargets,
    #[error("the join graph cannot be represented by the current design profile")]
    InvalidJoins,
    #[error(transparent)]
    Parse(#[from] tablecraft_sql::ParseError),
}

#[cfg(test)]
mod tests;
