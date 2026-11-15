//! Fresh native semantic baseline observation, without a save capability.
use super::{QuerySqlDraft, QuerySqlEditError, display, platform};
use crate::{
    Error, Response, SavedQueryBodyKind, SavedQueryTarget,
    controls::check,
    display::Presentation,
    document::Document,
    editing::query_syntax::{parsed, syntax_budget},
};
use tablecraft_access::{SavedQueryInspection, saved_query_original_matches};
use tablecraft_sql::ParseLimits;

impl Document {
    pub(crate) fn inspect_restored_query_sql_draft(
        &mut self,
        target: &SavedQueryTarget,
        original_sql: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        let _span = tracing::debug_span!("application.inspect_restored_query_sql").entered();
        // Real native reconstruction first validates document and native identity.
        let actual = SavedQueryInspection::Read(self.read_query_sql_target(target, cancelled)?);
        let mut syntax = syntax_budget();
        let original = parsed(original_sql, &mut syntax, cancelled)?;
        let baseline_matches = saved_query_original_matches(
            &original,
            &actual,
            ParseLimits::default(),
            &mut syntax,
            cancelled,
        )
        .map_err(QuerySqlEditError::Observation)?;
        let mut output = Presentation::new(cancelled);
        let sql = display::query(actual.query(), &mut output)?;
        let eligibility = platform::query_sql::eligibility(self, target, &sql, cancelled)?;
        check(cancelled)?;
        Ok(Response::RestoredQuerySqlDraft {
            draft: QuerySqlDraft {
                target: SavedQueryTarget {
                    document_revision: target.document_revision,
                    object_id: target.object_id,
                    name: output.text(&target.name)?,
                },
                sql: Some(sql),
                eligibility,
                body_kind: SavedQueryBodyKind::Read,
            },
            baseline_matches,
        })
    }
}
