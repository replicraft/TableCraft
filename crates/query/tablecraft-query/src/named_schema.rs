//! Static output metadata from the actual named-retrieval binder.
use crate::{
    OutputType, PreparationOptions, QueryError, Source,
    binding::{StageOptions, prepare_stage},
    plan::PreparedBody,
    profile::SOURCE_SCHEMA_POLICY,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_sql::{
    ParseErrorKind, ParseLimits,
    query::{Query, ReadBody, ReadQuery, Statement},
    select::Name,
};

/// Ordered output facts established without evaluating or scanning a named query.
/// This does not assert native storage typing or grant execution/edit authority.
pub struct StaticQuerySchema {
    names: Vec<String>,
    types: Vec<OutputType>,
}

impl StaticQuerySchema {
    /// Exact output spelling and order, including possible duplicate names.
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Conservative output facts aligned with names; no records establish them.
    pub fn types(&self) -> &[OutputType] {
        &self.types
    }

    /// Move the actual output owners to a consumer without retaining a plan.
    pub fn into_parts(self) -> (Vec<String>, Vec<OutputType>) {
        (self.names, self.types)
    }
}

/// Metadata-only preparation outcome, without an execution capability.
pub enum NamedQuerySchema {
    /// Complete static ordered output metadata.
    Static(StaticQuerySchema),
    /// A dependency needs execution-phase schema discovery. No discovery ran.
    NeedsSchemaDiscovery,
}

/// Describe an already-authorized named retrieval through its real source namespace.
/// SELECT, UNION and fixed-heading crosstab roots use the existing named binder.
/// Direct/transitive declarations are refused; implicit inputs are not invented.
/// No scan, schema-discovery executor, function callback or provider open runs.
///
/// # Errors
/// Preserves typed metadata, dependency, parameter, allocation, budget and
/// cancellation failures. A source must honor the metadata-only Source contract.
pub fn describe_named_query(
    name: &str,
    source: &dyn Source,
    options: PreparationOptions,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NamedQuerySchema, QueryError> {
    let _span = tracing::debug_span!("query.describe_named_schema").entered();
    if cancelled() {
        return Err(QueryError::Cancelled);
    }
    budget.charge(Resource::Steps, 1)?;
    if name.len() > SOURCE_SCHEMA_POLICY.max_name_bytes {
        return Err(QueryError::StructureLimit);
    }
    budget.charge_allocation(1, size_of::<Query>() as u64 + size_of::<ReadQuery>() as u64)?;
    budget.charge(Resource::Bytes, name.len() as u64)?;
    let name = Name::from_contents(name, ParseLimits::default()).map_err(|error| {
        if error.kind == ParseErrorKind::Limit {
            QueryError::Allocation
        } else {
            QueryError::UnknownName
        }
    })?;
    let query = Query {
        parameters: Vec::new(),
        statement: Statement::Read(Box::new(ReadQuery {
            body: ReadBody::Reference(name),
            order_by: Vec::new(),
            owner_access: false,
        })),
    };
    let preparation = prepare_stage(
        &query,
        source,
        &[],
        Some(budget),
        Some(cancelled),
        StageOptions {
            preparation: options,
            discover: true,
            parameterless: true,
            ..Default::default()
        },
    )?;
    let prepared = match preparation {
        Ok(prepared) => prepared,
        Err(_) => return Ok(NamedQuerySchema::NeedsSchemaDiscovery),
    };
    let PreparedBody::Read(read) = prepared.body else {
        return Err(QueryError::Unsupported);
    };
    Ok(NamedQuerySchema::Static(StaticQuerySchema {
        names: read.names,
        types: read.output_types,
    }))
}

#[cfg(test)]
mod tests;
