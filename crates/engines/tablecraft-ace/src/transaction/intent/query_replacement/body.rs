//! TCQR3 semantic original retains the complete typed proposed body and existing identity.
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
    queries::{
        creation::source_identity::QuerySourceIdentity,
        replacement::definition::effect::{Effect, Parts},
    },
};
#[cfg(feature = "ace16-create")]
use tablecraft_core::limits::Resource;
use tablecraft_core::{
    limits::{LimitError, ResourceBudget},
    values::LegacyDateTime,
};
use thiserror::Error;

#[cfg(feature = "ace16-create")]
pub use planning::RecoverableNativeQueryBodyReplacementPlan;
pub use recovery::QualifiedNativeQueryBodyReplacementRecovery;

/// Data decoding or complete fresh native reconstruction was refused.
#[derive(Debug, Error)]
pub enum QueryBodyReplacementIntentError {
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
    #[error("invalid native query body replacement original")]
    InvalidRecord,
    /// Recognized replacement family with another version.
    #[error("native query body replacement original version is unsupported")]
    UnsupportedVersion,
    /// Native definition replacement support is unavailable in this build.
    #[error("native query body replacement reconstruction is unavailable")]
    UnsupportedSource,
    /// Complete original image differs from the captured binding.
    #[error("native query body replacement original image differs")]
    BeforeMismatch,
    /// Fresh construction selected a different query or source identity.
    #[error("native query body replacement identity differs")]
    IdentityMismatch,
}

impl From<LimitError> for QueryBodyReplacementIntentError {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

#[derive(Clone, Copy)]
struct Source {
    native_id: i32,
    definition: u32,
}

/// Closed TCQR0003 data, never native planning or arbitrary-row authority.
pub struct NativeQueryBodyReplacementIntent {
    body: QueryDefinitionReplacementBody,
    numbers: Vec<Option<u16>>,
    native_id: i32,
    source: Option<Source>,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
}

impl NativeQueryBodyReplacementIntent {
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

    /// Actual source table catalog identity, absent for a genuine constant body.
    pub fn source_native_id(&self) -> Option<i32> {
        self.source.map(|source| source.native_id)
    }

    /// Actual source table definition page, absent for a genuine constant body.
    pub fn source_definition_page(&self) -> Option<u32> {
        self.source.map(|source| source.definition)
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
    ) -> Result<Vec<u8>, QueryBodyReplacementIntentError> {
        codec::encode(self, budget, cancelled)
    }

    /// Complete borrowed frame validation precedes all owned name/list allocation.
    /// # Errors
    /// Refuses wrong family/version/kind/shape, malformed names, allocation and limits.
    pub fn decode(
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryBodyReplacementIntentError> {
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
    ) -> Result<(), QueryBodyReplacementIntentError> {
        check(budget, cancelled)?;
        if bytes.len() as u64 != self.before_length
            || binding::digest_retained(bytes, budget, cancelled)? != self.before_binding
        {
            return Err(QueryBodyReplacementIntentError::BeforeMismatch);
        }
        Ok(())
    }

    #[cfg(feature = "ace16-create")]
    fn capture(
        parts: Parts<Option<QuerySourceIdentity>>,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(Effect, Self), QueryBodyReplacementIntentError> {
        check(budget, cancelled)?;
        let (definition, effect, source) = parts.into_parts();
        let before_length = effect.before_bytes().len() as u64;
        let native_id = effect.native_query_id();
        let before_binding = binding::digest_retained(effect.before_bytes(), budget, cancelled)?;
        let (source, numbers) = match source {
            Some(source) => (
                Some(Source {
                    native_id: source.native_id,
                    definition: source.definition,
                }),
                source.numbers,
            ),
            None => (None, Vec::new()),
        };
        let result = Self {
            body: definition.into_body(),
            numbers,
            source,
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
    ) -> Result<(Effect, Self), QueryBodyReplacementIntentError> {
        self.verify_before(image.as_bytes(), budget, cancelled)?;
        let Self {
            body,
            numbers,
            native_id,
            source,
            before_length,
            before_binding,
        } = self;
        let definition = QueryDefinitionReplacementDefinition::from_body(body, budget, cancelled)?;
        let parts = Parts::prepare_body(image, definition, budget, cancelled)?;
        let (definition, effect, actual_source) = parts.into_parts();
        let actual_numbers = actual_source
            .as_ref()
            .map_or(&[][..], |source| source.numbers.as_slice());
        budget.charge(
            Resource::Steps,
            numbers.len().max(actual_numbers.len()) as u64,
        )?;
        if effect.native_query_id() != native_id
            || actual_source.as_ref().map(|source| source.native_id)
                != source.map(|source| source.native_id)
            || actual_source.as_ref().map(|source| source.definition)
                != source.map(|source| source.definition)
            || actual_numbers != numbers.as_slice()
        {
            return Err(QueryBodyReplacementIntentError::IdentityMismatch);
        }
        let numbers = actual_source.map_or_else(Vec::new, |source| source.numbers);
        check(budget, cancelled)?;
        Ok((
            effect,
            Self {
                body: definition.into_body(),
                numbers,
                native_id,
                source,
                before_length,
                before_binding,
            },
        ))
    }
}

#[cfg(test)]
mod tests;
