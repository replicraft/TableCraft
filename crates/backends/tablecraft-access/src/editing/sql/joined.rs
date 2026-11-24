//! Metadata-resolved target and staged joined UPDATE over an existing native editor.
use super::{NativeMutationOptions, RecoverableError};
use crate::editing::journal::NativeJournalEditor;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_db::EditableTable;
use tablecraft_query::{
    JoinedMutationOptions, MutationOptions, PreparedJoinedUpdate, QueryError, Source,
    prepare_joined_batch_update_with_options, resolve_joined_update_target,
};
use tablecraft_sql::query::Query;

/// Resolve SET fields through complete scalar metadata and verify a native table.
/// The configured reader and its cumulative native pool are reused by staging.
/// No user records are scanned and this result grants no mutation authority.
///
/// # Errors
/// Preserves target ambiguity, missing fields, unsupported relation/source kinds,
/// native metadata failures, cancellation and caller resource exhaustion.
pub fn resolve_native_joined_update_target<'q, R: tablecraft_ace::NativeReadSource>(
    query: &'q Query,
    reads: &crate::NativeSource<'_, R>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<tablecraft_query::JoinedUpdateTarget<'q>, QueryError> {
    let _span = tracing::debug_span!("access.joined_update.target").entered();
    let target = resolve_joined_update_target(query, reads, budget, cancelled)?;
    reads.native_table_schema(target.table)?;
    Ok(target)
}

/// Stage all joined expressions after the caller released the native budget
/// borrow used to capture the editor. Source callbacks retain their existing
/// native and comparison pools; only query staging consumes `query_budget`.
/// Finish the returned owner only after its source callbacks have ended.
///
/// # Errors
/// Refuses unsupported target syntax, mismatched editor identity, query/source
/// errors, cancellation, allocation failure and explicit budget exhaustion.
pub fn prepare_native_joined_update(
    editor: NativeJournalEditor,
    query: &Query,
    reads: &dyn Source,
    query_budget: &mut ResourceBudget,
    options: NativeMutationOptions<'_>,
    cancelled: &dyn Fn() -> bool,
) -> Result<PreparedJoinedUpdate<NativeJournalEditor>, RecoverableError> {
    let _span = tracing::debug_span!("access.joined_update.prepare").entered();
    let target = resolve_joined_update_target(query, reads, query_budget, cancelled)?;
    if !editor.snapshot().name().eq_ignore_ascii_case(target.table) {
        return Err(QueryError::Source.into());
    }
    let target_snapshot = editor.snapshot().id();
    Ok(prepare_joined_batch_update_with_options(
        editor,
        reads,
        query,
        query_budget,
        JoinedMutationOptions {
            target_snapshot,
            target_qualifier: target.qualifier,
            mutation: MutationOptions {
                number_format: options.number_format,
                date_format: options.date_format,
                parameters: Some(options.parameters),
                collation: Some(options.collation),
                collation_resolver: Some(options.resolver),
                like_mode: options.like_mode,
                text_collations: &[],
            },
        },
        cancelled,
    )?)
}

#[cfg(test)]
mod tests;
