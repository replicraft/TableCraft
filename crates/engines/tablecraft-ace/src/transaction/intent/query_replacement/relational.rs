//! TCQR4 semantic original retains the complete typed proposed body and existing identity.
#[cfg(feature = "ace16-create")]
mod planning;
mod recovery;
#[cfg(test)]
mod tests;

use super::{NativeIntentError, binding};
use crate::QueryRelationalReplacementBody;
use crate::transaction::intent::relational_replacement_original::{
    self as codec, Data, SourceData, View,
};
use crate::{InspectError, NativeRecoveryQualificationError, header::check};
#[cfg(feature = "ace16-create")]
use crate::{
    NativeImage, QueryDefinitionReplacementError, QueryRelationalReplacementDefinition,
    queries::replacement::{
        definition::effect::Effect,
        relational::{effect::Parts, source::SourceFacts},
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
pub use planning::RecoverableNativeQueryRelationalReplacementPlan;

/// Data decoding or complete fresh native reconstruction was refused.
#[derive(Debug, Error)]
pub enum QueryRelationalReplacementIntentError {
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
    #[error("invalid native relational query replacement original")]
    InvalidRecord,
    /// Recognized replacement family with another version.
    #[error("native relational query replacement original version is unsupported")]
    UnsupportedVersion,
    /// Native definition replacement support is unavailable in this build.
    #[error("native relational query replacement reconstruction is unavailable")]
    UnsupportedSource,
    /// Complete original image differs from the captured binding.
    #[error("native relational query replacement original image differs")]
    BeforeMismatch,
    /// Fresh construction selected a different query or source identity.
    #[error("native relational query replacement identity differs")]
    IdentityMismatch,
}

impl From<LimitError> for QueryRelationalReplacementIntentError {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

/// Closed TCQR0004 data, never native planning or arbitrary-row authority.
pub struct NativeQueryRelationalReplacementIntent {
    body: QueryRelationalReplacementBody,
    source: SourceData,
    native_id: i32,
    before_length: u64,
    before_binding: [u8; binding::DIGEST_BYTES],
}

impl NativeQueryRelationalReplacementIntent {
    /// Wire total is checked u32; callers still pay actual decoding/encoding work.
    pub const MAX_ENCODED_BYTES: usize = u32::MAX as usize;

    /// Complete inert proposed declaration, independent of construction authority.
    pub fn body(&self) -> &QueryRelationalReplacementBody {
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

    /// Retained native catalog query identity.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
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
    ) -> Result<Vec<u8>, QueryRelationalReplacementIntentError> {
        codec::encode(self.view(), budget, cancelled).map_err(codec_error)
    }

    /// Complete borrowed frame validation precedes all owned name/list allocation.
    /// # Errors
    /// Refuses wrong family/version/kind/shape, malformed names, allocation and limits.
    pub fn decode(
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryRelationalReplacementIntentError> {
        codec::decode(bytes, budget, cancelled)
            .map(Self::from_data)
            .map_err(codec_error)
    }

    /// Verify the complete retained BEFORE before any native reconstruction.
    /// # Errors
    /// Refuses changed length/digest, cancellation and caller resource failures.
    pub fn verify_before(
        &self,
        bytes: &[u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), QueryRelationalReplacementIntentError> {
        check(budget, cancelled)?;
        if bytes.len() as u64 != self.before_length
            || binding::digest_retained(bytes, budget, cancelled)? != self.before_binding
        {
            return Err(QueryRelationalReplacementIntentError::BeforeMismatch);
        }
        Ok(())
    }

    #[cfg(feature = "ace16-create")]
    fn capture(
        parts: Parts,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(Effect, Self), QueryRelationalReplacementIntentError> {
        check(budget, cancelled)?;
        let (definition, effect, source) = parts.into_parts();
        let before_length = effect.before_bytes().len() as u64;
        let native_id = effect.native_query_id();
        let before_binding = binding::digest_retained(effect.before_bytes(), budget, cancelled)?;
        let source = source_data(source);
        let result = Self {
            body: definition.into_body(),
            source,
            native_id,
            before_length,
            before_binding,
        };
        codec::validate(&result.view(), budget, cancelled).map_err(codec_error)?;
        Ok((effect, result))
    }

    #[cfg(feature = "ace16-create")]
    fn reconstruct(
        self,
        image: NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(Effect, Self), QueryRelationalReplacementIntentError> {
        self.verify_before(image.as_bytes(), budget, cancelled)?;
        let Self {
            body,
            source,
            native_id,
            before_length,
            before_binding,
        } = self;
        let definition = QueryRelationalReplacementDefinition::from_body(body, budget, cancelled)?;
        let parts = Parts::prepare(image, definition, budget, cancelled)?;
        let (definition, effect, actual_source) = parts.into_parts();
        let actual_source = source_data(actual_source);
        if effect.native_query_id() != native_id
            || !equal_sources(&source, &actual_source, budget, cancelled)?
        {
            return Err(QueryRelationalReplacementIntentError::IdentityMismatch);
        }
        check(budget, cancelled)?;
        Ok((
            effect,
            Self {
                body: definition.into_body(),
                source: actual_source,
                native_id,
                before_length,
                before_binding,
            },
        ))
    }

    fn view(&self) -> View<'_> {
        View {
            body: &self.body,
            source: self.source.borrowed(),
            native_id: self.native_id,
            before_length: self.before_length,
            before_binding: &self.before_binding,
        }
    }

    fn from_data(data: Data) -> Self {
        Self {
            body: data.body,
            source: data.source,
            native_id: data.native_id,
            before_length: data.before_length,
            before_binding: data.before_binding,
        }
    }
}

#[cfg(feature = "ace16-create")]
fn source_data(source: SourceFacts) -> SourceData {
    match source {
        SourceFacts::SourceFree => SourceData::SourceFree,
        SourceFacts::Single(source) => SourceData::Single {
            native_id: source.native_id,
            definition_page: source.definition,
            numbers: source.numbers,
        },
        SourceFacts::Relational(source) => SourceData::Relational {
            occurrences: source.occurrences,
            bindings: source.projections,
        },
    }
}

#[cfg(feature = "ace16-create")]
fn equal_sources(
    expected: &SourceData,
    actual: &SourceData,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, QueryRelationalReplacementIntentError> {
    check(budget, cancelled)?;
    Ok(match (expected, actual) {
        (SourceData::SourceFree, SourceData::SourceFree) => true,
        (
            SourceData::Single {
                native_id: left_id,
                definition_page: left_page,
                numbers: left,
            },
            SourceData::Single {
                native_id: right_id,
                definition_page: right_page,
                numbers: right,
            },
        ) => {
            budget.charge(Resource::Steps, left.len().max(right.len()) as u64)?;
            left_id == right_id && left_page == right_page && left == right
        }
        (
            SourceData::Relational {
                occurrences: left,
                bindings: left_fields,
            },
            SourceData::Relational {
                occurrences: right,
                bindings: right_fields,
            },
        ) => {
            budget.charge(Resource::Steps, left.len().max(right.len()) as u64)?;
            budget.charge(
                Resource::Steps,
                left_fields.len().max(right_fields.len()) as u64,
            )?;
            left == right && left_fields == right_fields
        }
        _ => false,
    })
}

fn codec_error(error: codec::Error) -> QueryRelationalReplacementIntentError {
    match error {
        codec::Error::Inspect(error) => QueryRelationalReplacementIntentError::Inspect(error),
        codec::Error::Binding(error) => QueryRelationalReplacementIntentError::Binding(error),
        codec::Error::InvalidRecord => QueryRelationalReplacementIntentError::InvalidRecord,
        codec::Error::UnsupportedVersion => {
            QueryRelationalReplacementIntentError::UnsupportedVersion
        }
    }
}
