//! Actual named binding with a scan-forbidden, metadata-only source.
use super::{NamedQuerySchema, StaticQuerySchema, describe_named_query};
use crate::{OutputType, QueryError, Source, SourceFailure};
use std::cell::Cell;
use tablecraft_core::{
    limits::{LimitError, Resource, ResourceBudget},
    values::Value,
};
use tablecraft_schema::{Column, ScalarType};
use tablecraft_sql::{parse_query, query::Query};

struct Definitions {
    queries: Vec<(String, Query)>,
    columns: Vec<Column>,
    data_lookups: Cell<usize>,
    failure: Option<QueryError>,
}

impl Definitions {
    fn new(definitions: &[(&str, &str)]) -> Self {
        Self {
            queries: definitions
                .iter()
                .map(|(name, sql)| {
                    (
                        (*name).into(),
                        parse_query(sql, Default::default()).unwrap().into_query(),
                    )
                })
                .collect(),
            columns: vec![
                Column::new("Id".into(), ScalarType::Int32, false).unwrap(),
                Column::new("Value".into(), ScalarType::Int32, true).unwrap(),
            ],
            data_lookups: Cell::new(0),
            failure: None,
        }
    }

    fn describe(&self, name: &str) -> Result<NamedQuerySchema, QueryError> {
        describe_named_query(name, self, Default::default(), &mut budget(), &|| false)
    }
}

impl Source for Definitions {
    fn query(&self, name: &str) -> Result<Option<&Query>, QueryError> {
        if name.eq_ignore_ascii_case("Data") {
            self.data_lookups.set(self.data_lookups.get() + 1);
            if let Some(error) = self.failure {
                return Err(error);
            }
        }
        Ok(self
            .queries
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, query)| query))
    }

    fn columns(&self, table: &str) -> Result<&[Column], QueryError> {
        if table.eq_ignore_ascii_case("Data") {
            Ok(&self.columns)
        } else {
            Err(QueryError::UnknownName)
        }
    }

    fn scan(
        &self,
        _: &str,
        _: &mut dyn FnMut(&[Value]) -> Result<(), QueryError>,
    ) -> Result<(), QueryError> {
        panic!("static schema must never scan a named query or source")
    }
}

fn budget() -> ResourceBudget {
    ResourceBudget::new(4_000_000, 0, 100_000)
}

fn static_schema(result: Result<NamedQuerySchema, QueryError>) -> StaticQuerySchema {
    match result.unwrap() {
        NamedQuerySchema::Static(schema) => schema,
        NamedQuerySchema::NeedsSchemaDiscovery => panic!("expected static metadata"),
    }
}

#[test]
fn actual_named_select_union_and_fixed_crosstab_keep_ordered_static_outputs_without_scans() {
    let source = Definitions::new(&[
        ("Base", "SELECT [Id] AS [SavedId], [Value] FROM [Data]"),
        (
            "Outer",
            "SELECT [SavedId] AS [Renamed], [Value], NULL AS [Missing] FROM [Base]",
        ),
        (
            "Combined",
            "SELECT [Id] AS [First] FROM [Data] UNION ALL SELECT [Value] FROM [Data]",
        ),
        (
            "Pivot",
            "TRANSFORM Count(*) SELECT [Id] FROM [Data] GROUP BY [Id] PIVOT [Value] IN (2,1)",
        ),
    ]);
    let schema = static_schema(source.describe("oUtEr"));
    assert_eq!(schema.names(), ["Renamed", "Value", "Missing"]);
    assert!(
        matches!(schema.types()[0], OutputType::Scalar { data_type, nullable: false } if data_type.scalar_type() == ScalarType::Int32)
    );
    assert_eq!(schema.types()[2], OutputType::Null);
    let (names, types) = schema.into_parts();
    assert_eq!(names, ["Renamed", "Value", "Missing"]);
    assert_eq!(types.len(), 3);

    let union = static_schema(source.describe("Combined"));
    assert_eq!(union.names(), ["First"]);
    assert_eq!(union.types().len(), 1);
    let pivot = static_schema(source.describe("Pivot"));
    assert_eq!(pivot.names(), ["Id", "2", "1"]);
    assert_eq!(pivot.types().len(), 3);
    assert!(source.data_lookups.get() > 0);
}

#[test]
fn duplicate_aliases_are_preserved_in_metadata_for_the_consumer_to_validate() {
    let source = Definitions::new(&[(
        "Duplicate",
        "SELECT [Id] AS [Same], [Value] AS [Same] FROM [Data]",
    )]);
    let schema = static_schema(source.describe("Duplicate"));
    assert_eq!(schema.names(), ["Same", "Same"]);
    assert_eq!(schema.types().len(), 2);
}

#[test]
fn dynamic_root_and_transitive_schema_needs_are_reported_without_discovery() {
    let source = Definitions::new(&[
        (
            "Dynamic",
            "TRANSFORM Count(*) SELECT [Id] FROM [Data] GROUP BY [Id] PIVOT [Value]",
        ),
        ("Outer", "SELECT * FROM [Dynamic]"),
    ]);
    for name in ["Dynamic", "Outer"] {
        assert!(matches!(
            source.describe(name),
            Ok(NamedQuerySchema::NeedsSchemaDiscovery)
        ));
    }
}

#[test]
fn declared_transitive_and_dynamic_parameters_refuse_without_sampling_or_prompts() {
    let source = Definitions::new(&[
        ("Direct", "PARAMETERS P LONG; SELECT P AS [Answer]"),
        ("Outer", "SELECT * FROM Direct"),
        (
            "Dynamic",
            "PARAMETERS P LONG; TRANSFORM Count(*) SELECT [Id] FROM [Data] WHERE [Id]=P GROUP BY [Id] PIVOT [Value]",
        ),
    ]);
    for name in ["Direct", "Outer", "Dynamic"] {
        assert!(matches!(source.describe(name), Err(QueryError::Parameter)));
    }
}

#[test]
fn dependency_cycles_unknown_sources_actions_and_unbound_external_tokens_stay_typed() {
    let source = Definitions::new(&[
        ("CycleA", "SELECT * FROM [CycleB]"),
        ("CycleB", "SELECT * FROM [CycleA]"),
        ("Unknown", "SELECT * FROM [Absent]"),
        ("Action", "DELETE FROM [Data]"),
        ("External", "SELECT * FROM [Data] IN 'never-open.accdb'"),
    ]);
    assert!(matches!(
        source.describe("CycleA"),
        Err(QueryError::DependencyCycle)
    ));
    assert!(matches!(
        source.describe("Unknown"),
        Err(QueryError::UnknownName)
    ));
    assert!(matches!(
        source.describe("Action"),
        Err(QueryError::Unsupported)
    ));
    assert!(matches!(
        source.describe("External"),
        Err(QueryError::Unsupported)
    ));
}

#[test]
fn collected_parameters_do_not_replace_operational_metadata_failures() {
    for error in [
        QueryError::Cancelled,
        QueryError::Limit(LimitError {
            resource: Resource::Steps,
            remaining: 0,
        }),
        QueryError::SourceFailure(SourceFailure::InvalidData),
        QueryError::SourceFailure(SourceFailure::Busy),
        QueryError::Allocation,
        QueryError::SchemaChanged,
        QueryError::UnknownName,
    ] {
        let mut source = Definitions::new(&[(
            "Parameterized",
            "PARAMETERS P LONG; SELECT [Id] FROM [Data] WHERE [Id]=P",
        )]);
        source.failure = Some(error);
        assert!(matches!(source.describe("Parameterized"), Err(actual) if actual == error));
        assert_eq!(source.data_lookups.get(), 1);
    }
}

#[test]
fn caller_cancellation_and_independent_work_allocation_pools_fail_before_metadata() {
    let source = Definitions::new(&[("Base", "SELECT [Id] FROM [Data]")]);
    assert!(matches!(
        describe_named_query("Base", &source, Default::default(), &mut budget(), &|| true),
        Err(QueryError::Cancelled)
    ));
    for mut pool in [
        ResourceBudget::new(0, 0, 100_000),
        ResourceBudget::new(4_000_000, 0, 0),
    ] {
        assert!(matches!(
            describe_named_query("Base", &source, Default::default(), &mut pool, &|| false),
            Err(QueryError::Limit(_))
        ));
    }
    assert_eq!(source.data_lookups.get(), 0);
}
