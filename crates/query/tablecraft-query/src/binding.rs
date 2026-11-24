use crate::profile::{
    MAX_BIND_NODES, MAX_PARAMETERS, MAX_RUNTIME_READ_DEPTH, SOURCE_SCHEMA_POLICY,
};
use crate::{
    OutputType, QueryError, Source,
    plan::{PreparedBody, Slot},
};
use tablecraft_db::RecordsetSchema;
use tablecraft_expressions::functions::dates::parsing::ReferenceYear;
use tablecraft_sql::query::{
    Crosstab, InsertSource, Parameter as SqlParameter, Query, ReadQuery, Statement,
};

mod aliases;
mod arrays;
mod calls;
mod cashflows;
mod crosstab;
mod date_intervals;
mod declarations;
mod depth;
pub use depth::BindingDepth;
mod distinctrow;
mod domain;
pub(crate) use domain::{DomainContext, bind_domain};
mod deleting;
pub use deleting::joined::validate_joined_delete_read_syntax;
pub(crate) use deleting::joined::{admit as admit_joined_delete, bind as bind_joined_delete};
pub(crate) use deleting::read_source::bind as bind_read_source_delete;
pub(crate) use deleting::{BoundDelete, bind_delete};
mod editing;
pub(crate) use editing::joined::bind_joined_update;
pub use editing::joined::{JoinedUpdateTarget, resolve_joined_update_target};
pub(crate) use editing::read_source::{ReadSourceUpdateTarget, bind as bind_read_source_update};
pub(crate) use mutation_relation::{JoinedTargetSource, columns_match as mutation_columns_match};
mod expression;
mod expression_identity;
mod external;
mod grouping;
pub(crate) use editing::{BoundUpdate, bind_batch_update, bind_update};
mod inserting;
mod literals;
mod multivalue;
mod mutation;
pub(crate) mod mutation_parameters;
pub(crate) use inserting::{BoundInsertValues, ValuesSource, bind_insert_values};
mod mutation_reads;
pub use mutation_reads::syntax::validate_update_read_syntax;
mod mutation_relation;
pub(crate) mod mutation_scalar;
mod named;
mod parameter_discovery;
mod parameters;
pub use parameter_discovery::{
    DiscoveredParameter, ParameterDiscoveryMode, ParameterOrigin, PreparedParameterQuery,
    parameter_discovery_mode, prepare_with_parameter_discovery,
};
pub(crate) use parameters::{Parameter, bind_declared_parameters};
pub use parameters::{
    ParameterDeclarationFamily, ParameterType, ResolvedParameterDeclaration,
    resolve_parameter_declaration, resolve_parameter_type,
};
mod projection;
mod recordsets;
mod relation;
mod result_types;
mod retrieval;
mod source_schema;
#[cfg(test)]
mod test_support;
mod text_policy;

/// Caller-issued lexical and structural settings for metadata-only retrieval preparation.
/// No clock, locale discovery or row scan supplies these settings.
#[derive(Clone, Copy, Default)]
pub struct PreparationOptions {
    /// Capture a validated structural depth for this plan and runtime domain preparation.
    pub binding_depth: BindingDepth,
    /// Capture the explicit engineering decimal integer-literal typing policy.
    /// Staged execution pairs this with declaration-sensitive arithmetic;
    /// already prepared literal carriers cannot be changed during execution.
    pub declared_arithmetic: bool,
    /// Explicit lexical default for SQL date tokens that omit their year.
    /// Resolved dates are captured in the plan; execution cannot replace them.
    pub reference_year: Option<ReferenceYear>,
}

/// Prepared retrieval with resolved slots and captured lexical constants.
/// Binding invokes no row-scan callback. Plans omit Debug/Serde to avoid leaking
/// query and identifier payloads.
pub struct PreparedQuery {
    pub(crate) binding_depth: BindingDepth,
    pub(crate) body: PreparedBody,
    pub(crate) parameters: Vec<Parameter>,
    pub(crate) external_sources: Vec<crate::external_sources::ExternalBinding>,
}

pub(super) struct Binder<'a> {
    inherited_read_depth: usize,
    pending_named_depth: usize,
    next_relation_occurrence: usize,
    binding_depth: BindingDepth,
    aliases: aliases::ProjectionAliases,
    budget: Option<&'a mut tablecraft_core::limits::ResourceBudget>,
    cancelled: Option<&'a dyn Fn() -> bool>,
    source: &'a dyn Source,
    external_sources: Vec<crate::external_sources::ExternalBinding>,
    external_providers: Vec<&'a dyn Source>,
    materialized: &'a [crate::discovery::Materialized<'a>],
    discover: bool,
    reference_year: Option<ReferenceYear>,
    declared_arithmetic: bool,
    pending_schema: Option<crate::named_identity::NamedIdentity>,
    parameters: Vec<Parameter>,
    parameter_scope: Vec<usize>,
    // Named sources and scalar calls remain unavailable to UPDATE binding.
    retrieval: bool,
    mutation_scalar: bool,
    implicit_parameter_start: Option<usize>,
    collection_criteria: bool,
    active_queries: Vec<crate::named_identity::NamedIdentity>,
    owner: crate::external_sources::SourceNamespace,
    nodes: usize,
    policy_visits: usize,
    bytes: usize,
}

impl Binder<'_> {
    fn work(&mut self) -> Result<(), QueryError> {
        if self.cancelled.is_some_and(|cancel| cancel()) {
            return Err(QueryError::Cancelled);
        }
        if let Some(budget) = &mut self.budget {
            budget.charge(tablecraft_core::limits::Resource::Steps, 1)?;
        }
        Ok(())
    }

    fn tick(&mut self, depth: usize) -> Result<(), QueryError> {
        self.work()?;
        self.nodes += 1;
        let active_depth = self
            .inherited_read_depth
            .checked_add(self.pending_named_depth)
            .and_then(|pending| pending.checked_add(depth))
            .ok_or(QueryError::StructureLimit)?;
        if depth > self.binding_depth.get()
            || self.nodes > MAX_BIND_NODES
            || active_depth > MAX_RUNTIME_READ_DEPTH
        {
            return Err(QueryError::StructureLimit);
        }
        self.charge(std::mem::size_of::<crate::plan::Expr>())
    }

    fn collection_occurrence(&mut self) -> Result<usize, QueryError> {
        self.work()?;
        let occurrence = self.next_relation_occurrence;
        self.next_relation_occurrence = occurrence
            .checked_add(1)
            .ok_or(QueryError::StructureLimit)?;
        Ok(occurrence)
    }

    fn charge(&mut self, bytes: usize) -> Result<(), QueryError> {
        if self.cancelled.is_some_and(|cancel| cancel()) {
            return Err(QueryError::Cancelled);
        }
        if let Some(budget) = &mut self.budget {
            budget.charge(tablecraft_core::limits::Resource::Bytes, bytes as u64)?;
        }
        self.bytes = self
            .bytes
            .checked_add(bytes)
            .ok_or(QueryError::StructureLimit)?;
        Ok(())
    }
}
/// Bind a retrieval query, resolving names and rejecting unsupported forms before
/// scanning. ASCII-insensitive identifiers are the initial explicit profile.
pub fn prepare(query: &Query, source: &dyn Source) -> Result<PreparedQuery, QueryError> {
    prepare_with_options(query, source, PreparationOptions::default())
}

/// Bind without scanning, capturing explicitly supplied date-token defaults.
/// Executing the prepared plan with another reference year affects runtime Text
/// conversions only; its already resolved SQL date tokens remain unchanged.
pub fn prepare_with_options(
    query: &Query,
    source: &dyn Source,
    options: PreparationOptions,
) -> Result<PreparedQuery, QueryError> {
    let stage = StageOptions {
        preparation: options,
        ..Default::default()
    };
    match prepare_stage(query, source, &[], None, None, stage)? {
        Ok(plan) => Ok(plan),
        Err(_) => Err(QueryError::Unsupported),
    }
}

pub(crate) type Preparation = Result<PreparedQuery, crate::named_identity::SchemaRequest>;

#[derive(Clone, Copy, Default)]
pub(crate) struct StageOptions<'a> {
    pub inherited_read_depth: usize,
    pub owner: crate::external_sources::SourceNamespace,
    pub external_sources: &'a [crate::external_sources::ExternalBinding],
    pub preparation: PreparationOptions,
    pub discover: bool,
    pub parameterless: bool,
    pub implicit_parameters: bool,
}

pub(crate) fn prepare_stage<'a>(
    query: &Query,
    source: &'a dyn Source,
    materialized: &'a [crate::discovery::Materialized<'a>],
    budget: Option<&'a mut tablecraft_core::limits::ResourceBudget>,
    cancelled: Option<&'a dyn Fn() -> bool>,
    options: StageOptions,
) -> Result<Preparation, QueryError> {
    let body = match &query.statement {
        Statement::Read(read) => BorrowedBody::Read(read),
        Statement::Crosstab(crosstab) => BorrowedBody::Crosstab(crosstab),
        _ => return Err(QueryError::Unsupported),
    };
    prepare_body(
        &query.parameters,
        body,
        source,
        materialized,
        budget,
        cancelled,
        options,
    )
}

pub(crate) fn prepare_insert_stage<'a>(
    query: &Query,
    source: &'a dyn Source,
    materialized: &'a [crate::discovery::Materialized<'a>],
    budget: Option<&'a mut tablecraft_core::limits::ResourceBudget>,
    cancelled: Option<&'a dyn Fn() -> bool>,
    options: StageOptions,
) -> Result<Preparation, QueryError> {
    let Statement::Insert(insert) = &query.statement else {
        return Err(QueryError::Unsupported);
    };
    let InsertSource::Query(read) = &insert.source else {
        return Err(QueryError::Unsupported);
    };
    if insert.external.is_some() {
        return Err(QueryError::Unsupported);
    }
    prepare_body(
        &query.parameters,
        BorrowedBody::Read(read),
        source,
        materialized,
        budget,
        cancelled,
        options,
    )
}

enum BorrowedBody<'a> {
    Read(&'a ReadQuery),
    Crosstab(&'a Crosstab),
}

fn prepare_body<'a>(
    parameters: &[SqlParameter],
    body: BorrowedBody<'_>,
    source: &'a dyn Source,
    materialized: &'a [crate::discovery::Materialized<'a>],
    budget: Option<&'a mut tablecraft_core::limits::ResourceBudget>,
    cancelled: Option<&'a dyn Fn() -> bool>,
    options: StageOptions,
) -> Result<Preparation, QueryError> {
    let _span = tracing::debug_span!("query.bind").entered();
    if parameters.len() > MAX_PARAMETERS {
        return Err(QueryError::StructureLimit);
    }
    let mut binder = Binder {
        inherited_read_depth: options.inherited_read_depth,
        pending_named_depth: 0,
        next_relation_occurrence: 0,
        binding_depth: options.preparation.binding_depth,
        aliases: Default::default(),
        budget,
        cancelled,
        source,
        external_sources: Vec::new(),
        external_providers: Vec::new(),
        materialized,
        discover: options.discover,
        reference_year: options.preparation.reference_year,
        declared_arithmetic: options.preparation.declared_arithmetic,
        pending_schema: None,
        parameters: Vec::new(),
        parameter_scope: Vec::new(),
        retrieval: true,
        mutation_scalar: false,
        implicit_parameter_start: None,
        collection_criteria: false,
        active_queries: Vec::new(),
        owner: options.owner,
        nodes: 0,
        policy_visits: 0,
        bytes: 0,
    };
    let result = (|| {
        binder.seed_external_sources(options.external_sources)?;
        binder.parameters = binder.bind_parameters(parameters)?;
        binder.parameter_scope = binder.scope_indices(binder.parameters.len())?;
        if options.implicit_parameters {
            binder.implicit_parameter_start = Some(binder.parameters.len());
        }
        let body = match body {
            BorrowedBody::Read(read) => {
                let mut read = binder.read(read, &[], 1)?;
                projection::prune(&mut read, &mut binder)?;
                PreparedBody::Read(read)
            }
            BorrowedBody::Crosstab(cross) => PreparedBody::Crosstab(binder.crosstab(cross)?),
        };
        Ok(body)
    })();
    let reject_parameters = options.parameterless && !binder.parameters.is_empty();
    match result {
        Ok(_) if reject_parameters => Err(QueryError::Parameter),
        Err(QueryError::Unsupported) if reject_parameters && binder.pending_schema.is_some() => {
            Err(QueryError::Parameter)
        }
        Ok(body) => Ok(Ok(PreparedQuery {
            binding_depth: options.preparation.binding_depth,
            body,
            parameters: binder.parameters,
            external_sources: binder.external_sources,
        })),
        Err(QueryError::Unsupported) if binder.pending_schema.is_some() => {
            Ok(Err(crate::named_identity::SchemaRequest {
                identity: binder
                    .pending_schema
                    .take()
                    .ok_or(QueryError::Unsupported)?,
                external_sources: binder.external_sources,
            }))
        }
        Err(error) => Err(error),
    }
}

fn resolve(
    field: &tablecraft_sql::select::FieldReference,
    slots: &[Slot],
) -> Result<Option<usize>, QueryError> {
    let mut found = None;
    let mut index = 0;
    for slot in slots {
        if slot.member.is_none()
            && SOURCE_SCHEMA_POLICY
                .names
                .equals(&slot.name, field.name.as_str())
            && field.qualifier.as_ref().is_none_or(|q| {
                slot.qualifier
                    .as_deref()
                    .is_some_and(|s| SOURCE_SCHEMA_POLICY.names.equals(s, q.as_str()))
            })
        {
            if found.is_some() {
                return Err(QueryError::AmbiguousName);
            }
            found = Some((index, slot.available));
        }
        index += usize::from(slot.available);
    }
    match found {
        Some((_, false)) => Err(QueryError::Unsupported),
        Some((index, true)) => Ok(Some(index)),
        None => Ok(None),
    }
}

impl PreparedQuery {
    /// Captured structural depth; execution cannot reinterpret this plan's limit.
    pub const fn binding_depth(&self) -> BindingDepth {
        self.binding_depth
    }

    /// Captured output names for an ordinary read plan, without executing it.
    /// Top-level crosstabs return None because headings can require execution.
    /// Names preserve aliases and possible duplicates, as ordinary results do.
    pub fn output_names(&self) -> Option<&[String]> {
        match &self.body {
            PreparedBody::Read(read) => Some(&read.names),
            PreparedBody::Crosstab(_) => None,
        }
    }

    /// Conservative output carrier/constraint/nullability metadata, established
    /// without scanning records. Dynamic crosstabs have no static output width.
    /// Describes both materialized and declared runtime arithmetic: differing
    /// successful carriers remain Dynamic. Completed results instead describe
    /// their selected execution profile. No source records establish these types.
    /// Dynamic entries do not assert a carrier or storage representation.
    pub fn output_types(&self) -> Option<&[OutputType]> {
        match &self.body {
            PreparedBody::Read(read) => Some(&read.output_types),
            PreparedBody::Crosstab(cross) => cross.output_types.as_deref(),
        }
    }

    /// Captured child schema and kind for a structured stored output. Scalar,
    /// list and dynamic crosstab outputs return None without scanning rows.
    pub fn recordset_schema(&self, index: usize) -> Option<&RecordsetSchema> {
        match &self.body {
            PreparedBody::Read(read) => read
                .recordset_schemas
                .binary_search_by_key(&index, |output| output.index)
                .ok()
                .map(|position| read.recordset_schemas[position].schema()),
            PreparedBody::Crosstab(_) => None,
        }
    }

    /// Static output text-policy provenance, without reading records or choosing
    /// comparers. Dynamic crosstabs return None because their width is unknown.
    /// Fixed schemas return one entry per output, including default provenance for
    /// non-Text outputs. This is not full result-type inference or native precedence.
    pub fn output_text_policies(&self) -> Option<&[crate::source::TextPolicy]> {
        match &self.body {
            PreparedBody::Read(read) => Some(&read.text_policies),
            PreparedBody::Crosstab(cross) => cross.text_policies.as_deref(),
        }
    }
}

#[cfg(test)]
mod budget_tests;
