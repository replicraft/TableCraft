//! Distinct all-body replacement capability for selected local relation definitions.
pub(crate) mod effect;
pub(crate) mod source;
use crate::{
    NativeImage, QueryDefinitionReplacementDefinition, QueryDefinitionReplacementError,
    QueryRelationalReplacementBody, RelationalSelectQuerySpec, header::check,
    queries::creation::relational_select::definition::capture_declaration,
};
pub use source::NativeQueryRelationalReplacementSources;
use source::SourceFacts;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

/// Complete proposed body for a separately qualified selected-relational target.
pub struct QueryRelationalReplacementDefinition {
    body: QueryRelationalReplacementBody,
}

impl QueryRelationalReplacementDefinition {
    /// Move actual captured Constant/SELECT/UPDATE/DELETE data into this profile.
    /// This moves declaration data only; no old candidate, source certificate or
    /// native effect is accepted or promoted. Selected source admission is fresh.
    pub fn from_ordinary(definition: QueryDefinitionReplacementDefinition) -> Self {
        Self {
            body: QueryRelationalReplacementBody::Ordinary(definition.into_body()),
        }
    }

    /// Capture exact relational SELECT data without creating or executing a query.
    ///
    /// # Errors
    /// Refuses names, source labels, invalid topology/clauses, count overflow,
    /// allocation, cancellation or caller resources. Source admission is separate.
    pub fn capture_relational_select(
        name: &str,
        spec: RelationalSelectQuerySpec<'_>,
        captured_update: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        Ok(Self {
            body: QueryRelationalReplacementBody::RelationalSelect(capture_declaration(
                name,
                spec,
                captured_update,
                budget,
                cancelled,
            )?),
        })
    }

    pub(crate) fn into_body(self) -> QueryRelationalReplacementBody {
        self.body
    }

    pub(crate) fn from_body(
        body: QueryRelationalReplacementBody,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        match body {
            QueryRelationalReplacementBody::Ordinary(body) => {
                QueryDefinitionReplacementDefinition::from_body(body, budget, cancelled)
                    .map(Self::from_ordinary)
            }
            QueryRelationalReplacementBody::RelationalSelect(declaration) => {
                crate::queries::relational_select::validation::validate(
                    &declaration,
                    budget,
                    cancelled,
                )
                .map_err(|error| match error {
                    crate::queries::select::validation::Error::Inspect(error) => {
                        QueryDefinitionReplacementError::Inspect(error)
                    }
                    crate::queries::select::validation::Error::Invalid => {
                        QueryDefinitionReplacementError::Definition
                    }
                })?;
                Ok(Self {
                    body: QueryRelationalReplacementBody::RelationalSelect(declaration),
                })
            }
        }
    }

    /// Actual shared ordinary or distinct relational declaration data.
    pub fn body(&self) -> &QueryRelationalReplacementBody {
        &self.body
    }

    /// Exact existing query selector.
    pub fn name(&self) -> &str {
        self.body.name()
    }

    /// Exact caller-captured DateUpdate.
    pub const fn captured_update(&self) -> LegacyDateTime {
        self.body.captured_update()
    }
}

/// Independently proved complete image pair; no original, plan or execution cap.
pub struct NativeQueryRelationalReplacementCandidate {
    before: NativeImage,
    after: NativeImage,
    definition: QueryRelationalReplacementDefinition,
    native_id: i32,
    source: SourceFacts,
}

impl NativeImage {
    /// Observe a selected local joined/ordinary definition without acquiring a plan.
    /// Known bystander expressions/provider tokens remain inert preserved data.
    ///
    /// # Errors
    /// Refuses unrecognized selected metadata, programs, storage, cancellation,
    /// allocation or resources. No proposed SQL is parsed, bound or executed.
    pub fn inspect_query_relational_replacement_source(
        &self,
        name: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<i32, QueryDefinitionReplacementError> {
        self.require_retained_capture()?;
        crate::table::mutation::query_creation::replacement::relational::inspect(
            self, name, budget, cancelled,
        )
        .map_err(QueryDefinitionReplacementError::from)
    }

    /// Replace a selected local definition with any actual captured body family.
    /// This profile includes retained joined SELECT targets while old profiles stay
    /// closed. Every actual proposed source is checked, including absent sources.
    /// DateCreate and the complete raw/Memo complement are independently proved.
    ///
    /// # Errors
    /// Refuses selected/source metadata, programs, failed complete-image proof,
    /// allocation, cancellation or cumulative caller resource exhaustion.
    pub fn prepare_query_relational_replacement(
        self,
        definition: QueryRelationalReplacementDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeQueryRelationalReplacementCandidate, QueryDefinitionReplacementError> {
        let _span = tracing::debug_span!("native.query_relational_replacement.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built = crate::table::mutation::query_creation::replacement::relational::build(
            &self,
            &definition,
            budget,
            cancelled,
        )?;
        Ok(NativeQueryRelationalReplacementCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            source: built.source,
        })
    }
}

impl NativeQueryRelationalReplacementCandidate {
    /// Complete original image with the retained selected identity.
    pub fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    /// Complete independently proved result image.
    pub fn after_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    /// Exact captured proposed body data.
    pub fn definition(&self) -> &QueryRelationalReplacementDefinition {
        &self.definition
    }

    /// Unchanged actual native query catalog identity.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }

    /// Actual source-free/single/relational observations, never fabricated identity.
    pub fn source_observations(&self) -> NativeQueryRelationalReplacementSources<'_> {
        self.source.borrowed()
    }
}

#[cfg(test)]
mod tests;
