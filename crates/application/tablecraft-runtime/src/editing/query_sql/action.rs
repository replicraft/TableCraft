//! Native saved action identity precedes the existing explicit action inspection.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
use super::{QuerySqlEditError, SavedQueryInspection};
use crate::{
    Error, Response, SavedQueryTarget, controls::check, document::Document, editing::EditError,
};
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
use crate::{
    display::Presentation,
    editing::query_syntax::{parsed, syntax_budget},
    query::inspection::InspectionOrigin,
};
use std::sync::Arc;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
use tablecraft_access::saved_query_original_matches;
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
use tablecraft_sql::ParseLimits;

impl Document {
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(crate) fn inspect_saved_query_sql_action(
        &mut self,
        target: &SavedQueryTarget,
        draft_revision: u64,
        sql: &Arc<String>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        let _span = tracing::debug_span!("application.inspect_saved_query_sql_action").entered();
        // Cancellation, document revision and actual saved native ID/name are
        // validated before parsing authored text or issuing any inspection.
        check(cancelled)?;
        if target.document_revision != self.revision {
            return Err(Error::StaleSavedQuery);
        }
        if !self.source.editable_native() {
            return Err(EditError::ReadOnlySource.into());
        }
        let actual = self.inspect_query_sql_target(target, cancelled)?;
        if !matches!(
            &actual,
            SavedQueryInspection::Update(_) | SavedQueryInspection::Delete(_)
        ) {
            return Err(QuerySqlEditError::Unsupported.into());
        }
        let mut syntax = syntax_budget();
        let original = parsed(sql, &mut syntax, cancelled)?;
        if !saved_query_original_matches(
            &original,
            &actual,
            ParseLimits::default(),
            &mut syntax,
            cancelled,
        )
        .map_err(QuerySqlEditError::Observation)?
        {
            return Err(QuerySqlEditError::OriginalChanged.into());
        }
        let mut output = Presentation::new(cancelled);
        // NO_CLONE: The issued inspection outlives the borrowed worker command;
        // its exact saved name needs an independently paid retained owner.
        let saved = SavedQueryTarget {
            document_revision: target.document_revision,
            object_id: target.object_id,
            name: output.text(&target.name)?,
        };
        check(cancelled)?;
        output.allocation(sql.capacity(), size_of::<u8>())?;
        // NO_CLONE: The immutable command and issued inspection retain the same
        // admitted SQL allocation across the worker response boundary.
        self.issue_query_inspection(
            Arc::clone(sql),
            &original,
            InspectionOrigin::SavedSql {
                target: saved,
                draft_revision,
            },
            &mut output,
            cancelled,
        )
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    pub(crate) fn inspect_saved_query_sql_action(
        &mut self,
        target: &SavedQueryTarget,
        _draft_revision: u64,
        _sql: &Arc<String>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        check(cancelled)?;
        if target.document_revision != self.revision {
            return Err(Error::StaleSavedQuery);
        }
        Err(EditError::UnsupportedPlatform.into())
    }
}
