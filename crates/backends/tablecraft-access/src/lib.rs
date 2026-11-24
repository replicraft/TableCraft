//! Native scalar-table, bounded edit and inert saved-query syntax adapter. The
//! engine and query library do not depend on this adapter. Hosts provide a
//! stable/offline source and work budget.
#![deny(missing_docs)]
mod collation;
/// Fresh canonical ACE 16 construction with explicit durable publication.
#[cfg(feature = "ace16-create")]
pub mod creation;
pub use collation::{FrenchLegacyCollation, GeneralCollation, NativeCollationResolver};
mod input;
pub use input::{AccessInput, AccessInputError, inspect_input_envelope};
mod browsing;
pub use browsing::{
    BrowsePage, BrowserCursor, NativeBrowser, ObjectEntry, ObjectInventory, TableDescription,
};
mod source;
pub use source::{
    CalculationError, CalculationView, ExternalNativeSource, ExternalSourceError, LinkSourceError,
    LinkedNativeSource, NativeExternalMapping, NativeLinkMapping, NativeSavedReadError,
    NativeSavedSelectError, NativeSource, NativeSourceHandle, NativeTableIdentity,
    PreparedCalculation, RecomputedNativeSource,
};
pub mod editing;
/// Explicit disposable engineering-copy preparation, separate from ordinary native saves.
#[cfg(feature = "ace16-write-preview")]
pub mod engineering;
pub use editing::{NativeEditError, NativeEditor};
mod saved;
pub use saved::{
    SavedDelete, SavedQueryInspection, SavedRead, SavedReadError, SavedSelect, SavedSelectError,
    SavedUpdate, reconstruct_saved_delete, reconstruct_saved_query_inspection,
    reconstruct_saved_read, reconstruct_saved_select, reconstruct_saved_update,
};
#[cfg(feature = "journal")]
pub use saved::{
    SavedQuerySqlEditError, is_saved_query_expression_edit,
    prepare_saved_query_sql_expression_edits,
};

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use saved::{SavedDeleteQueryCandidateError, prepare_saved_delete_query_creation_candidate};
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use saved::{SavedUpdateQueryCandidateError, prepare_saved_update_query_creation_candidate};

mod template;
pub use template::TemplateSource;

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use saved::{
    SavedQueryCreationError, SavedQueryCreationOptions, SavedQueryCreationPlan,
    SavedRelationalSelectQueryCandidateError, SavedSelectQueryCandidateError,
    prepare_saved_query_creation, prepare_saved_relational_select_query_creation_candidate,
    prepare_saved_select_query_creation_candidate,
};

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use saved::{
    SavedQueryObservationError, SavedSelectQueryDeclarationError, SavedSelectQueryReplacementError,
    inspect_saved_select_query_replacement_source, prepare_saved_select_query_replacement,
    saved_query_original_matches,
};

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub use saved::{
    SavedQueryDefinitionReplacementError, inspect_saved_query_body_replacement_source,
    inspect_saved_query_definition_replacement_source,
    inspect_saved_query_relational_replacement_source, prepare_saved_query_body_replacement,
    prepare_saved_query_body_replacement_candidate, prepare_saved_query_definition_replacement,
    prepare_saved_query_definition_replacement_candidate,
    prepare_saved_query_relational_replacement,
    prepare_saved_query_relational_replacement_candidate,
};
