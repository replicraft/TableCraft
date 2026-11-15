//! Guarded publication verifies the actual native body through its inert owner.
use crate::editing::query_syntax::syntax_budget;
use crate::{Error, QueryCreatedBodyKind, QueryCreatedReopen};
use tablecraft_access::{
    NativeSavedReadError, SavedQueryInspection, reconstruct_saved_query_inspection,
};
use tablecraft_ace::SavedQueryDefinition;
use tablecraft_sql::ParseLimits;

impl QueryCreatedReopen {
    pub(crate) fn verify_body(
        &self,
        definition: SavedQueryDefinition,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), Error> {
        let actual = reconstruct_saved_query_inspection(
            definition,
            ParseLimits::default(),
            &mut syntax_budget(),
            cancelled,
        )
        .map_err(NativeSavedReadError::from)?;
        let kind = match actual {
            SavedQueryInspection::Read(_) => QueryCreatedBodyKind::Read,
            SavedQueryInspection::Update(_) => QueryCreatedBodyKind::Update,
        };
        if kind != self.body_kind() {
            return Err(Error::QueryCreatedSourceChanged);
        }
        Ok(())
    }
}
