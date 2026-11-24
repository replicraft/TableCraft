//! Explicit opaque-bystander preservation over the shared complete-body builder and proof.
use crate::{
    NativeImage, QueryDefinitionReplacementDefinition, QueryDefinitionReplacementError,
    header::check, queries::creation::source_identity::QuerySourceIdentity,
};
use tablecraft_core::limits::ResourceBudget;

/// Complete raw/Memo preservation certificate for known opaque bystander QueryDefs.
/// This nominal candidate has no journal, plan, original or execution conversion.
pub struct NativeQueryBodyPreservationCandidate {
    before: NativeImage,
    after: NativeImage,
    definition: QueryDefinitionReplacementDefinition,
    native_id: i32,
    source: Option<QuerySourceIdentity>,
}

impl NativeImage {
    /// Observe a strict SELECT/UPDATE/DELETE target among exact known QueryDef bystanders.
    /// Bystander expressions, provider strings and parameters are never bound or executed.
    /// # Errors
    /// Refuses unsupported metadata, physical storage, programs, cancellation or resources.
    pub fn inspect_query_body_preservation_source(
        &self,
        name: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<i32, QueryDefinitionReplacementError> {
        self.require_retained_capture()?;
        crate::table::mutation::query_creation::replacement::definition::inspect_preserved(
            self, name, budget, cancelled,
        )
        .map_err(QueryDefinitionReplacementError::from)
    }

    /// Replace a strict four-body target while retaining opaque known bystander records.
    /// Exact known family/type pairs are required; unsupported catalog payloads still refuse.
    /// Ordered raw record/Memo ownership and every unrelated image byte are proved unchanged.
    /// Source-free constants have no table identity; inert target syntax is not executed.
    /// # Errors
    /// Refuses metadata/source/program/placement/proof failures, cancellation and resources.
    pub fn prepare_query_body_preservation(
        self,
        definition: QueryDefinitionReplacementDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeQueryBodyPreservationCandidate, QueryDefinitionReplacementError> {
        let _span = tracing::debug_span!("native.query_body_preservation.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built =
            crate::table::mutation::query_creation::replacement::definition::build_preserved(
                &self,
                &definition,
                budget,
                cancelled,
            )?;
        Ok(NativeQueryBodyPreservationCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            source: built.source,
        })
    }
}

impl NativeQueryBodyPreservationCandidate {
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
