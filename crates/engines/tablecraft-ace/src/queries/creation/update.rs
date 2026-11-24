//! Immutable UPDATE creation candidate; no journal or row-action authority.
pub(crate) mod definition;
pub use definition::UpdateQueryCreationDefinition;

use super::source_identity::QuerySourceIdentity;
use crate::{NativeImage, NativeQueryStorageChange, QueryCreationError, header::check};
use tablecraft_core::limits::ResourceBudget;

/// Proved new UPDATE definition bytes, never permission to run or save an action.
pub struct NativeUpdateQueryCreationCandidate {
    pub(super) before: NativeImage,
    pub(super) after: NativeImage,
    pub(super) definition: UpdateQueryCreationDefinition,
    pub(super) native_id: i32,
    pub(super) storage_change: NativeQueryStorageChange,
    pub(super) source: QuerySourceIdentity,
}

impl NativeImage {
    /// Construct an inert UPDATE QueryDef over one actual declared local table.
    /// Referenced assignment targets/RHS remain metadata, not executable binding.
    ///
    /// # Errors
    /// Refuses source/ownership/program/geometry restrictions, invalid declaration,
    /// failed full-image proof, resource exhaustion, allocation or cancellation.
    pub fn prepare_update_query_creation(
        self,
        definition: UpdateQueryCreationDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeUpdateQueryCreationCandidate, QueryCreationError> {
        let _span = tracing::debug_span!("native.update_query_creation.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built = crate::table::mutation::query_creation::update::build(
            &self,
            &definition,
            crate::table::mutation::query_creation::SourcePolicy::Fixed,
            budget,
            cancelled,
        )?;
        Ok(NativeUpdateQueryCreationCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            storage_change: built.storage_change,
            source: built.source,
        })
    }
}

impl NativeUpdateQueryCreationCandidate {
    /// Complete immutable original image.
    pub fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }
    /// Complete independently proved candidate image.
    pub fn candidate_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }
    /// Exact captured declaration.
    pub fn definition(&self) -> &UpdateQueryCreationDefinition {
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
