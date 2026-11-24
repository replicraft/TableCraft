//! Distinct all-source SELECT candidate; no journal, execution or publication cap.
pub(crate) mod definition;
use crate::{
    NativeImage, NativeQueryStorageChange, NativeRelationalProjectionBinding,
    NativeRelationalSourceObservation, QueryCreationError, header::check,
    queries::relational_select::source_identity::CapturedSources,
};
pub use definition::RelationalSelectQueryCreationDefinition;
use tablecraft_core::limits::ResourceBudget;

/// Independently proved image pair retaining every local source occurrence.
/// This candidate cannot become an effect, journal or normal save capability.
pub struct NativeRelationalSelectQueryCreationCandidate {
    before: NativeImage,
    after: NativeImage,
    definition: RelationalSelectQueryCreationDefinition,
    native_id: i32,
    storage_change: NativeQueryStorageChange,
    source: CapturedSources,
}

impl NativeImage {
    /// Construct inert relational SELECT metadata over actual qualified local tables.
    /// No user rows, expressions, query functions or provider strings are executed.
    ///
    /// # Errors
    /// Refuses unqualified source occurrences, ambiguous fields, unsupported storage,
    /// programs, failed complete-image proof, cancellation or caller resource limits.
    pub fn prepare_relational_select_query_creation(
        self,
        definition: RelationalSelectQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeRelationalSelectQueryCreationCandidate, QueryCreationError> {
        let _span =
            tracing::debug_span!("native.relational_select_query_creation.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built = crate::table::mutation::query_creation::relational_select::build(
            &self,
            &definition,
            budget,
            cancelled,
        )?;
        Ok(NativeRelationalSelectQueryCreationCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            storage_change: built.storage_change,
            source: built.source,
        })
    }
}

impl NativeRelationalSelectQueryCreationCandidate {
    /// Complete original source image.
    pub fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    /// Complete independently proved result image, never an arbitrary replacement.
    pub fn after_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    /// Immutable caller-captured relation and clause data.
    pub fn definition(&self) -> &RelationalSelectQueryCreationDefinition {
        &self.definition
    }

    /// Actual allocated native catalog identity.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }

    /// Actual existing or initialized system storage effect.
    pub const fn storage_change(&self) -> NativeQueryStorageChange {
        self.storage_change
    }

    /// Every ordered source occurrence's independently qualified physical facts.
    pub fn source_occurrences(&self) -> &[NativeRelationalSourceObservation] {
        &self.source.occurrences
    }

    /// Direct projection identities; expressions and wildcards remain absent.
    pub fn projected_native_bindings(&self) -> &[Option<NativeRelationalProjectionBinding>] {
        &self.source.projections
    }
}

#[cfg(test)]
mod tests;
