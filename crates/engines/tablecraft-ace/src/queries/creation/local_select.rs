//! Actual local source projection candidate, distinct from the constant request.
mod definition;
pub use definition::LocalSelectQueryCreationDefinition;

use crate::{NativeImage, NativeQueryStorageChange, QueryCreationError, header::check};
use tablecraft_core::limits::ResourceBudget;

/// Metadata identities freshly derived from the immutable source, never row data.
pub(crate) struct LocalSelectSourceIdentity {
    pub native_id: i32,
    pub definition: u32,
    pub numbers: Vec<Option<u16>>,
}

/// A completely proved immutable local SELECT image pair; not a save permission.
pub struct NativeLocalSelectQueryCreationCandidate {
    pub(super) before: NativeImage,
    pub(super) after: NativeImage,
    pub(super) definition: LocalSelectQueryCreationDefinition,
    pub(super) native_id: i32,
    pub(super) storage_change: NativeQueryStorageChange,
    pub(super) source: LocalSelectSourceIdentity,
}

impl NativeImage {
    /// Construct a typed direct-field/wildcard SELECT over one real local table.
    /// No SQL parser, query evaluation, metadata inference from rows or clock runs.
    ///
    /// # Errors
    /// Refuses incompatible source/field metadata, ownership/programs, placement,
    /// names, stale identities, failed proof, cancellation and caller limits.
    pub fn prepare_local_select_query_creation(
        self,
        definition: LocalSelectQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeLocalSelectQueryCreationCandidate, QueryCreationError> {
        let _span = tracing::debug_span!("native.local_select_query_creation.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built = crate::table::mutation::query_creation::local_select::build(
            &self,
            &definition,
            budget,
            cancelled,
        )?;
        Ok(NativeLocalSelectQueryCreationCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            storage_change: built.storage_change,
            source: built.source,
        })
    }
}

impl NativeLocalSelectQueryCreationCandidate {
    /// Complete original immutable native image.
    pub fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    /// Complete independently proved replacement image.
    pub fn candidate_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    /// Typed declaration used to construct this candidate.
    pub fn definition(&self) -> &LocalSelectQueryCreationDefinition {
        &self.definition
    }

    /// Allocated native catalog query identity.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }

    /// Sealed technical system-storage effect of this construction.
    pub const fn storage_change(&self) -> NativeQueryStorageChange {
        self.storage_change
    }

    /// Actual source table catalog identity.
    pub const fn source_native_id(&self) -> i32 {
        self.source.native_id
    }

    /// Actual source table definition page.
    pub const fn source_definition_page(&self) -> u32 {
        self.source.definition
    }

    /// Actual native field identities; wildcard entries are absent.
    pub fn projected_native_numbers(&self) -> &[Option<u16>] {
        &self.source.numbers
    }
}

#[cfg(test)]
mod tests;
