//! Explicit host requests and password ownership.
#[cfg(feature = "ace16-create")]
use crate::CreationReport;
#[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
use crate::{
    AddedColumnReopen, CreatedTableReopen, DatabaseOptionsReopen, FieldDroppedReopen,
    FieldRenamedReopen, IndexCreatedReopen, IndexDroppedReopen, QueryCreatedReopen,
    QueryCreationTarget,
};
use crate::{
    ContentsTarget, DiscoveredQuery, FieldFilterOperator, FieldFilterTarget, FilterComparison,
    FilterDefinition, FilterHandle, FilterSelectionTarget, FindRequest, InspectedQuery,
    ParameterInput, QueryDesignSource, QueryDesignTarget, QueryRunOptions, SavedQueryTarget,
    SortSpec, SortTarget, TotalSpec, TotalsTarget,
};
#[cfg(feature = "offline-edit")]
use crate::{
    DeleteTarget, EditInput, EditTarget, FindPosition, InsertInput, InsertRetryWitness,
    InsertTarget, QueryExpressionReopen, TableDroppedReopen, TableRenameReopen,
};
use std::{path::PathBuf, sync::Arc};
use tablecraft_builders::query::QueryDesignDraft;
#[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
use tablecraft_builders::table::TableDraftSnapshot;
use zeroize::Zeroize;

/// Explicit host requests. Queued and consumed passwords are erased on drop.
pub enum Command {
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewQueryCreation {
        target: QueryCreationTarget,
        sql: Arc<String>,
        destination: String,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewStoredQueryCopy {
        target: SavedQueryTarget,
        destination: String,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    OpenQueryCreated {
        witness: Arc<QueryCreatedReopen>,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    OpenIndexDropped {
        witness: Arc<IndexDroppedReopen>,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    OpenIndexCreated {
        witness: Arc<IndexCreatedReopen>,
    },
    #[cfg(feature = "offline-edit")]
    InspectTableDropSource {
        document_revision: u64,
        table: String,
    },
    #[cfg(feature = "offline-edit")]
    ReviewTableDrop {
        document_revision: u64,
        table: String,
    },
    #[cfg(feature = "offline-edit")]
    OpenTableDropped {
        witness: Arc<TableDroppedReopen>,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    InspectDatabaseOptions {
        document_revision: u64,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewDisableNameAutoCorrect {
        document_revision: u64,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    OpenDatabaseOptionsSaved {
        witness: Arc<DatabaseOptionsReopen>,
    },
    #[cfg(feature = "offline-edit")]
    ReviewTableRename {
        document_revision: u64,
        table: String,
        new_name: String,
    },
    #[cfg(feature = "offline-edit")]
    InspectQuerySqlDraft {
        target: SavedQueryTarget,
    },
    #[cfg(feature = "offline-edit")]
    InspectRestoredQuerySqlDraft {
        target: SavedQueryTarget,
        original_sql: String,
    },
    #[cfg(feature = "offline-edit")]
    ReviewQuerySql {
        target: SavedQueryTarget,
        original_sql: String,
        proposed_sql: String,
    },
    #[cfg(feature = "offline-edit")]
    ReviewQueryLiteralExpression {
        target: SavedQueryTarget,
        expected: String,
        replacement: String,
    },
    #[cfg(feature = "offline-edit")]
    OpenQueryExpressionSaved {
        witness: Arc<QueryExpressionReopen>,
    },
    #[cfg(feature = "offline-edit")]
    OpenTableRenamed {
        witness: Arc<TableRenameReopen>,
    },
    /// Read-only guarded reopening; hosts separately decide whether retry is safe.
    #[cfg(feature = "offline-edit")]
    OpenInsertOriginal {
        witness: Arc<InsertRetryWitness>,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewFieldDrop {
        document_revision: u64,
        table: String,
        column: String,
        native_number: usize,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    OpenFieldDropped {
        witness: Arc<FieldDroppedReopen>,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    InspectFieldDropSource {
        document_revision: u64,
        table: String,
        column: String,
        native_number: usize,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewFieldRename {
        document_revision: u64,
        table: String,
        column: String,
        native_number: usize,
        new_name: String,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    OpenFieldRenamed {
        witness: Arc<FieldRenamedReopen>,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    InspectFieldRenameSource {
        document_revision: u64,
        table: String,
        column: String,
        native_number: usize,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    InspectFieldAdditionAvailability {
        document_revision: u64,
        table: String,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewAddField {
        document_revision: u64,
        table: String,
        column: String,
        declaration: tablecraft_builders::table::FieldAdditionDeclaration,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    InspectNumberColumnAvailability {
        document_revision: u64,
        table: String,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewAddNumberColumn {
        document_revision: u64,
        table: String,
        column: String,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewAddInt32Column {
        document_revision: u64,
        table: String,
        column: String,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    OpenColumnAdded {
        witness: Arc<AddedColumnReopen>,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    ReviewTableCreation {
        document_revision: u64,
        snapshot: TableDraftSnapshot,
    },
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    OpenTableCreated {
        witness: Arc<CreatedTableReopen>,
    },
    /// Reopen only an acknowledged creation whose fresh snapshot still matches
    /// the canonical blank image. This does not attest physical file identity.
    #[cfg(feature = "ace16-create")]
    OpenCreated {
        report: Arc<CreationReport>,
    },
    #[cfg(feature = "offline-edit")]
    ReplaceFindMatch {
        request: FindRequest,
        found: FindPosition,
        replacement: String,
        filter: Option<(FilterHandle, bool)>,
    },
    DescribeQueryDesign {
        target: QueryDesignTarget,
        source: QueryDesignSource,
    },
    BuildQueryDesign {
        target: QueryDesignTarget,
        draft: Arc<QueryDesignDraft>,
    },
    ImportQueryDesign {
        target: QueryDesignTarget,
        sql: String,
    },
    DescribeTotals {
        target: TotalsTarget,
    },
    Totals {
        target: TotalsTarget,
        specs: Vec<TotalSpec>,
        base: Option<FilterHandle>,
    },
    Open {
        path: PathBuf,
        password: String,
    },
    #[cfg(feature = "offline-edit")]
    BeginEdit {
        target: EditTarget,
    },
    #[cfg(feature = "offline-edit")]
    ReviewEdit {
        draft_id: u64,
        input: EditInput,
    },
    #[cfg(feature = "offline-edit")]
    BeginInsert {
        target: InsertTarget,
    },
    #[cfg(feature = "offline-edit")]
    ReviewInsert {
        draft_id: u64,
        inputs: Vec<InsertInput>,
    },
    #[cfg(feature = "offline-edit")]
    ReviewDelete {
        target: DeleteTarget,
    },
    SortView {
        target: SortTarget,
        sort: Option<SortSpec>,
        base: Option<FilterHandle>,
        enabled: bool,
    },
    ClearFilter {
        handle: FilterHandle,
    },
    ReapplyFilter {
        definition: FilterDefinition,
        document_revision: u64,
        enabled: bool,
        offset: u32,
    },
    DescribeFieldFilter {
        target: FieldFilterTarget,
    },
    ApplyFieldFilter {
        target: FieldFilterTarget,
        operator: FieldFilterOperator,
        inputs: Vec<String>,
        base: Option<FilterHandle>,
    },
    FilterSelection {
        target: FilterSelectionTarget,
        comparison: FilterComparison,
        base: Option<FilterHandle>,
    },
    FilterPage {
        handle: FilterHandle,
        offset: u32,
        enabled: bool,
    },
    FindFiltered {
        handle: FilterHandle,
        request: FindRequest,
        enabled: bool,
    },
    FindNext {
        request: FindRequest,
    },
    Page {
        table: String,
        offset: u32,
    },
    Describe {
        table: String,
    },
    /// Read owned metadata from an actually issued immutable query result.
    InspectQueryCollection {
        /// Actual issued immutable owner; an integer or displayed field cannot replace it.
        result: crate::QueryResultHandle,
        /// Checked child slot obtained from this owner's output bindings.
        binding: usize,
    },
    InspectCollection {
        target: ContentsTarget,
    },
    Query {
        options: QueryRunOptions,
        sql: String,
    },
    InspectQuery {
        document_revision: u64,
        sql: String,
    },
    /// Inspect actual saved UPDATE syntax for an explicit reviewed action flow.
    /// This does not execute the query or grant mutation authority.
    #[cfg(all(feature = "offline-edit", feature = "ace16-create"))]
    InspectSavedQuerySqlAction {
        target: SavedQueryTarget,
        draft_revision: u64,
        sql: Arc<String>,
    },
    /// Explicit metadata-only discovery; old InspectQuery stays syntax-only.
    DiscoverQueryParameters {
        options: QueryRunOptions,
        target: Arc<InspectedQuery>,
    },
    /// Execute a runtime-issued prepared/strict route without changing its identity.
    RunDiscoveredQuery {
        options: QueryRunOptions,
        target: Arc<DiscoveredQuery>,
        parameters: Vec<ParameterInput>,
    },
    RunQuery {
        options: QueryRunOptions,
        target: Arc<InspectedQuery>,
        parameters: Vec<ParameterInput>,
    },
    /// Review an issued SQL schema statement through its existing native service.
    /// This does not execute or acknowledge the resulting consuming capability.
    #[cfg(feature = "offline-edit")]
    ReviewSchemaSql {
        target: Arc<InspectedQuery>,
    },
    /// Review declared-parameter SELECT INTO from the exact issued inspection.
    /// Inputs are literal typed carriers; this grants no direct save authority.
    #[cfg(feature = "offline-edit")]
    ReviewParameterizedSchemaSql {
        target: Arc<InspectedQuery>,
        parameters: Vec<ParameterInput>,
    },
    #[cfg(feature = "offline-edit")]
    ReviewQueryInsert {
        target: Arc<InspectedQuery>,
        parameters: Vec<ParameterInput>,
    },
    #[cfg(feature = "offline-edit")]
    ReviewQueryDelete {
        target: Arc<InspectedQuery>,
        parameters: Vec<ParameterInput>,
    },
    #[cfg(feature = "offline-edit")]
    ReviewQueryUpdate {
        target: Arc<InspectedQuery>,
        parameters: Vec<ParameterInput>,
    },
    InspectSavedQuery {
        target: SavedQueryTarget,
    },
    RunSavedQuery {
        options: QueryRunOptions,
        target: SavedQueryTarget,
        parameters: Vec<ParameterInput>,
    },
}

impl Drop for Command {
    fn drop(&mut self) {
        if let Self::Open { password, .. } = self {
            password.zeroize();
        }
    }
}
