//! Deterministic synthetic responses for reviewing the existing workspace UI.
//!
//! No file, database, query evaluator or task service is available to this host.
mod actions;
mod collections;
mod deletion;
mod editing;
mod errors;
mod field_filter;
mod filtering;
mod find;
mod fixtures;
mod insertion;
mod object_status;
mod queries;
mod query_actions;
mod query_collections;
mod query_design;
mod restart;
mod saved_sql;
mod schema;
mod totals;

mod zoom;

use super::objects::{ObjectKind, ObjectTarget};
use super::{State, Table, ribbon::Tab};
use crate::{CollectionKind, ContentsTarget, EditInput, EditSaveOutcome, EditTarget};
use std::str::FromStr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scene {
    #[default]
    Datasheet,
    RibbonCollapsed,
    RibbonTemporary,
    RibbonCreate,
    RibbonExternalData,
    RibbonDatabaseTools,
    RibbonHelp,
    RibbonTableFields,
    RibbonTable,
    Objects,
    ObjectLoading,
    ObjectError,
    FieldFilter,
    FieldFilterError,
    Totals,
    TotalsError,
    QueryDesign,
    QueryDesignTotals,
    QueryDesignUpdate,
    QueryDesignLocalFields,
    QueryDesignLocalWildcard,
    QueryDesignLocalFieldsName,
    QueryDesignLocalWildcardName,
    QuerySaveName,
    QueryDesignClose,
    SavedQueryDesign,
    QueryDesignTables,
    QueryDesignError,
    QueryDesignWide,
    QueryDesignEmpty,
    LongNames,
    LongReadError,
    LongOpenError,
    LongQueryError,
    LongSavedError,
    Empty,
    Loading,
    Error,
    Design,
    DesignLong,
    DesignUninspected,
    Query,
    SavedQuery,
    Attachments,
    Multivalue,
    History,
    Edit,
    NewRecord,
    GeneratedNewRecord,
    InsertReview,
    RetainedInsertInput,
    RetainedInsertRetry,
    DeleteChecking,
    DeleteReview,
    Find,
    FindSearching,
    FindOccurrence,
    FindLongOccurrence,
    Replace,
    ReplaceError,
    Filtered,
    FilterEmpty,
    FilterDisabled,
    FilterError,
    Sorted,
    Zoom,
    Review,
    Recovery,
    Startup,
    StartupOpen,
    Templates,
    DatabaseCreation,
    InitialTableDraft,
    InitialTableSaveName,
    FirstTableReady,
    AdditionalTableReady,
    Backstage,
    Options,
    About,
    QueryRunning,
    QueryError,
    ScratchInspecting,
    ScratchParameters,
    QueryUpdateReview,
    QueryUpdateSaving,
    QueryUpdateResult,
    QueryDeleteReview,
    QueryDeleteSaving,
    QueryDeleteResult,
    QueryInsertReview,
    QueryInsertSaving,
    QueryInsertResult,
    QuerySchemaCreateReview,
    QueryMakeTableReview,
    QuerySchemaIndexReview,
    QuerySchemaUniqueIndexReview,
    QuerySchemaIndexDropReview,
    QuerySchemaAddColumnReview,
    QuerySchemaAddTextReview,
    QuerySchemaAddDecimalReview,
    QuerySchemaDropTableReview,
    QuerySchemaDropColumnReview,
    QuerySchemaReopenFailed,
    SavedInspecting,
    SavedRunning,
    SavedError,
    SavedParameters,
    CollectionLoading,
    CollectionError,
    CollectionUnassigned,
    CollectionEmpty,
    CollectionNull,
    AttachmentNull,
    HistoryNull,
    EditChecking,
    EditValidating,
    EditRejected,
    SaveApplying,
    SaveCancelling,
    SaveResolving,
    SaveSaved,
    SaveSavedRetainedJournal,
    SaveCancelled,
    SaveFailed,
    RecoveryDiagnosis,
    RestartPrompt,
    RestartResult,
}

impl Scene {
    pub const ALL: [Self; 127] = [
        Self::Datasheet,
        Self::RibbonCollapsed,
        Self::RibbonTemporary,
        Self::RibbonCreate,
        Self::RibbonExternalData,
        Self::RibbonDatabaseTools,
        Self::RibbonHelp,
        Self::RibbonTableFields,
        Self::RibbonTable,
        Self::Objects,
        Self::ObjectLoading,
        Self::ObjectError,
        Self::FieldFilter,
        Self::FieldFilterError,
        Self::Totals,
        Self::TotalsError,
        Self::QueryDesign,
        Self::QueryDesignTotals,
        Self::QueryDesignUpdate,
        Self::QueryDesignLocalFields,
        Self::QueryDesignLocalWildcard,
        Self::QueryDesignLocalFieldsName,
        Self::QueryDesignLocalWildcardName,
        Self::QuerySaveName,
        Self::QueryDesignClose,
        Self::SavedQueryDesign,
        Self::QueryDesignTables,
        Self::QueryDesignError,
        Self::QueryDesignWide,
        Self::QueryDesignEmpty,
        Self::LongNames,
        Self::LongReadError,
        Self::LongOpenError,
        Self::LongQueryError,
        Self::LongSavedError,
        Self::Empty,
        Self::Loading,
        Self::Error,
        Self::Design,
        Self::DesignLong,
        Self::DesignUninspected,
        Self::Query,
        Self::SavedQuery,
        Self::Attachments,
        Self::Multivalue,
        Self::History,
        Self::Edit,
        Self::NewRecord,
        Self::GeneratedNewRecord,
        Self::InsertReview,
        Self::RetainedInsertInput,
        Self::RetainedInsertRetry,
        Self::DeleteChecking,
        Self::DeleteReview,
        Self::Find,
        Self::FindSearching,
        Self::FindOccurrence,
        Self::FindLongOccurrence,
        Self::Replace,
        Self::ReplaceError,
        Self::Filtered,
        Self::FilterEmpty,
        Self::FilterDisabled,
        Self::FilterError,
        Self::Sorted,
        Self::Zoom,
        Self::Review,
        Self::Recovery,
        Self::Startup,
        Self::StartupOpen,
        Self::Templates,
        Self::DatabaseCreation,
        Self::InitialTableDraft,
        Self::InitialTableSaveName,
        Self::FirstTableReady,
        Self::AdditionalTableReady,
        Self::Backstage,
        Self::Options,
        Self::About,
        Self::QueryRunning,
        Self::QueryError,
        Self::ScratchInspecting,
        Self::ScratchParameters,
        Self::QueryUpdateReview,
        Self::QueryUpdateSaving,
        Self::QueryUpdateResult,
        Self::QueryDeleteReview,
        Self::QueryDeleteSaving,
        Self::QueryDeleteResult,
        Self::QueryInsertReview,
        Self::QueryInsertSaving,
        Self::QueryInsertResult,
        Self::QuerySchemaCreateReview,
        Self::QueryMakeTableReview,
        Self::QuerySchemaIndexReview,
        Self::QuerySchemaUniqueIndexReview,
        Self::QuerySchemaIndexDropReview,
        Self::QuerySchemaAddColumnReview,
        Self::QuerySchemaAddTextReview,
        Self::QuerySchemaAddDecimalReview,
        Self::QuerySchemaDropTableReview,
        Self::QuerySchemaDropColumnReview,
        Self::QuerySchemaReopenFailed,
        Self::SavedInspecting,
        Self::SavedRunning,
        Self::SavedError,
        Self::SavedParameters,
        Self::CollectionLoading,
        Self::CollectionError,
        Self::CollectionUnassigned,
        Self::CollectionEmpty,
        Self::CollectionNull,
        Self::AttachmentNull,
        Self::HistoryNull,
        Self::EditChecking,
        Self::EditValidating,
        Self::EditRejected,
        Self::SaveApplying,
        Self::SaveCancelling,
        Self::SaveResolving,
        Self::SaveSaved,
        Self::SaveSavedRetainedJournal,
        Self::SaveCancelled,
        Self::SaveFailed,
        Self::RecoveryDiagnosis,
        Self::RestartPrompt,
        Self::RestartResult,
    ];

    /// Pending spinners and focused input carets advance through bounded frames.
    pub const fn is_animated(self) -> bool {
        matches!(
            self,
            Self::Loading
                | Self::ObjectLoading
                | Self::QueryRunning
                | Self::ScratchInspecting
                | Self::QueryUpdateSaving
                | Self::QueryDeleteSaving
                | Self::QueryInsertSaving
                | Self::SavedInspecting
                | Self::SavedRunning
                | Self::CollectionLoading
                | Self::Find
                | Self::FindSearching
                | Self::FindOccurrence
                | Self::FindLongOccurrence
                | Self::Replace
                | Self::ReplaceError
                | Self::DeleteChecking
                | Self::EditChecking
                | Self::EditValidating
                | Self::SaveApplying
                | Self::SaveCancelling
                | Self::SaveResolving
        )
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Datasheet => "datasheet",
            Self::RibbonCollapsed => "ribbon-collapsed",
            Self::RibbonTemporary => "ribbon-temporary",
            Self::RibbonCreate => "ribbon-create",
            Self::RibbonExternalData => "ribbon-external-data",
            Self::RibbonDatabaseTools => "ribbon-database-tools",
            Self::RibbonHelp => "ribbon-help",
            Self::RibbonTableFields => "ribbon-table-fields",
            Self::RibbonTable => "ribbon-table",
            Self::Objects => "objects",
            Self::ObjectLoading => "object-loading",
            Self::ObjectError => "object-error",
            Self::FieldFilter => "field-filter",
            Self::FieldFilterError => "field-filter-error",
            Self::Totals => "totals",
            Self::TotalsError => "totals-error",
            Self::QueryDesign => "query-design",
            Self::QueryDesignTotals => "query-design-totals",
            Self::QueryDesignUpdate => "query-design-update",
            Self::QueryDesignLocalFields => "query-design-local-fields",
            Self::QueryDesignLocalWildcard => "query-design-local-wildcard",
            Self::QueryDesignLocalFieldsName => "query-design-local-fields-name",
            Self::QueryDesignLocalWildcardName => "query-design-local-wildcard-name",
            Self::QuerySaveName => "query-save-name",
            Self::QueryDesignClose => "query-design-close",
            Self::SavedQueryDesign => "saved-query-design",
            Self::QueryDesignTables => "query-design-tables",
            Self::QueryDesignError => "query-design-error",
            Self::QueryDesignWide => "query-design-wide",
            Self::QueryDesignEmpty => "query-design-empty",
            Self::LongNames => "long-names",
            Self::LongReadError => "long-read-error",
            Self::LongOpenError => "long-open-error",
            Self::LongQueryError => "long-query-error",
            Self::LongSavedError => "long-saved-error",
            Self::Empty => "empty",
            Self::Loading => "loading",
            Self::Error => "error",
            Self::Design => "design",
            Self::DesignLong => "design-long",
            Self::DesignUninspected => "design-uninspected",
            Self::Query => "query",
            Self::SavedQuery => "saved-query",
            Self::Attachments => "attachments",
            Self::Multivalue => "multivalue",
            Self::History => "history",
            Self::Edit => "edit",
            Self::NewRecord => "new-record",
            Self::GeneratedNewRecord => "new-record-generated",
            Self::InsertReview => "insert-review",
            Self::RetainedInsertInput => "retained-insert-input",
            Self::RetainedInsertRetry => "retained-insert-retry",
            Self::DeleteChecking => "delete-checking",
            Self::DeleteReview => "delete-review",
            Self::Find => "find",
            Self::FindSearching => "find-searching",
            Self::FindOccurrence => "find-occurrence",
            Self::FindLongOccurrence => "find-long-occurrence",
            Self::Replace => "replace",
            Self::ReplaceError => "replace-error",
            Self::Filtered => "filtered",
            Self::FilterEmpty => "filter-empty",
            Self::FilterDisabled => "filter-disabled",
            Self::FilterError => "filter-error",
            Self::Sorted => "sorted",
            Self::Zoom => "zoom",
            Self::Review => "review",
            Self::Recovery => "recovery",
            Self::Startup => "startup",
            Self::StartupOpen => "startup-open",
            Self::Templates => "templates",
            Self::DatabaseCreation => "database-creation",
            Self::InitialTableDraft => "initial-table-draft",
            Self::InitialTableSaveName => "initial-table-save-name",
            Self::FirstTableReady => "first-table-ready",
            Self::AdditionalTableReady => "additional-table-ready",
            Self::Backstage => "backstage",
            Self::Options => "options",
            Self::About => "about",
            Self::QueryRunning => "query-running",
            Self::QueryError => "query-error",
            Self::ScratchInspecting => "scratch-inspecting",
            Self::ScratchParameters => "scratch-parameters",
            Self::QueryUpdateReview => "query-update-review",
            Self::QueryUpdateSaving => "query-update-saving",
            Self::QueryUpdateResult => "query-update-result",
            Self::QueryDeleteReview => "query-delete-review",
            Self::QueryDeleteSaving => "query-delete-saving",
            Self::QueryDeleteResult => "query-delete-result",
            Self::QueryInsertReview => "query-insert-review",
            Self::QueryInsertSaving => "query-insert-saving",
            Self::QueryInsertResult => "query-insert-result",
            Self::QuerySchemaCreateReview => "query-schema-create-review",
            Self::QueryMakeTableReview => "query-make-table-review",
            Self::QuerySchemaIndexReview => "query-schema-index-review",
            Self::QuerySchemaUniqueIndexReview => "query-schema-unique-index-review",
            Self::QuerySchemaIndexDropReview => "query-schema-index-drop-review",
            Self::QuerySchemaAddColumnReview => "query-schema-add-column-review",
            Self::QuerySchemaAddTextReview => "query-schema-add-text-review",
            Self::QuerySchemaAddDecimalReview => "query-schema-add-decimal-review",
            Self::QuerySchemaDropTableReview => "query-schema-drop-table-review",
            Self::QuerySchemaDropColumnReview => "query-schema-drop-column-review",
            Self::QuerySchemaReopenFailed => "query-schema-reopen-failed",
            Self::SavedInspecting => "saved-inspecting",
            Self::SavedRunning => "saved-running",
            Self::SavedError => "saved-error",
            Self::SavedParameters => "saved-parameters",
            Self::CollectionLoading => "collection-loading",
            Self::CollectionError => "collection-error",
            Self::CollectionUnassigned => "collection-unassigned",
            Self::CollectionEmpty => "collection-empty",
            Self::CollectionNull => "collection-null",
            Self::AttachmentNull => "attachment-null",
            Self::HistoryNull => "history-null",
            Self::EditChecking => "edit-checking",
            Self::EditValidating => "edit-validating",
            Self::EditRejected => "edit-rejected",
            Self::SaveApplying => "save-applying",
            Self::SaveCancelling => "save-cancelling",
            Self::SaveResolving => "save-resolving",
            Self::SaveSaved => "save-saved",
            Self::SaveSavedRetainedJournal => "edit-saved-retained-journal",
            Self::SaveCancelled => "save-cancelled",
            Self::SaveFailed => "save-failed",
            Self::RecoveryDiagnosis => "recovery-diagnosis",
            Self::RestartPrompt => "restart-prompt",
            Self::RestartResult => "restart-result",
        }
    }
}

#[derive(Clone, Copy, Debug, thiserror::Error)]
#[error("unknown mock view; use {}", Scene::ALL.map(Scene::as_str).join(", "))]
pub struct UnknownScene;

impl FromStr for Scene {
    type Err = UnknownScene;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|scene| scene.as_str() == value)
            .ok_or(UnknownScene)
    }
}

/// Reuses the production presentation while replacing every host action locally.
pub struct Preview {
    state: State,
    next_request: u64,
    scene: Scene,
}

impl Preview {
    pub fn new(scene: Scene) -> Self {
        let mut preview = Self {
            state: if matches!(scene, Scene::RestartPrompt | Scene::RestartResult) {
                State::default()
            } else {
                fixtures::workspace()
            },
            next_request: 1,
            scene: Scene::Datasheet,
        };
        preview.set_scene(scene);
        preview
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut State {
        &mut self.state
    }

    pub const fn scene(&self) -> Scene {
        self.scene
    }

    fn prepare_objects_scene(&mut self) {
        self.mock_open_object(ObjectTarget {
            document_revision: fixtures::REVISION,
            kind: ObjectKind::Table {
                name: "Orders".into(),
            },
        });
        self.mock_open_object(ObjectTarget {
            document_revision: fixtures::REVISION,
            kind: ObjectKind::SavedQuery {
                object_id: 42,
                name: "Customers by city".into(),
            },
        });
        self.mock_open_object(ObjectTarget {
            document_revision: fixtures::REVISION,
            kind: ObjectKind::Sql,
        });
        self.mock_open_object(ObjectTarget {
            document_revision: fixtures::REVISION,
            kind: ObjectKind::Table {
                name: "Customers".into(),
            },
        });
    }

    pub fn set_scene(&mut self, scene: Scene) {
        let mut state = if matches!(scene, Scene::RestartPrompt | Scene::RestartResult) {
            State {
                mock_preview: true,
                ..State::default()
            }
        } else {
            fixtures::workspace()
        };
        std::mem::swap(&mut state.localizer, &mut self.state.localizer);
        std::mem::swap(&mut state.theme, &mut self.state.theme);
        std::mem::swap(&mut state.formatting, &mut self.state.formatting);
        std::mem::swap(&mut state.font_families, &mut self.state.font_families);
        self.state = state;
        self.next_request = 1;
        self.scene = scene;

        match scene {
            Scene::Datasheet => {}
            Scene::RestartPrompt | Scene::RestartResult => {
                self.prepare_restart_scene(scene == Scene::RestartResult)
            }
            Scene::Objects => self.prepare_objects_scene(),
            Scene::ObjectLoading => self.prepare_unloaded_object(true),
            Scene::ObjectError => self.prepare_unloaded_object(false),
            Scene::FieldFilter => self.prepare_field_filter_scene(false),
            Scene::FieldFilterError => self.prepare_field_filter_scene(true),
            Scene::Totals => self.prepare_totals_scene(false),
            Scene::TotalsError => self.prepare_totals_scene(true),
            Scene::QueryDesign => self.prepare_query_design(false, false),
            Scene::QueryDesignTotals => self.prepare_query_design_totals(),
            Scene::QueryDesignUpdate => self.prepare_query_design_update(),
            Scene::QueryDesignLocalFields => self.prepare_local_select_design(false, false),
            Scene::QueryDesignLocalWildcard => self.prepare_local_select_design(true, false),
            Scene::QueryDesignLocalFieldsName => self.prepare_local_select_design(false, true),
            Scene::QueryDesignLocalWildcardName => self.prepare_local_select_design(true, true),
            Scene::QuerySaveName => self.prepare_query_save_name(),
            Scene::QueryDesignClose => self.prepare_query_design_close(),
            Scene::SavedQueryDesign => self.prepare_saved_query_design(),
            Scene::QueryDesignTables => self.prepare_query_design(true, false),
            Scene::QueryDesignError => self.prepare_query_design(false, true),
            Scene::QueryDesignWide => self.prepare_wide_query_design(),
            Scene::QueryDesignEmpty => self.prepare_empty_query_design(),
            Scene::LongNames => fixtures::long_names(&mut self.state),
            Scene::LongReadError
            | Scene::LongOpenError
            | Scene::LongQueryError
            | Scene::LongSavedError => self.prepare_long_error(scene),
            Scene::Empty => {
                let mut data = fixtures::page("Customers", 0);
                data.rows.clear();
                data.has_more = false;
                self.state.set_table_data(data);
            }
            Scene::Loading => self.state.busy = true,
            Scene::Error => {
                self.state.error = Some(self.state.localizer.text("settings-mock-read-error"));
            }
            Scene::DesignLong => self.prepare_long_design(),
            Scene::DesignUninspected => self.prepare_uninspected_design(),
            Scene::Design => {
                self.state.prepare_schema_view();
                self.state.set_schema(fixtures::schema("Customers"));
            }
            Scene::Query => {
                self.mock_open_object(ObjectTarget {
                    document_revision: fixtures::REVISION,
                    kind: ObjectKind::Sql,
                });
                self.state
                    .set_query_data(Some(fixtures::SQL.into()), fixtures::query());
            }
            Scene::SavedQuery => {
                let target = fixtures::saved_target();
                self.inspect_saved(target);
            }
            Scene::Attachments => self.open_collection("Documents", CollectionKind::Attachments),
            Scene::Multivalue => self.open_collection("Categories", CollectionKind::Multivalue),
            Scene::History => self.open_collection("Notes", CollectionKind::VersionHistory),
            Scene::Edit => self.open_edit(),
            Scene::NewRecord | Scene::GeneratedNewRecord => self.prepare_insert_scene(false),
            Scene::InsertReview => self.prepare_insert_scene(true),
            Scene::RetainedInsertInput | Scene::RetainedInsertRetry => {
                self.prepare_retained_insert_scene(scene)
            }
            Scene::DeleteChecking => self.prepare_delete_scene(false),
            Scene::DeleteReview => self.prepare_delete_scene(true),
            Scene::Find => self.prepare_find_scene(false),
            Scene::FindSearching => self.prepare_find_scene(true),
            Scene::FindOccurrence => self.prepare_find_occurrence(false),
            Scene::FindLongOccurrence => self.prepare_find_occurrence(true),
            Scene::RibbonCollapsed => self.state.set_ribbon_collapsed(true),
            Scene::RibbonTemporary => {
                self.state.set_ribbon_collapsed(true);
                self.state.show_ribbon_temporarily();
            }
            Scene::RibbonCreate => self.state.ribbon_tab = Tab::Create,
            Scene::RibbonExternalData => self.state.ribbon_tab = Tab::ExternalData,
            Scene::RibbonDatabaseTools => self.state.ribbon_tab = Tab::DatabaseTools,
            Scene::RibbonHelp => self.state.ribbon_tab = Tab::Help,
            Scene::RibbonTableFields => self.state.ribbon_tab = Tab::TableFields,
            Scene::RibbonTable => self.state.ribbon_tab = Tab::Table,
            Scene::Replace => self.state.prepare_mock_replace(false),
            Scene::ReplaceError => self.state.prepare_mock_replace(true),
            Scene::Filtered => self.prepare_filter_scene(filtering::FilterScene::Applied),
            Scene::FilterEmpty => self.prepare_filter_scene(filtering::FilterScene::Empty),
            Scene::FilterDisabled => self.prepare_filter_scene(filtering::FilterScene::Disabled),
            Scene::FilterError => self.prepare_filter_scene(filtering::FilterScene::Error),
            Scene::Sorted => self.prepare_sorted_scene(),
            Scene::Zoom => self.prepare_zoom_scene(),
            Scene::Review | Scene::Recovery => {
                self.open_edit();
                let input = EditInput {
                    text: "1495.50".into(),
                    is_null: false,
                };
                let review = self.preview_review(input);
                if scene == Scene::Recovery
                    && let Some(review) = review
                {
                    let save = self.request();
                    self.state.begin_edit_save(review, save);
                    self.state.set_edit_save_outcome(
                        save,
                        EditSaveOutcome::Retained {
                            message: self.state.localizer.text("settings-mock-retained"),
                            can_recover: true,
                            can_release: true,
                        },
                    );
                }
            }
            Scene::QueryRunning => self.prepare_query_running(),
            Scene::QueryError => self.prepare_query_error(),
            Scene::ScratchInspecting => self.prepare_scratch_parameters(true),
            Scene::ScratchParameters => self.prepare_scratch_parameters(false),
            Scene::QueryUpdateReview
            | Scene::QueryUpdateSaving
            | Scene::QueryUpdateResult
            | Scene::QueryDeleteReview
            | Scene::QueryDeleteSaving
            | Scene::QueryDeleteResult
            | Scene::QueryInsertReview
            | Scene::QueryInsertSaving
            | Scene::QueryInsertResult
            | Scene::QuerySchemaIndexReview
            | Scene::QuerySchemaUniqueIndexReview
            | Scene::QuerySchemaIndexDropReview
            | Scene::QuerySchemaAddColumnReview
            | Scene::QuerySchemaAddTextReview
            | Scene::QuerySchemaAddDecimalReview
            | Scene::QueryMakeTableReview
            | Scene::QuerySchemaCreateReview
            | Scene::QuerySchemaDropTableReview
            | Scene::QuerySchemaDropColumnReview
            | Scene::QuerySchemaReopenFailed => {
                self.prepare_query_action_scene(scene);
            }
            Scene::SavedInspecting => self.prepare_saved_inspecting(),
            Scene::SavedRunning => self.prepare_saved_running(),
            Scene::SavedError => self.prepare_saved_error(),
            Scene::SavedParameters => self.prepare_saved_parameters(),
            Scene::CollectionLoading => {
                self.prepare_collection_scene(collections::CollectionScene::Loading)
            }
            Scene::CollectionError => {
                self.prepare_collection_scene(collections::CollectionScene::Error)
            }
            Scene::CollectionUnassigned => {
                self.prepare_collection_scene(collections::CollectionScene::Unassigned)
            }
            Scene::CollectionEmpty => {
                self.prepare_collection_scene(collections::CollectionScene::Empty)
            }
            Scene::CollectionNull => {
                self.prepare_collection_scene(collections::CollectionScene::Null)
            }
            Scene::AttachmentNull => {
                self.prepare_collection_scene(collections::CollectionScene::AttachmentNull)
            }
            Scene::HistoryNull => {
                self.prepare_collection_scene(collections::CollectionScene::HistoryNull)
            }
            Scene::EditChecking => self.show_editing_scene(scene),
            Scene::EditValidating => self.show_editing_scene(scene),
            Scene::EditRejected => self.show_editing_scene(scene),
            Scene::SaveApplying => self.show_editing_scene(scene),
            Scene::SaveCancelling => self.show_editing_scene(scene),
            Scene::SaveResolving => self.show_editing_scene(scene),
            Scene::SaveSaved | Scene::SaveSavedRetainedJournal => self.show_editing_scene(scene),
            Scene::SaveCancelled => self.show_editing_scene(scene),
            Scene::SaveFailed => self.show_editing_scene(scene),
            Scene::RecoveryDiagnosis => self.show_editing_scene(scene),
            Scene::Startup | Scene::StartupOpen => {
                let mut startup = State {
                    mock_preview: true,
                    file_picker_available: true,
                    ..State::default()
                };
                std::mem::swap(&mut startup.localizer, &mut self.state.localizer);
                std::mem::swap(&mut startup.theme, &mut self.state.theme);
                std::mem::swap(&mut startup.formatting, &mut self.state.formatting);
                std::mem::swap(&mut startup.font_families, &mut self.state.font_families);
                self.state = startup;
                if scene == Scene::StartupOpen {
                    self.state.show_open();
                }
            }
            Scene::Templates => self.state.backstage = super::backstage::Backstage::New,
            Scene::InitialTableDraft
            | Scene::InitialTableSaveName
            | Scene::FirstTableReady
            | Scene::AdditionalTableReady => {
                for tab in self.state.object_tabs() {
                    self.state.close_object(&tab);
                }
                if let Some(database) = &mut self.state.database {
                    database.tables.clear();
                    database.queries.clear();
                    database.title = "Database1 : Database | Database1.accdb (Access 2016)".into();
                    database.title_path = Some("Synthetic workspace/Database1.accdb".into());
                    if scene == Scene::AdditionalTableReady {
                        database.tables.push(Table {
                            name: "Table1".into(),
                            local: true,
                            system: false,
                            storage: "Local".into(),
                        });
                    }
                }
                self.state.dismiss_backstage();
                if matches!(scene, Scene::FirstTableReady | Scene::AdditionalTableReady) {
                    // Synthetic availability illustrates the actual command. It
                    // is not runtime qualification or native write permission.
                    let revision = self.state.database.as_ref().unwrap().document_revision;
                    self.state.table_save_available = true;
                    self.state.set_table_creation_available(revision, true);
                    self.state.set_table_design_available(revision, true);
                    self.state.ribbon_tab = Tab::Create;
                } else {
                    assert!(
                        self.state.open_initial_table_draft(),
                        "synthetic initial draft opens"
                    );
                }
                self.state.path = "Database1.accdb".into();
                if scene == Scene::InitialTableSaveName {
                    self.state.table_save_available = true;
                    assert!(
                        self.state.request_table_draft_save(),
                        "synthetic save name opens"
                    );
                }
            }
            Scene::DatabaseCreation => {
                self.state.creation_available = true;
                self.state.open_creation();
                self.state
                    .set_creation_destination("/preview/Database1.accdb".into());
            }
            Scene::Backstage => self.state.show_open(),
            Scene::Options => self.state.show_options_dialog(),
            Scene::About => self.state.backstage = super::backstage::Backstage::About,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        for action in self.state.show(ui) {
            self.dispatch(action);
        }
    }

    fn request(&mut self) -> u64 {
        let request = self.next_request;
        self.next_request += 1;
        request
    }

    fn open_collection(&mut self, column: &str, kind: CollectionKind) {
        let target = ContentsTarget {
            document_revision: fixtures::REVISION,
            table: "Customers".into(),
            column: column.into(),
            parent_ordinal: 0,
        };
        self.collection(target, kind);
    }

    fn open_edit(&mut self) {
        self.edit(EditTarget {
            document_revision: fixtures::REVISION,
            table: "Customers".into(),
            column: "Balance".into(),
            parent_ordinal: 0,
        });
    }
}

#[cfg(test)]
mod tests;
