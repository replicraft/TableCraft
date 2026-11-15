//! TCQC4 semantic originals retain typed role-scoped declaration metadata and full source.
mod codec;
#[cfg(feature = "ace16-create")]
mod planning;
mod recovery;

use super::{NativeIntentError, binding};
use crate::{
    InspectError, NativeRecoveryQualificationError, NativeUpdateQueryDeclaration, header::check,
};
#[cfg(feature = "ace16-create")]
use crate::{
    NativeImage, QueryCreationError, UpdateQueryCreationDefinition,
    queries::creation::effect::{NativeQueryCreationEffect, NativeUpdateQueryCreationParts},
};
use tablecraft_core::{
    limits::{LimitError, ResourceBudget},
    values::LegacyDateTime,
};
use thiserror::Error;

#[cfg(feature = "ace16-create")]
pub use planning::RecoverableNativeUpdateQueryCreationPlan;
pub use recovery::QualifiedNativeUpdateQueryCreationRecovery;

/// Data decoding or complete fresh native reconstruction was refused.
#[derive(Debug, Error)]
pub enum UpdateQueryCreationIntentError {
    /// Native inspection, allocation, cancellation or caller resource failure.
    #[error(transparent)]
    Inspect(#[from] InspectError),
    /// Complete source binding or representation failure.
    #[error(transparent)]
    Binding(#[from] NativeIntentError),
    /// Fresh native or expected-image proof failure.
    #[error(transparent)]
    Proof(#[from] NativeRecoveryQualificationError),
    #[cfg(feature = "ace16-create")]
    /// Typed native definition, source, placement or preservation refusal.
    #[error(transparent)]
    Native(#[from] QueryCreationError),
    /// Malformed family, shape, names, assignment shape or identity representation.
    #[error("invalid native UPDATE creation original")]
    InvalidRecord,
    /// Recognized creation family with another version.
    #[error("native UPDATE creation original version is unsupported")]
    UnsupportedVersion,
    /// Native constructive support is unavailable in this build.
    #[error("native UPDATE creation reconstruction is unavailable")]
    UnsupportedSource,
    /// Complete original image differs from the captured binding.
    #[error("native UPDATE creation original image differs")]
    BeforeMismatch,
    /// Fresh construction selected a different query or source identity.
    #[error("native UPDATE creation identity differs")]
    IdentityMismatch,
}

impl From<LimitError> for UpdateQueryCreationIntentError {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

/// Closed TCQC0004 data, never native planning or arbitrary-row authority.
pub struct NativeUpdateQueryCreationIntent {
    declaration: NativeUpdateQueryDeclaration,
    native_id: i32,
    source_id: i32,
    source_definition: u32,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
}

impl NativeUpdateQueryCreationIntent {
    /// Wire total is checked u32; callers still pay actual decoding/encoding work.
    pub const MAX_ENCODED_BYTES: usize = u32::MAX as usize;

    /// Ordered inert UPDATE declaration, independent of construction authority.
    pub fn declaration(&self) -> &NativeUpdateQueryDeclaration {
        &self.declaration
    }

    /// Destination native query name.
    pub fn name(&self) -> &str {
        self.declaration.name()
    }

    /// Exact caller-captured catalog creation/update DATE.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.declaration.captured_at()
    }

    /// Allocated native catalog query identity.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }

    /// Actual source table catalog identity.
    pub const fn source_native_id(&self) -> i32 {
        self.source_id
    }

    /// Actual source table definition page.
    pub const fn source_definition_page(&self) -> u32 {
        self.source_definition
    }

    /// Complete original image length retained by the semantic original.
    pub const fn before_length(&self) -> u64 {
        self.before_length
    }

    /// Encode only this typed UPDATE profile under cumulative caller budgets.
    /// # Errors
    /// Refuses representation, allocation, cancellation and resource exhaustion.
    pub fn encode(
        &self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>, UpdateQueryCreationIntentError> {
        codec::encode(self, budget, cancelled)
    }

    /// Complete borrowed frame validation precedes all owned name/list allocation.
    /// # Errors
    /// Refuses wrong family/version/kind/shape, malformed names, allocation and limits.
    pub fn decode(
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, UpdateQueryCreationIntentError> {
        codec::decode(bytes, budget, cancelled)
    }

    /// Verify the complete retained BEFORE before any native reconstruction.
    /// # Errors
    /// Refuses changed length/digest, cancellation and caller resource failures.
    pub fn verify_before(
        &self,
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), UpdateQueryCreationIntentError> {
        check(budget, cancelled)?;
        if bytes.len() as u64 != self.before_length
            || binding::digest_retained(bytes, budget, cancelled)? != self.before_binding
        {
            return Err(UpdateQueryCreationIntentError::BeforeMismatch);
        }
        Ok(())
    }

    #[cfg(feature = "ace16-create")]
    fn capture(
        parts: NativeUpdateQueryCreationParts,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(NativeQueryCreationEffect, Self), UpdateQueryCreationIntentError> {
        check(budget, cancelled)?;
        let (definition, effect, source) = parts.into_parts();
        if !effect.is_update() {
            return Err(UpdateQueryCreationIntentError::IdentityMismatch);
        }

        let before_length = effect.before_bytes().len() as u64;
        let native_id = effect.native_query_id();
        let before_binding = binding::digest_retained(effect.before_bytes(), budget, cancelled)?;
        let result = Self {
            declaration: definition.into_declaration(),
            source_id: source.native_id,
            source_definition: source.definition,
            native_id,
            before_length,
            before_binding,
        };
        codec::validate(&result, budget, cancelled)?;
        Ok((effect, result))
    }

    #[cfg(feature = "ace16-create")]
    fn reconstruct(
        self,
        image: NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(NativeQueryCreationEffect, Self), UpdateQueryCreationIntentError> {
        self.verify_before(image.as_bytes(), budget, cancelled)?;
        let Self {
            declaration,
            native_id,
            source_id,
            source_definition,
            before_length,
            before_binding,
        } = self;
        let definition =
            UpdateQueryCreationDefinition::from_declaration(declaration, budget, cancelled)?;
        let candidate = image.prepare_update_query_creation(definition, budget, cancelled)?;
        if candidate.native_query_id() != native_id
            || candidate.source_native_id() != source_id
            || candidate.source_definition_page() != source_definition
        {
            return Err(UpdateQueryCreationIntentError::IdentityMismatch);
        }
        let (definition, effect, _) = candidate.into_creation_parts().into_parts();
        check(budget, cancelled)?;
        Ok((
            effect,
            Self {
                declaration: definition.into_declaration(),
                native_id,
                source_id,
                source_definition,
                before_length,
                before_binding,
            },
        ))
    }
}

#[cfg(test)]
mod tests;
