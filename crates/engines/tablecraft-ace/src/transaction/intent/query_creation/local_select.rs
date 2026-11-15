//! TCQC2 semantic originals retain typed Field/Wildcard components and full source.
mod codec;
#[cfg(feature = "ace16-create")]
mod planning;
mod recovery;

use super::{NativeIntentError, binding};
use crate::{
    InspectError, NativeLocalSelectProjection, NativeRecoveryQualificationError, header::check,
};
#[cfg(feature = "ace16-create")]
use crate::{
    LocalSelectQueryCreationDefinition, NativeImage, QueryCreationError,
    queries::creation::effect::{NativeLocalSelectQueryCreationParts, NativeQueryCreationEffect},
};
#[cfg(feature = "ace16-create")]
use tablecraft_core::limits::Resource;
use tablecraft_core::{
    limits::{LimitError, ResourceBudget},
    values::LegacyDateTime,
};
use thiserror::Error;

#[cfg(feature = "ace16-create")]
pub use planning::RecoverableNativeLocalSelectQueryCreationPlan;
pub use recovery::QualifiedNativeLocalSelectQueryCreationRecovery;

/// Data decoding or complete fresh native reconstruction was refused.
#[derive(Debug, Error)]
pub enum LocalSelectQueryCreationIntentError {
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
    /// Malformed family, shape, names, projection kind or identity representation.
    #[error("invalid native local SELECT creation original")]
    InvalidRecord,
    /// Recognized creation family with another version.
    #[error("native local SELECT creation original version is unsupported")]
    UnsupportedVersion,
    /// Native constructive support is unavailable in this build.
    #[error("native local SELECT creation reconstruction is unavailable")]
    UnsupportedSource,
    /// Complete original image differs from the captured binding.
    #[error("native local SELECT creation original image differs")]
    BeforeMismatch,
    /// Fresh construction selected a different query or source identity.
    #[error("native local SELECT creation identity differs")]
    IdentityMismatch,
}

impl From<LimitError> for LocalSelectQueryCreationIntentError {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

/// Closed TCQC0002 data, never native planning or arbitrary-row authority.
pub struct NativeLocalSelectQueryCreationIntent {
    name: String,
    table: String,
    source_alias: Option<String>,
    projections: Vec<NativeLocalSelectProjection>,
    numbers: Vec<Option<u16>>,
    captured_at: LegacyDateTime,
    native_id: i32,
    source_id: i32,
    source_definition: u32,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
}

impl NativeLocalSelectQueryCreationIntent {
    /// Wire total is checked u32; callers still pay actual decoding/encoding work.
    pub const MAX_ENCODED_BYTES: usize = u32::MAX as usize;

    /// Destination native query name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Written local source table name.
    pub fn table(&self) -> &str {
        &self.table
    }

    /// Optional written source alias.
    pub fn source_alias(&self) -> Option<&str> {
        self.source_alias.as_deref()
    }

    /// Ordered typed projections; wildcards remain unexpanded.
    pub fn projections(&self) -> &[NativeLocalSelectProjection] {
        &self.projections
    }

    /// Actual field identities; a wildcard has no field identity.
    pub fn projected_native_numbers(&self) -> &[Option<u16>] {
        &self.numbers
    }

    /// Exact caller-captured catalog creation and update timestamp.
    pub const fn captured_at(&self) -> LegacyDateTime {
        self.captured_at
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

    /// Encode only this typed local profile under cumulative caller budgets.
    /// # Errors
    /// Refuses representation, allocation, cancellation and resource exhaustion.
    pub fn encode(
        &self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>, LocalSelectQueryCreationIntentError> {
        codec::encode(self, budget, cancelled)
    }

    /// Complete borrowed frame validation precedes all owned name/list allocation.
    /// # Errors
    /// Refuses wrong family/version/kind/shape, malformed names, allocation and limits.
    pub fn decode(
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, LocalSelectQueryCreationIntentError> {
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
    ) -> Result<(), LocalSelectQueryCreationIntentError> {
        check(budget, cancelled)?;
        if bytes.len() as u64 != self.before_length
            || binding::digest_retained(bytes, budget, cancelled)? != self.before_binding
        {
            return Err(LocalSelectQueryCreationIntentError::BeforeMismatch);
        }
        Ok(())
    }

    #[cfg(feature = "ace16-create")]
    fn capture(
        parts: NativeLocalSelectQueryCreationParts,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(NativeQueryCreationEffect, Self), LocalSelectQueryCreationIntentError> {
        check(budget, cancelled)?;
        let (definition, effect, source) = parts.into_parts();
        if !effect.is_local_select() {
            return Err(LocalSelectQueryCreationIntentError::IdentityMismatch);
        }

        let (name, table, source_alias, projections, captured_at) = definition.into_parts();
        let before_length = effect.before_bytes().len() as u64;
        let native_id = effect.native_query_id();
        let before_binding = binding::digest_retained(effect.before_bytes(), budget, cancelled)?;
        let result = Self {
            name,
            table,
            source_alias,
            projections,
            captured_at,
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
    ) -> Result<(NativeQueryCreationEffect, Self), LocalSelectQueryCreationIntentError> {
        self.verify_before(image.as_bytes(), budget, cancelled)?;
        let Self {
            name,
            table,
            source_alias,
            projections,
            numbers,
            captured_at,
            native_id,
            source_id,
            source_definition,
            before_length,
            before_binding,
        } = self;
        let definition = LocalSelectQueryCreationDefinition::from_owned(
            name,
            table,
            source_alias,
            projections,
            captured_at,
            budget,
            cancelled,
        )?;
        let candidate = image.prepare_local_select_query_creation(definition, budget, cancelled)?;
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
            return Err(LocalSelectQueryCreationIntentError::IdentityMismatch);
        }
        let (definition, effect, source) = candidate.into_creation_parts().into_parts();
        let (name, table, source_alias, projections, captured_at) = definition.into_parts();
        check(budget, cancelled)?;
        Ok((
            effect,
            Self {
                name,
                table,
                source_alias,
                projections,
                numbers: source.numbers,
                captured_at,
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
