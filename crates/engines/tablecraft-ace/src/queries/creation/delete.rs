//! Immutable DELETE creation candidate; no journal or row-action authority.
pub(crate) mod definition;
pub use definition::DeleteQueryCreationDefinition;

use super::source_identity::QuerySourceIdentity;
use crate::{NativeImage, NativeQueryStorageChange, QueryCreationError, header::check};
use tablecraft_core::limits::ResourceBudget;

/// Proved new DELETE definition bytes, never permission to run or save an action.
pub struct NativeDeleteQueryCreationCandidate {
    pub(super) before: NativeImage,
    pub(super) after: NativeImage,
    pub(super) definition: DeleteQueryCreationDefinition,
    pub(super) native_id: i32,
    pub(super) storage_change: NativeQueryStorageChange,
    pub(super) source: QuerySourceIdentity,
}

impl NativeImage {
    /// Construct an inert DELETE QueryDef over one actual declared local table.
    /// Target expressions and WHERE remain inert metadata, not executable binding.
    ///
    /// # Errors
    /// Refuses source/ownership/program/geometry restrictions, invalid declaration,
    /// failed full-image proof, resource exhaustion, allocation or cancellation.
    pub fn prepare_delete_query_creation(
        self,
        definition: DeleteQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeDeleteQueryCreationCandidate, QueryCreationError> {
        let _span = tracing::debug_span!("native.delete_query_creation.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built = crate::table::mutation::query_creation::delete::build(
            &self,
            &definition,
            crate::table::mutation::query_creation::SourcePolicy::Fixed,
            budget,
            cancelled,
        )?;
        Ok(NativeDeleteQueryCreationCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            storage_change: built.storage_change,
            source: built.source,
        })
    }
}

impl NativeDeleteQueryCreationCandidate {
    /// Complete immutable original image.
    pub fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }
    /// Complete independently proved candidate image.
    pub fn candidate_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }
    /// Exact captured declaration.
    pub fn definition(&self) -> &DeleteQueryCreationDefinition {
        &self.definition
    }
    /// Real allocated signed native query identity.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }
    /// Actual technical system-storage effect, not a save receipt.
    pub const fn storage_change(&self) -> NativeQueryStorageChange {
        self.storage_change
    }
    /// Actual declared table's native identity; unresolved target text is separate.
    pub const fn source_native_id(&self) -> i32 {
        self.source.native_id
    }
    /// Actual declared table's TDEF page.
    pub const fn source_definition_page(&self) -> u32 {
        self.source.definition
    }
}

#[cfg(test)]
mod tests;
