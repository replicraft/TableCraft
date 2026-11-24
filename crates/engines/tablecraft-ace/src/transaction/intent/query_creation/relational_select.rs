//! TCQC6 semantic originals retain typed role-scoped declaration metadata and full source.
#[cfg(feature = "ace16-create")]
mod planning;
mod recovery;

use super::{NativeIntentError, binding};
use crate::transaction::intent::relational_original::{self, Data, Original, View};
use crate::{
    InspectError, NativeRecoveryQualificationError, NativeRelationalProjectionBinding,
    NativeRelationalSelectDeclaration, NativeRelationalSourceObservation, header::check,
};
#[cfg(feature = "ace16-create")]
use crate::{
    NativeImage, QueryCreationError, RelationalSelectQueryCreationDefinition,
    queries::creation::effect::{
        NativeQueryCreationEffect, relational_select::NativeRelationalSelectQueryCreationParts,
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
pub use planning::RecoverableNativeRelationalSelectQueryCreationPlan;

/// Data decoding or complete fresh native reconstruction was refused.
#[derive(Debug, Error)]
pub enum RelationalSelectQueryCreationIntentError {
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
    #[error("invalid native relational SELECT creation original")]
    InvalidRecord,
    /// Recognized creation family with another version.
    #[error("native relational SELECT creation original version is unsupported")]
    UnsupportedVersion,
    /// Native constructive support is unavailable in this build.
    #[error("native relational SELECT creation reconstruction is unavailable")]
    UnsupportedSource,
    /// Complete original image differs from the captured binding.
    #[error("native relational SELECT creation original image differs")]
    BeforeMismatch,
    /// Fresh construction selected a different query or source identity.
    #[error("native relational SELECT creation identity differs")]
    IdentityMismatch,
}

impl From<LimitError> for RelationalSelectQueryCreationIntentError {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

/// Closed TCQC0006 data, never native planning or arbitrary-row authority.
pub struct NativeRelationalSelectQueryCreationIntent {
    declaration: NativeRelationalSelectDeclaration,
    occurrences: Vec<NativeRelationalSourceObservation>,
    bindings: Vec<Option<NativeRelationalProjectionBinding>>,
    native_id: i32,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
}

impl NativeRelationalSelectQueryCreationIntent {
    /// Wire total is checked u32; callers still pay actual decoding/encoding work.
    pub const MAX_ENCODED_BYTES: usize = u32::MAX as usize;

    /// Ordered inert SELECT declaration, independent of construction authority.
    pub fn declaration(&self) -> &NativeRelationalSelectDeclaration {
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

    /// Every ordered source occurrence's actual native ID and definition page.
    pub fn source_occurrences(&self) -> &[NativeRelationalSourceObservation] {
        &self.occurrences
    }

    /// Actual source occurrence and column number for each direct projection.
    pub fn projected_native_bindings(&self) -> &[Option<NativeRelationalProjectionBinding>] {
        &self.bindings
    }

    /// Allocated native catalog query identity.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }

    /// Complete original image length retained by the semantic original.
    pub const fn before_length(&self) -> u64 {
        self.before_length
    }

    /// Encode only this typed relational profile under cumulative caller budgets.
    /// # Errors
    /// Refuses representation, allocation, cancellation and resource exhaustion.
    pub fn encode(
        &self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>, RelationalSelectQueryCreationIntentError> {
        relational_original::encode::<Self>(self.view(), budget, cancelled).map_err(codec_error)
    }

    /// Complete borrowed frame validation precedes owned declaration payload allocation.
    /// # Errors
    /// Refuses wrong family/version/kind/shape, malformed names, allocation and limits.
    pub fn decode(
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, RelationalSelectQueryCreationIntentError> {
        relational_original::decode(bytes, budget, cancelled).map_err(codec_error)
    }

    /// Verify the complete retained BEFORE before any native reconstruction.
    /// # Errors
    /// Refuses changed length/digest, cancellation and caller resource failures.
    pub fn verify_before(
        &self,
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), RelationalSelectQueryCreationIntentError> {
        check(budget, cancelled)?;
        if bytes.len() as u64 != self.before_length
            || binding::digest_retained(bytes, budget, cancelled)? != self.before_binding
        {
            return Err(RelationalSelectQueryCreationIntentError::BeforeMismatch);
        }
        Ok(())
    }

    #[cfg(feature = "ace16-create")]
    fn capture(
        parts: NativeRelationalSelectQueryCreationParts,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(NativeQueryCreationEffect, Self), RelationalSelectQueryCreationIntentError> {
        check(budget, cancelled)?;
        let (definition, effect, source) = parts.into_parts();
        if !effect.is_relational_select() {
            return Err(RelationalSelectQueryCreationIntentError::IdentityMismatch);
        }

        let before_length = effect.before_bytes().len() as u64;
        let native_id = effect.native_query_id();
        let before_binding = binding::digest_retained(effect.before_bytes(), budget, cancelled)?;
        let result = Self {
            declaration: definition.into_declaration(),
            occurrences: source.occurrences,
            bindings: source.projections,
            native_id,
            before_length,
            before_binding,
        };
        relational_original::validate::<Self>(&result.view(), budget, cancelled)
            .map_err(codec_error)?;
        Ok((effect, result))
    }

    #[cfg(feature = "ace16-create")]
    fn reconstruct(
        self,
        image: NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(NativeQueryCreationEffect, Self), RelationalSelectQueryCreationIntentError> {
        self.verify_before(image.as_bytes(), budget, cancelled)?;
        let Self {
            declaration,
            occurrences,
            bindings,
            native_id,
            before_length,
            before_binding,
        } = self;
        let definition = RelationalSelectQueryCreationDefinition::from_declaration(
            declaration,
            budget,
            cancelled,
        )?;
        let (definition, effect, actual_source) =
            NativeRelationalSelectQueryCreationParts::prepare(
                image, definition, budget, cancelled,
            )?
            .into_parts();
        budget.charge(
            Resource::Steps,
            occurrences.len().max(actual_source.occurrences.len()) as u64,
        )?;
        budget.charge(
            Resource::Steps,
            bindings.len().max(actual_source.projections.len()) as u64,
        )?;
        if effect.native_query_id() != native_id
            || actual_source.occurrences.as_slice() != occurrences.as_slice()
            || actual_source.projections.as_slice() != bindings.as_slice()
        {
            return Err(RelationalSelectQueryCreationIntentError::IdentityMismatch);
        }

        check(budget, cancelled)?;
        Ok((
            effect,
            Self {
                declaration: definition.into_declaration(),
                occurrences: actual_source.occurrences,
                bindings: actual_source.projections,
                native_id,
                before_length,
                before_binding,
            },
        ))
    }
}

impl Original for NativeRelationalSelectQueryCreationIntent {
    const MAGIC: &'static [u8; 8] = b"TCQC0006";
    const PREFIX: &'static [u8; 4] = b"TCQC";
    const PROFILE: u16 = 6;

    fn admits_query_id(id: i32) -> bool {
        (i32::MIN + 1..0).contains(&id)
    }

    fn view(&self) -> View<'_> {
        View {
            declaration: &self.declaration,
            occurrences: &self.occurrences,
            bindings: &self.bindings,
            native_id: self.native_id,
            before_length: self.before_length,
            before_binding: &self.before_binding,
        }
    }

    fn from_data(data: Data) -> Self {
        Self {
            declaration: data.declaration,
            occurrences: data.occurrences,
            bindings: data.bindings,
            native_id: data.native_id,
            before_length: data.before_length,
            before_binding: data.before_binding,
        }
    }
}

fn codec_error(error: relational_original::Error) -> RelationalSelectQueryCreationIntentError {
    match error {
        relational_original::Error::Inspect(error) => {
            RelationalSelectQueryCreationIntentError::Inspect(error)
        }
        relational_original::Error::Binding(error) => {
            RelationalSelectQueryCreationIntentError::Binding(error)
        }
        relational_original::Error::InvalidRecord => {
            RelationalSelectQueryCreationIntentError::InvalidRecord
        }
        relational_original::Error::UnsupportedVersion => {
            RelationalSelectQueryCreationIntentError::UnsupportedVersion
        }
    }
}

#[cfg(all(test, feature = "ace16-create"))]
mod tests;

#[cfg(test)]
mod original_tests;
