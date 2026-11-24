//! TCQR1 semantic original retains existing identity and explicit DateUpdate metadata.
mod definition;
#[cfg(feature = "ace16-create")]
pub use definition::RecoverableNativeQueryDefinitionReplacementPlan;
pub use definition::{
    NativeQueryDefinitionReplacementIntent, QualifiedNativeQueryDefinitionReplacementRecovery,
    QueryDefinitionReplacementIntentError,
};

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
    NativeImage, QueryReplacementError, SelectQueryReplacementDefinition,
    queries::replacement::effect::{
        NativeSelectQueryReplacementEffect, NativeSelectQueryReplacementParts,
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
pub use planning::RecoverableNativeSelectQueryReplacementPlan;
pub use recovery::QualifiedNativeSelectQueryReplacementRecovery;

/// Data decoding or complete fresh native reconstruction was refused.
#[derive(Debug, Error)]
pub enum SelectQueryReplacementIntentError {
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
    Native(#[from] QueryReplacementError),
    /// Malformed family, shape, names, projection kind or identity representation.
    #[error("invalid native SELECT replacement original")]
    InvalidRecord,
    /// Recognized replacement family with another version.
    #[error("native SELECT replacement original version is unsupported")]
    UnsupportedVersion,
    /// Native replacement support is unavailable in this build.
    #[error("native SELECT replacement reconstruction is unavailable")]
    UnsupportedSource,
    /// Complete original image differs from the captured binding.
    #[error("native SELECT replacement original image differs")]
    BeforeMismatch,
    /// Fresh construction selected a different query or source identity.
    #[error("native SELECT replacement identity differs")]
    IdentityMismatch,
}

impl From<LimitError> for SelectQueryReplacementIntentError {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

/// Closed TCQR0001 data, never native planning or arbitrary-row authority.
pub struct NativeSelectQueryReplacementIntent {
    declaration: NativeSelectQueryDeclaration,
    numbers: Vec<Option<u16>>,
    native_id: i32,
    source_id: i32,
    source_definition: u32,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
}

impl NativeSelectQueryReplacementIntent {
    /// Wire total is checked u32; callers still pay actual decoding/encoding work.
    pub const MAX_ENCODED_BYTES: usize = u32::MAX as usize;

    /// Ordered inert SELECT declaration, independent of construction authority.
    pub fn declaration(&self) -> &NativeSelectQueryDeclaration {
        &self.declaration
    }

    /// Existing native query name.
    pub fn name(&self) -> &str {
        self.declaration.name()
    }

    /// Exact caller-captured catalog DateUpdate.
    pub const fn captured_update(&self) -> LegacyDateTime {
        self.declaration.captured_at()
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

    /// Encode only this typed local profile under cumulative caller budgets.
    /// # Errors
    /// Refuses representation, allocation, cancellation and resource exhaustion.
    pub fn encode(
        &self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>, SelectQueryReplacementIntentError> {
        select_original::encode::<Self>(self.view(), budget, cancelled).map_err(codec_error)
    }

    /// Complete borrowed frame validation precedes all owned name/list allocation.
    /// # Errors
    /// Refuses wrong family/version/kind/shape, malformed names, allocation and limits.
    pub fn decode(
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, SelectQueryReplacementIntentError> {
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
    ) -> Result<(), SelectQueryReplacementIntentError> {
        check(budget, cancelled)?;
        if bytes.len() as u64 != self.before_length
            || binding::digest_retained(bytes, budget, cancelled)? != self.before_binding
        {
            return Err(SelectQueryReplacementIntentError::BeforeMismatch);
        }
        Ok(())
    }

    #[cfg(feature = "ace16-create")]
    fn capture(
        parts: NativeSelectQueryReplacementParts,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(NativeSelectQueryReplacementEffect, Self), SelectQueryReplacementIntentError> {
        check(budget, cancelled)?;
        let (definition, effect, source) = parts.into_parts();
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
    ) -> Result<(NativeSelectQueryReplacementEffect, Self), SelectQueryReplacementIntentError> {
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
            SelectQueryReplacementDefinition::from_declaration(declaration, budget, cancelled)?;
        let candidate = image.prepare_select_query_replacement(definition, budget, cancelled)?;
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
            return Err(SelectQueryReplacementIntentError::IdentityMismatch);
        }
        let (definition, effect, source) = candidate.into_replacement_parts().into_parts();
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

impl Original for NativeSelectQueryReplacementIntent {
    const MAGIC: &'static [u8; 8] = b"TCQR0001";
    const PREFIX: &'static [u8; 4] = b"TCQR";
    const PROFILE: u16 = 1;

    fn admits_query_id(_id: i32) -> bool {
        // Existing signed identity is established only by actual native target capture.
        true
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

fn codec_error(error: select_original::Error) -> SelectQueryReplacementIntentError {
    match error {
        select_original::Error::Inspect(error) => SelectQueryReplacementIntentError::Inspect(error),
        select_original::Error::Binding(error) => SelectQueryReplacementIntentError::Binding(error),
        select_original::Error::InvalidRecord => SelectQueryReplacementIntentError::InvalidRecord,
        select_original::Error::UnsupportedVersion => {
            SelectQueryReplacementIntentError::UnsupportedVersion
        }
    }
}

#[cfg(test)]
mod tests;

mod body;
#[cfg(feature = "ace16-create")]
pub use body::RecoverableNativeQueryBodyReplacementPlan;
pub use body::{
    NativeQueryBodyReplacementIntent, QualifiedNativeQueryBodyReplacementRecovery,
    QueryBodyReplacementIntentError,
};

mod relational;
#[cfg(feature = "ace16-create")]
pub use relational::RecoverableNativeQueryRelationalReplacementPlan;
pub use relational::{
    NativeQueryRelationalReplacementIntent, QueryRelationalReplacementIntentError,
};
