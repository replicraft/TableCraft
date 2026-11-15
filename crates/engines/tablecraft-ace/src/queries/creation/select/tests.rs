//! Actual candidate construction compared with complete independent native images.
mod boundaries;
mod memo;
mod parameters;

use crate::{
    LocalSelectField, NativeImage, NativeQueryStorageChange, NativeSelectQueryCreationCandidate,
    QueryAttribute, QueryCreationError, SelectQueryCreationDefinition as Definition,
    SelectQueryDistinct as Distinct, SelectQueryParameter as Parameter,
    SelectQueryParameterType as ParameterType, SelectQueryPredicate as Predicate,
    SelectQueryProjection as Projection, SelectQuerySort as Sort, SelectQuerySource as Source,
    SelectQuerySpec as Spec, SelectQueryTop as Top, read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, select as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(54000),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn plain<'a>(projections: &'a [Projection<'a>]) -> Spec<'a> {
    Spec {
        source: Source {
            table: "Items",
            alias: None,
        },
        predicate: Predicate {
            distinct: Distinct::All,
            top: None,
        },
        parameters: &[],
        projections,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
    }
}

fn request<'a>(projections: &'a [raw::Projection<'a>]) -> raw::Request<'a> {
    raw::Request {
        destination: "Created",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: date(),
    }
}

fn field<'a>(name: &'a str, qualifier: Option<&'a str>, alias: Option<&'a str>) -> Projection<'a> {
    Projection::Field(LocalSelectField {
        name,
        qualifier,
        alias,
    })
}

fn check(
    source: &raw::Source,
    expected: raw::Request<'_>,
    spec: Spec<'_>,
    numbers: &[Option<u16>],
) -> NativeSelectQueryCreationCandidate {
    let definition = Definition::capture(
        expected.destination,
        spec,
        expected.captured_at,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = image(&source.before)
        .prepare_select_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.before_bytes(), source.before);
    assert_eq!(candidate.candidate_bytes(), source.expected);
    assert_eq!(candidate.native_query_id(), source.native_query_id);
    assert_eq!(candidate.source_native_id(), source.source_native_id);
    assert_eq!(
        candidate.source_definition_page(),
        source.source_definition_page
    );
    assert_eq!(candidate.projected_native_numbers(), numbers);

    let saved = read_saved_query_definition(
        &mut Cursor::new(candidate.candidate_bytes()),
        CatalogScope::new(54001),
        expected.destination,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().native_id(), source.native_query_id);
    assert_eq!(saved.origin().type_code(), 5);
    assert_eq!(saved.origin().flags(), 0);
    let expected_count = 5
        + expected.parameters.len()
        + expected.projections.len()
        + expected.group_by.len()
        + expected.order_by.len()
        + usize::from(expected.selection.is_some())
        + usize::from(expected.having.is_some());
    assert_eq!(saved.rows().len(), expected_count);
    let mut previous = [0_u32; 256];
    for row in saved.rows() {
        let code = row.attribute().unwrap().code();
        previous[usize::from(code)] += 1;
        let order = previous[usize::from(code)].to_be_bytes();
        assert_eq!(row.native_object_id(), source.native_query_id);
        assert_eq!(row.order(), Some(order.as_slice()));
    }
    let flags = saved
        .rows()
        .iter()
        .find(|row| row.attribute() == Some(QueryAttribute::Flags))
        .unwrap();
    assert_eq!(flags.flag(), Some(expected.flags));
    assert_eq!(flags.name1(), expected.top);
    assert_eq!(flags.expression(), None);
    assert_eq!(flags.name2(), None);
    assert_eq!(flags.extra(), None);
    candidate
}

#[test]
fn combined_parameters_group_having_and_sorts_keep_exact_rows_without_source_value_inference() {
    let parameters = [
        Parameter {
            name: "Floor",
            data_type: ParameterType::Int32,
        },
        Parameter {
            name: "P!Q",
            data_type: ParameterType::Text { length: Some(7) },
        },
    ];
    let raw_parameters = [
        raw::Parameter {
            name: "Floor",
            native_type: 4,
            length: None,
        },
        raw::Parameter {
            name: "[P!Q]",
            native_type: 10,
            length: Some(7),
        },
    ];
    let projections = [
        Projection::Expression {
            expression: "([p].[Id] Mod 2)",
            alias: Some("Bucket"),
        },
        Projection::Expression {
            expression: "Sum([p].[Score])",
            alias: Some("Total"),
        },
    ];
    let raw_projections = [
        raw::Projection {
            expression: "([p].[Id] Mod 2)",
            alias: Some("Bucket"),
        },
        raw::Projection {
            expression: "Sum([p].[Score])",
            alias: Some("Total"),
        },
    ];
    let sorts = [
        Sort {
            expression: "[Total]",
            descending: true,
        },
        Sort {
            expression: "[Bucket]",
            descending: false,
        },
    ];
    let raw_sorts = [
        raw::Sort {
            expression: "[Total]",
            direction: Some("D"),
        },
        raw::Sort {
            expression: "[Bucket]",
            direction: None,
        },
    ];
    for case in [Case::Ordinary, Case::Empty, Case::Nullable] {
        let mut expected = request(&raw_projections);
        expected.source_alias = Some("p");
        expected.parameters = &raw_parameters;
        expected.flags = 50;
        expected.top = Some("25");
        expected.selection = Some("[p].[Score] >= [Floor]");
        expected.group_by = &["([p].[Id] Mod 2)"];
        expected.having = Some("Sum([p].[Score]) > 0");
        expected.order_by = &raw_sorts;
        let source = raw::source(case, expected);

        let mut spec = plain(&projections);
        spec.source.alias = Some("p");
        spec.parameters = &parameters;
        spec.predicate = Predicate {
            distinct: Distinct::Distinct,
            top: Some(Top {
                count: 25,
                percent: true,
            }),
        };
        spec.selection = Some("[p].[Score] >= [Floor]");
        spec.group_by = &["([p].[Id] Mod 2)"];
        spec.having = Some("Sum([p].[Score]) > 0");
        spec.order_by = &sorts;
        check(&source, expected, spec, &[None, None]);
    }
}

#[test]
fn mixed_wildcards_repeated_fields_and_inert_late_error_text_keep_position_and_aliases() {
    let projections = [
        Projection::Wildcard { qualifier: None },
        field("Id", Some("p"), Some("First")),
        Projection::Expression {
            expression: "10 / ([p].[Id] - 2)",
            alias: Some("Later"),
        },
        Projection::Wildcard {
            qualifier: Some("P"),
        },
        field("Id", None, Some("Again")),
    ];
    let raw_projections = [
        raw::Projection {
            expression: "*",
            alias: None,
        },
        raw::Projection {
            expression: "[p].[Id]",
            alias: Some("First"),
        },
        raw::Projection {
            expression: "10 / ([p].[Id] - 2)",
            alias: Some("Later"),
        },
        raw::Projection {
            expression: "[P].*",
            alias: None,
        },
        raw::Projection {
            expression: "[Id]",
            alias: Some("Again"),
        },
    ];
    let mut expected = request(&raw_projections);
    expected.source_alias = Some("p");
    expected.flags = 24;
    expected.top = Some("4294967295");
    let source = raw::source(Case::Ordinary, expected);
    let mut spec = plain(&projections);
    spec.source.alias = Some("p");
    spec.predicate = Predicate {
        distinct: Distinct::DistinctRow,
        top: Some(Top {
            count: u32::MAX,
            percent: false,
        }),
    };
    let candidate = check(
        &source,
        expected,
        spec,
        &[None, Some(0), None, None, Some(0)],
    );
    let saved = read_saved_query_definition(
        &mut Cursor::new(candidate.candidate_bytes()),
        CatalogScope::new(54002),
        "Created",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let columns = saved
        .rows()
        .iter()
        .filter(|row| row.attribute() == Some(QueryAttribute::Column))
        .collect::<Vec<_>>();
    assert_eq!(columns.len(), 5);
    for (actual, expected) in columns.iter().zip(&raw_projections) {
        assert_eq!(actual.expression(), Some(expected.expression));
        assert_eq!(actual.name1(), expected.alias);
    }
    // Id=2 is physically present: successful metadata construction cannot have
    // evaluated the deliberately failing projection on the source records.
    assert_eq!(candidate.candidate_bytes(), source.expected);
}

#[test]
fn protected_generated_and_required_companion_schemas_survive_rich_metadata_and_real_initialization()
 {
    let projections = [
        Projection::Wildcard {
            qualifier: Some("Items"),
        },
        Projection::Expression {
            expression: "1 / 0",
            alias: Some("Not evaluated"),
        },
    ];
    let raw_projections = [
        raw::Projection {
            expression: "[Items].*",
            alias: None,
        },
        raw::Projection {
            expression: "1 / 0",
            alias: Some("Not evaluated"),
        },
    ];
    for case in [
        Case::GeneratedPrimary,
        Case::RequiredText,
        Case::MissingStorage,
    ] {
        let expected = request(&raw_projections);
        let source = raw::source(case, expected);
        let candidate = check(&source, expected, plain(&projections), &[None, None]);
        if matches!(case, Case::MissingStorage) {
            assert!(matches!(
                candidate.storage_change(),
                NativeQueryStorageChange::Initialized { .. }
            ));
        } else {
            assert_eq!(
                candidate.storage_change(),
                NativeQueryStorageChange::Existing
            );
        }
    }
}
