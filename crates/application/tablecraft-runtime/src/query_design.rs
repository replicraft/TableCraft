//! Explicit metadata-only orchestration of the headless query-design owner.
use crate::{
    Error, QueryRunOptions, Response, SavedQueryTarget,
    controls::{SCOPE, budget, check},
    display::Presentation,
    document::Document,
    saved::{copy_target, require_identity, require_object, require_revision},
};
use tablecraft_access::NativeSource;
use tablecraft_ace::NativeReadSource;
use tablecraft_builders::query::{
    self, BuiltQueryDesign, DesignFieldMetadata, DesignTableMetadata, MAX_DESIGN_SOURCES,
    QueryDesignDraft, QueryDesignError,
};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_query::{
    NamedQuerySchema, OutputType, PreparationOptions, QueryError, describe_named_query,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueryDesignTarget {
    pub document_revision: u64,
}

/// Explicit object selection for inert query-design source metadata.
#[derive(Debug, PartialEq, Eq)]
pub enum QueryDesignSource {
    /// An ordinary physical table name under the selected document revision.
    TableName(String),
    /// A real saved-query identity issued by the selected document.
    SavedQuery(crate::SavedQueryTarget),
}

/// Permanent shape limitations, separate from operational metadata failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum QueryDesignSourceUnavailable {
    /// Existing native or relational metadata cannot supply this design source.
    #[error("query-design source metadata is unsupported")]
    Unsupported,
    /// Direct or transitive parameter declarations require a separate workflow.
    #[error("parameterized queries are unavailable as design sources")]
    Parameters,
    /// Output headings require execution-phase discovery, which Add never runs.
    #[error("query-design source requires execution-phase schema discovery")]
    NeedsSchemaDiscovery,
}

/// Actual source metadata or an identity-bound shape refusal; no execution cap.
#[derive(Debug, PartialEq, Eq)]
pub enum QueryDesignSourceAvailability {
    /// Complete ordered fields established without scanning user records.
    Available(DesignTableMetadata),
    /// Verified selected object cannot provide static design metadata.
    Unavailable(QueryDesignSourceUnavailable),
}

impl Document {
    pub(crate) fn describe_query_design(
        &mut self,
        target: &QueryDesignTarget,
        selected: &QueryDesignSource,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        check(cancelled)?;
        if target.document_revision != self.revision {
            return Err(Error::StaleDocument);
        }
        if let QueryDesignSource::SavedQuery(saved) = selected {
            require_revision(self, saved, cancelled)?;
        }

        let source =
            NativeSource::new(&mut self.source, SCOPE, budget(), cancelled)?.with_collections();
        let mut output = Presentation::new(cancelled);
        let mut query_budget = QueryRunOptions::default().query().budget();
        let availability = match selected {
            QueryDesignSource::TableName(name) => QueryDesignSourceAvailability::Available(
                table_metadata(&source, name, &mut output, cancelled)?,
            ),
            QueryDesignSource::SavedQuery(saved) => query_metadata(
                &source,
                &saved.name,
                Some(saved),
                &mut query_budget,
                &mut output,
                cancelled,
            )?,
        };
        let selected = copy_source(selected, &mut output)?;
        check(cancelled)?;
        Ok(Response::QueryDesignSource {
            target: *target,
            source: selected,
            availability,
        })
    }

    fn design_metadata(
        &mut self,
        draft: &QueryDesignDraft,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<DesignTableMetadata>, Error> {
        if draft.sources.len() > MAX_DESIGN_SOURCES {
            return Err(QueryDesignError::Limit.into());
        }
        query::draft_text_bytes(draft)?;

        // One source owns one native pool and its actual query/schema caches
        // for the complete metadata operation, including shared dependencies.
        let source =
            NativeSource::new(&mut self.source, SCOPE, budget(), cancelled)?.with_collections();
        let mut query_budget = QueryRunOptions::default().query().budget();
        let mut output = Presentation::new(cancelled);
        output.allocation(draft.sources.len(), size_of::<DesignTableMetadata>())?;
        let mut tables: Vec<DesignTableMetadata> = Vec::new();
        tables.try_reserve_exact(draft.sources.len())?;
        for selected in &draft.sources {
            check(cancelled)?;
            if tables
                .iter()
                .any(|table| table.table.eq_ignore_ascii_case(&selected.table))
            {
                continue;
            }
            let metadata = if source.named_query_identity(&selected.table)?.is_some() {
                match query_metadata(
                    &source,
                    &selected.table,
                    None,
                    &mut query_budget,
                    &mut output,
                    cancelled,
                )? {
                    QueryDesignSourceAvailability::Available(metadata) => metadata,
                    QueryDesignSourceAvailability::Unavailable(reason) => return Err(reason.into()),
                }
            } else {
                table_metadata(&source, &selected.table, &mut output, cancelled)?
            };
            tables.push(metadata);
        }
        Ok(tables)
    }

    pub(crate) fn build_query_design(
        &mut self,
        target: &QueryDesignTarget,
        draft: &QueryDesignDraft,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        check(cancelled)?;
        if target.document_revision != self.revision {
            return Err(Error::StaleDocument);
        }
        let metadata = self.design_metadata(draft, cancelled)?;
        let built = query::build(draft, &metadata)?;
        check(cancelled)?;
        Ok(design_response(target, built, metadata))
    }

    pub(crate) fn import_query_design(
        &mut self,
        target: &QueryDesignTarget,
        sql: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        check(cancelled)?;
        if target.document_revision != self.revision {
            return Err(Error::StaleDocument);
        }
        // Refuse unsupported SQL before inspecting any native source metadata.
        let draft = query::import_unbound(sql)?;
        let metadata = self.design_metadata(&draft, cancelled)?;
        let built = query::import(sql, &metadata)?;
        check(cancelled)?;
        Ok(design_response(target, built, metadata))
    }
}

fn table_metadata<R: NativeReadSource>(
    source: &NativeSource<'_, R>,
    name: &str,
    output: &mut Presentation<'_>,
    cancelled: &dyn Fn() -> bool,
) -> Result<DesignTableMetadata, Error> {
    let schema = source.native_table_schema(name)?;
    output.allocation(schema.columns().len(), size_of::<DesignFieldMetadata>())?;
    let mut fields = Vec::new();
    fields.try_reserve_exact(schema.columns().len())?;
    for field in schema.columns() {
        check(cancelled)?;
        fields.push(DesignFieldMetadata {
            name: output.text(field.name())?,
            scalar_type: if field.complex_type_id().is_some() {
                None
            } else {
                field.scalar_type()
            },
        });
    }
    let metadata = DesignTableMetadata {
        table: output.text(schema.name())?,
        fields,
    };
    query::validate_metadata(std::slice::from_ref(&metadata))?;
    Ok(metadata)
}

fn query_metadata<R: NativeReadSource>(
    source: &NativeSource<'_, R>,
    name: &str,
    selected: Option<&SavedQueryTarget>,
    query_budget: &mut ResourceBudget,
    output: &mut Presentation<'_>,
    cancelled: &dyn Fn() -> bool,
) -> Result<QueryDesignSourceAvailability, Error> {
    let Some((object_id, canonical_name)) = source.named_query_identity(name)? else {
        return Err(Error::StaleSavedQuery);
    };
    if let Some(selected) = selected {
        // The actual catalog identity is verified even when reconstruction
        // subsequently refuses the selected query as a design source.
        require_identity(object_id, canonical_name, selected, output)?;
    }
    let saved = match source.named_query_metadata(canonical_name) {
        Ok(Some(saved)) => saved,
        Ok(None) => return Err(Error::StaleSavedQuery),
        Err(error) => return query_unavailable(error),
    };
    if let Some(selected) = selected {
        require_object(saved, selected, output)?;
    }

    let described = match describe_named_query(
        canonical_name,
        source,
        PreparationOptions::default(),
        query_budget,
        cancelled,
    ) {
        Ok(NamedQuerySchema::Static(schema)) => schema,
        Ok(NamedQuerySchema::NeedsSchemaDiscovery) => {
            return Ok(QueryDesignSourceAvailability::Unavailable(
                QueryDesignSourceUnavailable::NeedsSchemaDiscovery,
            ));
        }
        Err(error) => return query_unavailable(error),
    };
    let (names, types) = described.into_parts();
    if names.len() != types.len() {
        return Err(QueryError::Width.into());
    }
    output.allocation(names.len(), size_of::<DesignFieldMetadata>())?;
    let mut fields = Vec::new();
    fields.try_reserve_exact(names.len())?;
    for (mut name, kind) in names.into_iter().zip(types) {
        fields.push(DesignFieldMetadata {
            name: output.take_text(&mut name)?,
            scalar_type: match kind {
                OutputType::Scalar { data_type, .. } => Some(data_type.scalar_type()),
                OutputType::Null
                | OutputType::Dynamic
                | OutputType::Multivalue { .. }
                | OutputType::Recordset { .. } => None,
            },
        });
    }
    let metadata = DesignTableMetadata {
        table: output.text(canonical_name)?,
        fields,
    };
    match query::validate_metadata(std::slice::from_ref(&metadata)) {
        Ok(()) => Ok(QueryDesignSourceAvailability::Available(metadata)),
        Err(QueryDesignError::InvalidReference) => Ok(QueryDesignSourceAvailability::Unavailable(
            QueryDesignSourceUnavailable::Unsupported,
        )),
        Err(error) => Err(error.into()),
    }
}

fn query_unavailable(error: QueryError) -> Result<QueryDesignSourceAvailability, Error> {
    let reason = match error {
        QueryError::Parameter => QueryDesignSourceUnavailable::Parameters,
        QueryError::Unsupported
        | QueryError::UnknownName
        | QueryError::AmbiguousName
        | QueryError::DependencyCycle
        | QueryError::CollationConflict
        | QueryError::ArithmeticDeclaration
        | QueryError::Grouping
        | QueryError::Width => QueryDesignSourceUnavailable::Unsupported,
        // I/O, corruption, busy, cancellation, allocation, source revision and
        // caller limits are operational failures, never cached shape refusals.
        error => return Err(error.into()),
    };
    Ok(QueryDesignSourceAvailability::Unavailable(reason))
}

fn copy_source(
    source: &QueryDesignSource,
    output: &mut Presentation<'_>,
) -> Result<QueryDesignSource, Error> {
    Ok(match source {
        QueryDesignSource::TableName(name) => QueryDesignSource::TableName(output.text(name)?),
        QueryDesignSource::SavedQuery(saved) => {
            QueryDesignSource::SavedQuery(copy_target(saved, output)?)
        }
    })
}

fn design_response(
    target: &QueryDesignTarget,
    built: BuiltQueryDesign,
    metadata: Vec<DesignTableMetadata>,
) -> Response {
    Response::QueryDesignBuilt {
        target: *target,
        built,
        metadata,
    }
}
