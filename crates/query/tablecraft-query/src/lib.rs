//! Bounded retrieval and snapshot-based UPDATE plans. No native file I/O.
//!
//! ```
//! use tablecraft_core::values::Value;
//! use tablecraft_schema::{Column, ScalarType};
//! use tablecraft_query::{prepare, ExecutionOptions, OutputType, source::{MemorySource, MemoryTable}};
//! use tablecraft_sql::{parse_query, ParseLimits};
//! let source = MemorySource::new(vec![MemoryTable::new(
//!     "Items".into(), vec![Column::new("ID".into(), ScalarType::Int64, false)?],
//!     vec![vec![Value::Int64(2)], vec![Value::Int64(1)]],
//! )?])?;
//! let parsed = parse_query("SELECT ID FROM Items WHERE ID > 1", ParseLimits::default())?;
//! let plan = prepare(parsed.query(), &source)?;
//! assert!(matches!(plan.output_types(), Some([OutputType::Scalar { nullable: false, .. }])));
//! let result = plan.execute(&source, &[], ExecutionOptions::default())?;
//! assert_eq!(result.rows(), &[vec![Value::Int64(2)]]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
#![deny(missing_docs)]
mod binding;
mod collection_results;
pub use collection_results::{CollectionQueryResult, MultivalueValue, QueryValue};
mod discovery;
mod error;
pub use discovery::{execute_collections_with_schema_discovery, execute_with_schema_discovery};
mod execution;
mod external_sources;
mod heading_names;
pub mod keys;
mod named_identity;
mod named_schema;
pub use named_schema::{NamedQuerySchema, StaticQuerySchema, describe_named_query};
mod output_types;
mod plan;
pub use output_types::OutputType;
mod profile;
pub mod source;
pub use binding::{
    BindingDepth, DiscoveredParameter, JoinedUpdateTarget, ParameterDeclarationFamily,
    ParameterDiscoveryMode, ParameterOrigin, ParameterType, PreparationOptions,
    PreparedParameterQuery, PreparedQuery, ResolvedParameterDeclaration, parameter_discovery_mode,
    prepare, prepare_with_options, prepare_with_parameter_discovery, resolve_joined_update_target,
    resolve_parameter_declaration, resolve_parameter_type, validate_joined_delete_read_syntax,
    validate_update_read_syntax,
};
pub use error::QueryError;
pub use error::source::SourceFailure;
pub use execution::{
    DeleteError, DeletePlan, MutationOptions, UpdateError, UpdatePlan, plan_batch_update,
    plan_batch_update_with_budgets, plan_batch_update_with_options, plan_delete,
    plan_delete_with_options, plan_update,
};
pub use execution::{
    ExecutionOptions, ExpressionQueryResult, QueryLimits, QueryResult, StreamError, StreamSummary,
};
pub use execution::{
    InsertError, PreparedInsertSelect, PreparedOmittingInsertSelect, local_insert_table,
    plan_insert, plan_insert_with_omissions, plan_insert_with_omissions_and_options,
    plan_insert_with_options, prepare_insert_select, prepare_insert_select_with_omissions,
};
pub use execution::{
    JoinedMutationOptions, PreparedJoinedUpdate, plan_joined_batch_update_with_options,
    prepare_joined_batch_update_with_options,
};
pub use execution::{MakeTableColumn, MakeTableError, MakeTablePlan, plan_make_table};
pub use execution::{PreparedJoinedDelete, prepare_joined_delete_with_options};
pub use execution::{
    PreparedReadSourceDelete, ReadSourceDeleteOptions, prepare_read_source_delete_with_options,
};
pub use source::{RecordsetOutput, Source};

pub use execution::{
    PreparedReadSourceUpdate, ReadSourceUpdateOptions,
    prepare_read_source_batch_update_with_options,
};
