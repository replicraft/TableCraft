//! Explicit native fragment adaptation, separate from storage and execution.
mod compile;
#[cfg(feature = "journal")]
mod expression_edit;
#[cfg(feature = "journal")]
pub use expression_edit::{
    SavedQuerySqlEditError, is_saved_query_expression_edit,
    prepare_saved_query_sql_expression_edits,
};
mod context;
mod crosstab;
mod error;
mod external;
mod fragments;
mod identifier;
mod inspection;
pub use inspection::{SavedQueryInspection, reconstruct_saved_query_inspection};
mod delete;
mod ordering;
mod parameters;
mod predicate;
mod read;
mod relations;
mod union;
pub use delete::{SavedDelete, reconstruct_saved_delete};
mod update;
pub use update::{SavedUpdate, reconstruct_saved_update};

pub use compile::reconstruct_saved_select;
pub use error::SavedReadError;
/// Compatibility name for SELECT reconstruction errors.
pub use error::SavedReadError as SavedSelectError;
pub use read::reconstruct_saved_read;
use tablecraft_ace::SavedQueryDefinition;
use tablecraft_sql::query::Query;

/// Reconstructed syntax and its original native fragments. This is not a bound
/// query or permission to execute it; sources, functions and parameters remain
/// unresolved. In particular, owner-access syntax grants no authority.
pub struct SavedRead {
    definition: SavedQueryDefinition,
    query: Query,
}
/// Compatibility name for the SELECT-only reconstruction result.
pub type SavedSelect = SavedRead;
impl SavedRead {
    /// Original scoped identity, origin flags and unmodified stored fragments.
    pub fn definition(&self) -> &SavedQueryDefinition {
        &self.definition
    }
    /// TableCraft-owned parameter declarations and read statement, without
    /// upstream parser types, prompting or value binding.
    pub fn query(&self) -> &Query {
        &self.query
    }
}

#[cfg(feature = "journal")]
mod render;

#[cfg(all(feature = "journal", feature = "ace16-create"))]
mod constant;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
mod creation;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use creation::{
    SavedQueryCreationError, SavedQueryCreationOptions, SavedQueryCreationPlan,
    SavedRelationalSelectQueryCandidateError, SavedSelectQueryCandidateError,
    prepare_saved_query_creation, prepare_saved_relational_select_query_creation_candidate,
    prepare_saved_select_query_creation_candidate,
};

#[cfg(all(feature = "journal", feature = "ace16-create"))]
mod select_replacement;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use select_replacement::{
    SavedSelectQueryReplacementError, inspect_saved_select_query_replacement_source,
    prepare_saved_select_query_replacement,
};

#[cfg(all(feature = "journal", feature = "ace16-create"))]
mod select;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use declaration::{SavedQueryObservationError, saved_query_original_matches};
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use select::SavedSelectQueryDeclarationError;

#[cfg(all(feature = "journal", feature = "ace16-create"))]
mod declaration;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
mod delete_creation;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use delete_creation::{
    SavedDeleteQueryCandidateError, prepare_saved_delete_query_creation_candidate,
};

#[cfg(all(feature = "journal", feature = "ace16-create"))]
mod update_creation;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use update_creation::{
    SavedUpdateQueryCandidateError, prepare_saved_update_query_creation_candidate,
};

#[cfg(all(feature = "journal", feature = "ace16-create"))]
mod definition_replacement;
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use definition_replacement::{
    SavedQueryDefinitionReplacementError, inspect_saved_query_body_replacement_source,
    inspect_saved_query_definition_replacement_source,
    inspect_saved_query_relational_replacement_source, prepare_saved_query_body_replacement,
    prepare_saved_query_body_replacement_candidate, prepare_saved_query_definition_replacement,
    prepare_saved_query_definition_replacement_candidate,
    prepare_saved_query_relational_replacement,
    prepare_saved_query_relational_replacement_candidate,
};
