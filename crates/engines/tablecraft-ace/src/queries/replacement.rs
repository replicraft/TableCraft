//! Identity-preserving native SELECT replacement; no creation or save authority.
pub(crate) mod body;
pub(crate) mod definition;
pub(crate) mod preservation;
pub(crate) mod relational;
pub use definition::{
    NativeQueryDefinitionReplacementCandidate, QueryDefinitionReplacementDefinition,
    QueryDefinitionReplacementError,
};
pub(crate) mod effect;
use crate::{
    InspectError, NativeImage, NativeSelectQueryDeclaration, QueryCreationError,
    SelectQueryCreationDefinition, SelectQuerySpec,
    header::check,
    queries::{creation::source_identity::QuerySourceIdentity, select::validation},
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use thiserror::Error;

/// Explicit failure of the closed retained SELECT replacement operation.
#[derive(Debug, Error)]
pub enum QueryReplacementError {
    /// Cancellation, resource exhaustion, allocation or native inspection failure.
    #[error(transparent)]
    Inspect(#[from] InspectError),
    /// Native source, target identity, program or physical placement is unqualified.
    #[error("native SELECT replacement source or placement is unsupported")]
    Source,
    /// The submitted one-table declaration is invalid.
    #[error("native SELECT replacement declaration is invalid")]
    Definition,
    /// Independent complete-image or semantic preservation failed.
    #[error("native SELECT replacement preservation failed")]
    Preservation,
}

impl From<QueryCreationError> for QueryReplacementError {
    fn from(error: QueryCreationError) -> Self {
        match error {
            QueryCreationError::Inspect(error) => Self::Inspect(error),
            QueryCreationError::Source => Self::Source,
            QueryCreationError::Definition => Self::Definition,
            QueryCreationError::Preservation => Self::Preservation,
        }
    }
}

/// Typed replacement metadata; the catalog identity is bound by the image factory.
pub struct SelectQueryReplacementDefinition {
    declaration: NativeSelectQueryDeclaration,
}

impl SelectQueryReplacementDefinition {
    /// Capture one local SELECT body and an explicit new DateUpdate value.
    /// This validates inert role payloads without parsing SQL or observing a clock.
    ///
    /// # Errors
    /// Refuses invalid names, prompts, role payloads, cancellation and caller limits.
    pub fn capture(
        query: &str,
        spec: SelectQuerySpec<'_>,
        captured_update: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryReplacementError> {
        // The common declaration capture owns validation and payload allocation;
        // consuming its nominal wrapper grants no native creation authority.
        let declaration = SelectQueryCreationDefinition::capture(
            query,
            spec,
            captured_update,
            budget,
            cancelled,
        )?
        .into_declaration();
        Ok(Self { declaration })
    }

    pub(crate) fn into_declaration(self) -> NativeSelectQueryDeclaration {
        self.declaration
    }

    pub(crate) fn from_declaration(
        declaration: NativeSelectQueryDeclaration,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryReplacementError> {
        validation::validate(&declaration, budget, cancelled).map_err(|error| match error {
            validation::Error::Inspect(error) => QueryReplacementError::Inspect(error),
            validation::Error::Invalid => QueryReplacementError::Definition,
        })?;
        Ok(Self { declaration })
    }

    /// Exact owned role-scoped replacement data.
    pub fn declaration(&self) -> &NativeSelectQueryDeclaration {
        &self.declaration
    }

    /// Existing query name, never a rename or new destination.
    pub fn name(&self) -> &str {
        self.declaration.name()
    }

    /// Explicit captured modification instant; no engine clock is consulted.
    pub const fn captured_update(&self) -> LegacyDateTime {
        self.declaration.captured_at()
    }
}

/// Completely proved immutable replacement image pair, without journal authority.
pub struct NativeSelectQueryReplacementCandidate {
    before: NativeImage,
    after: NativeImage,
    definition: SelectQueryReplacementDefinition,
    native_id: i32,
    source: QuerySourceIdentity,
}

impl NativeImage {
    /// Inspect the existing SELECT target and complete replacement source.
    /// Returns the actual signed native identity as inert eligibility metadata.
    /// This checks the same source and target guards as replacement without
    /// constructing a declaration, observing a clock or capturing an effect.
    /// Future replacement text and page fit still require a fresh full plan.
    ///
    /// # Errors
    /// Refuses incompatible native storage, ownership, programs or target kind,
    /// cancellation and caller resource exhaustion. No save authority is issued.
    pub fn inspect_select_query_replacement_source(
        &self,
        name: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<i32, QueryReplacementError> {
        self.require_retained_capture()?;
        crate::table::mutation::query_creation::replacement::inspect_source(
            self, name, budget, cancelled,
        )
        .map_err(QueryReplacementError::from)
    }

    /// Replace one existing SELECT definition while retaining its native identity.
    /// The current physical qualification requires direct unindexed system DATA.
    /// DateCreate and every catalog byte except DateUpdate remain literal.
    ///
    /// # Errors
    /// Refuses unknown/foreign targets, incompatible source programs or ownership,
    /// unsupported system storage, insufficient page fit and failed fresh proof.
    pub fn prepare_select_query_replacement(
        self,
        definition: SelectQueryReplacementDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeSelectQueryReplacementCandidate, QueryReplacementError> {
        let _span = tracing::debug_span!("native.select_query_replacement.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built = crate::table::mutation::query_creation::replacement::build(
            &self,
            &definition,
            budget,
            cancelled,
        )?;
        Ok(NativeSelectQueryReplacementCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            source: built.source,
        })
    }
}

impl NativeSelectQueryReplacementCandidate {
    /// Complete original immutable native bytes.
    pub fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    /// Complete independently verified replacement native bytes.
    pub fn candidate_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    /// Submitted typed replacement metadata.
    pub fn definition(&self) -> &SelectQueryReplacementDefinition {
        &self.definition
    }

    /// Retained signed native query identity.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }

    /// Actual selected local source identity.
    pub const fn source_native_id(&self) -> i32 {
        self.source.native_id
    }

    /// Actual selected local table definition page.
    pub const fn source_definition_page(&self) -> u32 {
        self.source.definition
    }

    /// Native projection identities; wildcard and expression entries are absent.
    pub fn projected_native_numbers(&self) -> &[Option<u16>] {
        &self.source.numbers
    }
}

#[cfg(test)]
mod tests;
