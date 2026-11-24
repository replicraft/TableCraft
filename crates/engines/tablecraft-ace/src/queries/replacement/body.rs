//! Expanded four-body replacement capability over the shared native preparation owner.
use crate::{
    NativeImage, QueryDefinitionReplacementDefinition, QueryDefinitionReplacementError,
    header::check, queries::creation::source_identity::QuerySourceIdentity,
};
use tablecraft_core::limits::ResourceBudget;

/// Complete independently proved replacement, distinct from legacy TCQR2 authority.
pub struct NativeQueryBodyReplacementCandidate {
    pub(super) before: NativeImage,
    pub(super) after: NativeImage,
    pub(super) definition: QueryDefinitionReplacementDefinition,
    pub(super) native_id: i32,
    pub(super) source: Option<QuerySourceIdentity>,
}

impl NativeImage {
    /// Observe a known SELECT/UPDATE/DELETE target without acquiring save authority.
    /// # Errors
    /// Refuses unsupported metadata, physical storage, programs, cancellation or resources.
    pub fn inspect_query_body_replacement_source(
        &self,
        name: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<i32, QueryDefinitionReplacementError> {
        self.require_retained_capture()?;
        crate::table::mutation::query_creation::replacement::definition::inspect_complete(
            self, name, budget, cancelled,
        )
        .map_err(QueryDefinitionReplacementError::from)
    }

    /// Inspect the actual normal TCQR3 source using its positively derived cohort.
    /// Known opaque bystanders are preserved, while the selected target still
    /// passes the complete four-body binder. No SQL, parameters or provider runs.
    ///
    /// # Errors
    /// Refuses unsupported metadata, source programs or physical storage,
    /// failed selected binding, cancellation and cumulative caller limits.
    pub fn inspect_recoverable_query_body_replacement_source(
        &self,
        name: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<i32, QueryDefinitionReplacementError> {
        self.require_retained_capture()?;
        crate::table::mutation::query_creation::replacement::definition::inspect_recoverable(
            self, name, budget, cancelled,
        )
        .map_err(QueryDefinitionReplacementError::from)
    }

    /// Replace a complete declared body while preserving its native identity and DateCreate.
    /// Source-free constants have no table identity; inert target syntax is not executed.
    /// # Errors
    /// Refuses metadata/source/program/placement/proof failures, cancellation and resources.
    pub fn prepare_query_body_replacement(
        self,
        definition: QueryDefinitionReplacementDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeQueryBodyReplacementCandidate, QueryDefinitionReplacementError> {
        let _span = tracing::debug_span!("native.query_body_replacement.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built =
            crate::table::mutation::query_creation::replacement::definition::build_complete(
                &self,
                &definition,
                budget,
                cancelled,
            )?;
        Ok(NativeQueryBodyReplacementCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            source: built.source,
        })
    }
}

impl NativeQueryBodyReplacementCandidate {
    /// Complete original image retained by this candidate.
    pub fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    /// Complete independently proved replacement; this is not journal authority.
    pub fn candidate_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    /// Real owned proposed declaration data.
    pub fn definition(&self) -> &QueryDefinitionReplacementDefinition {
        &self.definition
    }

    /// Exact existing native query identity, never a new object allocation.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }

    /// Actual declared table identity, absent for source-free constants.
    pub fn source_native_id(&self) -> Option<i32> {
        self.source.as_ref().map(|source| source.native_id)
    }

    /// Actual declared table definition page, absent for source-free constants.
    pub fn source_definition_page(&self) -> Option<u32> {
        self.source.as_ref().map(|source| source.definition)
    }

    /// Local SELECT field identities; other declarations have no projection membership.
    pub fn projected_native_numbers(&self) -> &[Option<u16>] {
        self.source
            .as_ref()
            .map_or(&[], |source| source.numbers.as_slice())
    }
}

#[cfg(test)]
mod tests;
