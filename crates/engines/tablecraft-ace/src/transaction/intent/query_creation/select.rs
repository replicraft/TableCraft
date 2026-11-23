//! TCQC3 semantic originals retain typed role-scoped declaration metadata and full source.
#[cfg(feature = "ace16-create")]
mod planning;
mod recovery;

use super::{NativeIntentError, binding};
use crate::transaction::intent::select_original::{self, Data, Original, View};
use crate::{
    InspectError, NativeRecoveryQualificationError, NativeSelectQueryDeclaration, header::check,
};
#[cfg(feature = "ace16-create")]
use crate::{
    NativeImage, QueryCreationError, SelectQueryCreationDefinition,
    queries::creation::effect::{NativeQueryCreationEffect, NativeSelectQueryCreationParts},
};
#[cfg(feature = "ace16-create")]
use tablecraft_core::limits::Resource;
use tablecraft_core::{
    limits::{LimitError, ResourceBudget},
    values::LegacyDateTime,
};
use thiserror::Error;

#[cfg(feature = "ace16-create")]
pub use planning::RecoverableNativeSelectQueryCreationPlan;
pub use recovery::QualifiedNativeSelectQueryCreationRecovery;

/// Data decoding or complete fresh native reconstruction was refused.
#[derive(Debug, Error)]
pub enum SelectQueryCreationIntentError {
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

impl From<LimitError> for SelectQueryCreationIntentError {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

/// Closed TCQC0003 data, never native planning or arbitrary-row authority.
pub struct NativeSelectQueryCreationIntent {
    declaration: NativeSelectQueryDeclaration,
    numbers: Vec<Option<u16>>,
    native_id: i32,
    source_id: i32,
    source_definition: u32,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
}

impl NativeSelectQueryCreationIntent {
    /// Wire total is checked u32; callers still pay actual decoding/encoding work.
    pub const MAX_ENCODED_BYTES: usize = u32::MAX as usize;

    /// Ordered inert SELECT declaration, independent of construction authority.
    pub fn declaration(&self) -> &NativeSelectQueryDeclaration {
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

    /// Metadata-bound direct field identities; wildcard/expression entries are absent.
    pub fn projected_native_numbers(&self) -> &[Option<u16>] {
        &self.numbers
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
    ) -> Result<Vec<u8>, SelectQueryCreationIntentError> {
        select_original::encode::<Self>(self.view(), budget, cancelled).map_err(codec_error)
    }

    /// Complete borrowed frame validation precedes all owned name/list allocation.
    /// # Errors
    /// Refuses wrong family/version/kind/shape, malformed names, allocation and limits.
    pub fn decode(
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, SelectQueryCreationIntentError> {
        select_original::decode(bytes, budget, cancelled).map_err(codec_error)
    }

    /// Verify the complete retained BEFORE before any native reconstruction.
    /// # Errors
    /// Refuses changed length/digest, cancellation and caller resource failures.
    pub fn verify_before(
        &self,
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), SelectQueryCreationIntentError> {
        check(budget, cancelled)?;
        if bytes.len() as u64 != self.before_length
            || binding::digest_retained(bytes, budget, cancelled)? != self.before_binding
        {
            return Err(SelectQueryCreationIntentError::BeforeMismatch);
        }
        Ok(())
    }

    #[cfg(feature = "ace16-create")]
    fn capture(
        parts: NativeSelectQueryCreationParts,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(NativeQueryCreationEffect, Self), SelectQueryCreationIntentError> {
        check(budget, cancelled)?;
        let (definition, effect, source) = parts.into_parts();
        if !effect.is_select() {
            return Err(SelectQueryCreationIntentError::IdentityMismatch);
        }

        let before_length = effect.before_bytes().len() as u64;
        let native_id = effect.native_query_id();
        let before_binding = binding::digest_retained(effect.before_bytes(), budget, cancelled)?;
        let result = Self {
            declaration: definition.into_declaration(),
            numbers: source.numbers,
            source_id: source.native_id,
            source_definition: source.definition,
            native_id,
            before_length,
            before_binding,
        };
        select_original::validate::<Self>(&result.view(), budget, cancelled)
            .map_err(codec_error)?;
        Ok((effect, result))
    }

    #[cfg(feature = "ace16-create")]
    fn reconstruct(
        self,
        image: NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(NativeQueryCreationEffect, Self), SelectQueryCreationIntentError> {
        self.verify_before(image.as_bytes(), budget, cancelled)?;
        let Self {
            declaration,
            numbers,
            native_id,
            source_id,
            source_definition,
            before_length,
            before_binding,
        } = self;
        let definition =
            SelectQueryCreationDefinition::from_declaration(declaration, budget, cancelled)?;
        let candidate = image.prepare_select_query_creation(definition, budget, cancelled)?;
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
            return Err(SelectQueryCreationIntentError::IdentityMismatch);
        }
        let (definition, effect, source) = candidate.into_creation_parts().into_parts();
        check(budget, cancelled)?;
        Ok((
            effect,
            Self {
                declaration: definition.into_declaration(),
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

impl Original for NativeSelectQueryCreationIntent {
    const MAGIC: &'static [u8; 8] = b"TCQC0003";
    const PREFIX: &'static [u8; 4] = b"TCQC";
    const PROFILE: u16 = 3;

    fn admits_query_id(id: i32) -> bool {
        (i32::MIN + 1..0).contains(&id)
    }

    fn view(&self) -> View<'_> {
        View {
            declaration: &self.declaration,
            numbers: &self.numbers,
            native_id: self.native_id,
            source_id: self.source_id,
            source_definition: self.source_definition,
            before_length: self.before_length,
            before_binding: &self.before_binding,
        }
    }

    fn from_data(data: Data) -> Self {
        Self {
            declaration: data.declaration,
            numbers: data.numbers,
            native_id: data.native_id,
            source_id: data.source_id,
            source_definition: data.source_definition,
            before_length: data.before_length,
            before_binding: data.before_binding,
        }
    }
}

fn codec_error(error: select_original::Error) -> SelectQueryCreationIntentError {
    match error {
        select_original::Error::Inspect(error) => SelectQueryCreationIntentError::Inspect(error),
        select_original::Error::Binding(error) => SelectQueryCreationIntentError::Binding(error),
        select_original::Error::InvalidRecord => SelectQueryCreationIntentError::InvalidRecord,
        select_original::Error::UnsupportedVersion => {
            SelectQueryCreationIntentError::UnsupportedVersion
        }
    }
}
