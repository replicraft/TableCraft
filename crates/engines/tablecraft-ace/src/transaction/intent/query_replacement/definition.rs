//! TCQR2 semantic original retains the complete typed proposed body and existing identity.
mod codec;
#[cfg(feature = "ace16-create")]
mod planning;
mod recovery;

use super::{NativeIntentError, binding};
use crate::QueryDefinitionReplacementBody;
use crate::{InspectError, NativeRecoveryQualificationError, header::check};
#[cfg(feature = "ace16-create")]
use crate::{
    NativeImage, QueryDefinitionReplacementDefinition, QueryDefinitionReplacementError,
    queries::replacement::definition::effect::{Effect, Parts},
};
#[cfg(feature = "ace16-create")]
use tablecraft_core::limits::Resource;
use tablecraft_core::{
    limits::{LimitError, ResourceBudget},
    values::LegacyDateTime,
};
use thiserror::Error;

#[cfg(feature = "ace16-create")]
pub use planning::RecoverableNativeQueryDefinitionReplacementPlan;
pub use recovery::QualifiedNativeQueryDefinitionReplacementRecovery;

/// Data decoding or complete fresh native reconstruction was refused.
#[derive(Debug, Error)]
pub enum QueryDefinitionReplacementIntentError {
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
    Native(#[from] QueryDefinitionReplacementError),
    /// Malformed family, body kind, shape, names or identity representation.
    #[error("invalid native query definition replacement original")]
    InvalidRecord,
    /// Recognized replacement family with another version.
    #[error("native query definition replacement original version is unsupported")]
    UnsupportedVersion,
    /// Native definition replacement support is unavailable in this build.
    #[error("native query definition replacement reconstruction is unavailable")]
    UnsupportedSource,
    /// Complete original image differs from the captured binding.
    #[error("native query definition replacement original image differs")]
    BeforeMismatch,
    /// Fresh construction selected a different query or source identity.
    #[error("native query definition replacement identity differs")]
    IdentityMismatch,
}

impl From<LimitError> for QueryDefinitionReplacementIntentError {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

/// Closed TCQR0002 data, never native planning or arbitrary-row authority.
pub struct NativeQueryDefinitionReplacementIntent {
    body: QueryDefinitionReplacementBody,
    numbers: Vec<Option<u16>>,
    native_id: i32,
    source_id: i32,
    source_definition: u32,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
}

impl NativeQueryDefinitionReplacementIntent {
    /// Wire total is checked u32; callers still pay actual decoding/encoding work.
    pub const MAX_ENCODED_BYTES: usize = u32::MAX as usize;

    /// Complete inert proposed declaration, independent of construction authority.
    pub fn body(&self) -> &QueryDefinitionReplacementBody {
        &self.body
    }

    /// Existing native query name.
    pub fn name(&self) -> &str {
        self.body.name()
    }

    /// Exact caller-captured catalog DateUpdate.
    pub const fn captured_update(&self) -> LegacyDateTime {
        self.body.captured_update()
    }

    /// Metadata-bound direct field identities; wildcard/expression entries are absent.
    pub fn projected_native_numbers(&self) -> &[Option<u16>] {
        &self.numbers
    }

    /// Retained native catalog query identity.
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

    /// Encode only this typed definition profile under cumulative caller budgets.
    /// # Errors
    /// Refuses representation, allocation, cancellation and resource exhaustion.
    pub fn encode(
        &self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>, QueryDefinitionReplacementIntentError> {
        codec::encode(self, budget, cancelled)
    }

    /// Complete borrowed frame validation precedes all owned name/list allocation.
    /// # Errors
    /// Refuses wrong family/version/kind/shape, malformed names, allocation and limits.
    pub fn decode(
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementIntentError> {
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
    ) -> Result<(), QueryDefinitionReplacementIntentError> {
        check(budget, cancelled)?;
        if bytes.len() as u64 != self.before_length
            || binding::digest_retained(bytes, budget, cancelled)? != self.before_binding
        {
            return Err(QueryDefinitionReplacementIntentError::BeforeMismatch);
        }
        Ok(())
    }

    #[cfg(feature = "ace16-create")]
    fn capture(
        parts: Parts,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(Effect, Self), QueryDefinitionReplacementIntentError> {
        check(budget, cancelled)?;
        let (definition, effect, source) = parts.into_parts();
        let before_length = effect.before_bytes().len() as u64;
        let native_id = effect.native_query_id();
        let before_binding = binding::digest_retained(effect.before_bytes(), budget, cancelled)?;
        let result = Self {
            body: definition.into_body(),
            numbers: source.numbers,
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
    ) -> Result<(Effect, Self), QueryDefinitionReplacementIntentError> {
        self.verify_before(image.as_bytes(), budget, cancelled)?;
        let Self {
            body,
            numbers,
            native_id,
            source_id,
            source_definition,
            before_length,
            before_binding,
        } = self;
        let definition = QueryDefinitionReplacementDefinition::from_body(body, budget, cancelled)?;
        let candidate =
            image.prepare_query_definition_replacement(definition, budget, cancelled)?;
        budget.charge(
            Resource::Steps,
            numbers
                .len()
                .max(candidate.projected_native_numbers().len()) as u64,
        )?;
        if candidate.native_query_id() != native_id
            || candidate.source_native_id() != source_id
            || candidate.source_definition_page() != source_definition
            || candidate.projected_native_numbers() != numbers.as_slice()
        {
            return Err(QueryDefinitionReplacementIntentError::IdentityMismatch);
        }
        let (definition, effect, source) =
            candidate.into_definition_replacement_parts().into_parts();
        check(budget, cancelled)?;
        Ok((
            effect,
            Self {
                body: definition.into_body(),
                numbers: source.numbers,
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
