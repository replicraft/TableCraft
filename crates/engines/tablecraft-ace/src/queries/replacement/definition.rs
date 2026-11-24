//! Complete typed definition replacement, distinct from creation and legacy SELECT.
pub(crate) mod effect;
use crate::{
    DeleteQueryCreationDefinition, DeleteQuerySpec, InspectError, NativeConstantQueryDeclaration,
    NativeImage, QueryCreationError, QueryDefinitionReplacementBody, SelectQueryCreationDefinition,
    SelectQuerySpec, UpdateQueryCreationDefinition, UpdateQuerySpec, header::check,
    queries::creation::source_identity::QuerySourceIdentity,
};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};

/// Failure of a source-bound native definition replacement operation.
#[derive(Debug, thiserror::Error)]
pub enum QueryDefinitionReplacementError {
    /// Actual native observation, allocation, cancellation or caller resources failed.
    #[error(transparent)]
    Inspect(#[from] InspectError),
    /// Existing target, preserved source, programs or physical placement is unqualified.
    #[error("native query definition replacement source or placement is unsupported")]
    Source,
    /// The complete typed proposed declaration is invalid.
    #[error("native query definition replacement declaration is invalid")]
    Definition,
    /// Fresh independent role/cell or complete-image preservation failed.
    #[error("native query definition replacement preservation failed")]
    Preservation,
}

impl From<QueryCreationError> for QueryDefinitionReplacementError {
    fn from(error: QueryCreationError) -> Self {
        match error {
            QueryCreationError::Inspect(error) => Self::Inspect(error),
            QueryCreationError::Source => Self::Source,
            QueryCreationError::Definition => Self::Definition,
            QueryCreationError::Preservation => Self::Preservation,
        }
    }
}

/// One paid complete body to replace an independently bound existing QueryDef.
pub struct QueryDefinitionReplacementDefinition {
    body: QueryDefinitionReplacementBody,
}

impl QueryDefinitionReplacementDefinition {
    /// Capture a complete SELECT body for an existing identity.
    ///
    /// # Errors
    /// Refuses invalid inert declaration data, native geometry, cancellation,
    /// allocation and caller limits. Target admission occurs in the image factory.
    pub fn capture_select(
        name: &str,
        spec: SelectQuerySpec<'_>,
        captured_update: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        let body =
            SelectQueryCreationDefinition::capture(name, spec, captured_update, budget, cancelled)?
                .into_declaration();
        Ok(Self {
            body: QueryDefinitionReplacementBody::Select(body),
        })
    }

    /// Capture a complete inert UPDATE body for an existing identity.
    /// Assignment targets and expressions remain SQL-owner syntax, without binding.
    ///
    /// # Errors
    /// Refuses invalid declaration data, native geometry, cancellation,
    /// allocation and caller limits. No row action or creation capability is issued.
    pub fn capture_update(
        name: &str,
        spec: UpdateQuerySpec<'_>,
        captured_update: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        let body =
            UpdateQueryCreationDefinition::capture(name, spec, captured_update, budget, cancelled)?
                .into_declaration();
        Ok(Self {
            body: QueryDefinitionReplacementBody::Update(body),
        })
    }

    /// Capture a genuine source-free signed LONG SELECT without a table identity.
    /// # Errors
    /// Refuses invalid names, allocation, cancellation and caller resources.
    pub fn capture_constant(
        name: &str,
        alias: &str,
        value: i32,
        captured_update: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        let body = NativeConstantQueryDeclaration::capture(
            name,
            alias,
            value,
            captured_update,
            budget,
            cancelled,
        )
        .map_err(validation_error)?;
        Ok(Self {
            body: QueryDefinitionReplacementBody::Constant(body),
        })
    }

    /// Capture inert DELETE data independently of any selected target or execution.
    /// # Errors
    /// Refuses invalid declaration, allocation, cancellation and caller resources.
    pub fn capture_delete(
        name: &str,
        spec: DeleteQuerySpec<'_>,
        captured_update: LegacyDateTime,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        let body =
            DeleteQueryCreationDefinition::capture(name, spec, captured_update, budget, cancelled)?
                .into_declaration();
        Ok(Self {
            body: QueryDefinitionReplacementBody::Delete(body),
        })
    }

    pub(crate) fn into_body(self) -> QueryDefinitionReplacementBody {
        self.body
    }

    pub(crate) fn from_body(
        body: QueryDefinitionReplacementBody,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryDefinitionReplacementError> {
        let result = match &body {
            QueryDefinitionReplacementBody::Constant(value) => value.validate(budget, cancelled),
            QueryDefinitionReplacementBody::Delete(value) => {
                crate::queries::delete::validation::validate(value, budget, cancelled)
            }
            QueryDefinitionReplacementBody::Select(value) => {
                crate::queries::select::validation::validate(value, budget, cancelled)
            }
            QueryDefinitionReplacementBody::Update(value) => {
                crate::queries::update::validation::validate(value, budget, cancelled)
            }
        };
        result.map_err(|error| match error {
            crate::queries::select::validation::Error::Inspect(error) => {
                QueryDefinitionReplacementError::Inspect(error)
            }
            crate::queries::select::validation::Error::Invalid => {
                QueryDefinitionReplacementError::Definition
            }
        })?;
        Ok(Self { body })
    }

    /// Exact owned proposed metadata, never arbitrary native rows or an AFTER image.
    pub fn body(&self) -> &QueryDefinitionReplacementBody {
        &self.body
    }

    /// Existing name; the selected catalog name is preserved literally.
    pub fn name(&self) -> &str {
        self.body.name()
    }

    /// Exact caller-captured DateUpdate value.
    pub const fn captured_update(&self) -> LegacyDateTime {
        self.body.captured_update()
    }
}

/// Source-bound complete replacement image pair, without normal save authority.
pub struct NativeQueryDefinitionReplacementCandidate {
    before: NativeImage,
    after: NativeImage,
    definition: QueryDefinitionReplacementDefinition,
    native_id: i32,
    source: QuerySourceIdentity,
}

impl NativeImage {
    /// Observe the actual existing SELECT/UPDATE target and replacement source.
    /// This metadata fact captures no DATE, effect, declaration or save capability.
    ///
    /// # Errors
    /// Refuses unsupported target/source/storage/program profiles, cancellation
    /// and caller resource exhaustion. Proposed text and fit require fresh proof.
    pub fn inspect_query_definition_replacement_source(
        &self,
        name: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<i32, QueryDefinitionReplacementError> {
        self.require_retained_capture()?;
        crate::table::mutation::query_creation::replacement::definition::inspect_source(
            self, name, budget, cancelled,
        )
        .map_err(QueryDefinitionReplacementError::from)
    }

    /// Replace a complete SELECT or UPDATE body at the same native identity.
    /// The qualified source uses direct unindexed system DATA. DateCreate, name,
    /// properties and every unrelated byte remain literal; DateUpdate and the
    /// exact proposed body family are independently proved.
    ///
    /// # Errors
    /// Refuses unknown/foreign targets, unsupported native source/programs,
    /// insufficient actual page fit, cancellation, resources and failed proof.
    pub fn prepare_query_definition_replacement(
        self,
        definition: QueryDefinitionReplacementDefinition,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeQueryDefinitionReplacementCandidate, QueryDefinitionReplacementError> {
        let _span = tracing::debug_span!("native.query_definition_replacement.prepare").entered();
        check(budget, cancelled)?;
        self.require_retained_capture()?;
        let built = crate::table::mutation::query_creation::replacement::definition::build(
            &self,
            &definition,
            budget,
            cancelled,
        )?;
        Ok(NativeQueryDefinitionReplacementCandidate {
            before: self,
            after: built.after,
            definition,
            native_id: built.native_id,
            source: built.source,
        })
    }
}

impl NativeQueryDefinitionReplacementCandidate {
    /// Complete immutable original image.
    pub fn before_bytes(&self) -> &[u8] {
        self.before.as_bytes()
    }

    /// Complete independently proved replacement image.
    pub fn candidate_bytes(&self) -> &[u8] {
        self.after.as_bytes()
    }

    /// Actual complete submitted definition.
    pub fn definition(&self) -> &QueryDefinitionReplacementDefinition {
        &self.definition
    }

    /// Retained signed native query identity, never a newly allocated ID.
    pub const fn native_query_id(&self) -> i32 {
        self.native_id
    }

    /// Actual selected proposed-body local source identity.
    pub const fn source_native_id(&self) -> i32 {
        self.source.native_id
    }

    /// Actual selected proposed-body source definition page.
    pub const fn source_definition_page(&self) -> u32 {
        self.source.definition
    }

    /// Real SELECT field identities; wildcard/expression entries are absent.
    /// UPDATE has no native projection membership and returns an empty slice.
    pub fn projected_native_numbers(&self) -> &[Option<u16>] {
        &self.source.numbers
    }
}

#[cfg(test)]
mod tests;

fn validation_error(
    error: crate::queries::select::validation::Error,
) -> QueryDefinitionReplacementError {
    match error {
        crate::queries::select::validation::Error::Inspect(error) => {
            QueryDefinitionReplacementError::Inspect(error)
        }
        crate::queries::select::validation::Error::Invalid => {
            QueryDefinitionReplacementError::Definition
        }
    }
}
