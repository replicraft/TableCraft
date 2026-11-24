//! Complete independent images for same-ID SELECT/UPDATE definition replacement.
mod history;
mod refusals;

use crate::{
    NativeImage, NativeQueryDefinitionReplacementCandidate as Candidate, QueryAttribute,
    QueryDefinitionReplacementBody as Body, QueryDefinitionReplacementDefinition as Definition,
    SelectQueryDistinct as Distinct, SelectQueryParameter as Parameter,
    SelectQueryParameterType as ParameterType, SelectQueryPredicate as Predicate,
    SelectQueryProjection as Projection, SelectQuerySort as Sort, SelectQuerySource as Table,
    SelectQuerySpec, SelectQueryTop as Top, UpdateQueryAssignment as Assignment, UpdateQuerySpec,
    read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement::definition as oracle, select as raw_select,
    update as raw_update,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date(days: f64) -> LegacyDateTime {
    LegacyDateTime::from_ole_days(days).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62031),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn select_request<'a>(projections: &'a [raw_select::Projection<'a>]) -> raw_select::Request<'a> {
    raw_select::Request {
        destination: "Target",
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
        captured_at: date(-2.5),
    }
}

fn update_request<'a>(assignments: &'a [raw_update::Assignment<'a>]) -> raw_update::Request<'a> {
    raw_update::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
        captured_at: date(-2.5),
    }
}

fn select_spec<'a>(projections: &'a [Projection<'a>]) -> SelectQuerySpec<'a> {
    SelectQuerySpec {
        source: Table {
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

fn update_spec<'a>(assignments: &'a [Assignment<'a>]) -> UpdateQuerySpec<'a> {
    UpdateQuerySpec {
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
    }
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete image length");
    let first = actual
        .iter()
        .zip(expected)
        .position(|(left, right)| left != right);
    assert!(first.is_none(), "first differing image byte: {first:?}");
}

fn catalog_row(bytes: &[u8], identity: i32) -> usize {
    let base = 4 * 4096;
    let count = usize::from(u16::from_le_bytes(
        bytes[base + 12..base + 14].try_into().unwrap(),
    ));
    (0..count)
        .map(|slot| {
            let at = base + 14 + 2 * slot;
            base + usize::from(u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()))
        })
        .find(|&row| i32::from_le_bytes(bytes[row + 2..row + 6].try_into().unwrap()) == identity)
        .unwrap()
}

fn check(
    before: &[u8],
    expected: &[u8],
    native_id: i32,
    definition: Definition,
    updated: LegacyDateTime,
) -> Candidate {
    let observed = image(before);
    assert_eq!(
        observed
            .inspect_query_definition_replacement_source("Target", &mut budget(), &|| false)
            .unwrap(),
        native_id
    );
    let candidate = observed
        .prepare_query_definition_replacement(definition, &mut budget(), &|| false)
        .unwrap();
    equal_image(candidate.before_bytes(), before);
    equal_image(candidate.candidate_bytes(), expected);
    assert_eq!(candidate.native_query_id(), native_id);
    assert_eq!(candidate.source_native_id(), 7);
    assert_eq!(candidate.source_definition_page(), 7);
    assert_eq!(candidate.definition().name(), "Target");
    assert_eq!(candidate.definition().captured_update(), updated);

    let old_row = catalog_row(before, native_id);
    let new_row = catalog_row(candidate.candidate_bytes(), native_id);
    assert_eq!(old_row, new_row);
    assert_eq!(
        &before[old_row + 12..old_row + 20],
        &date(-2.5).to_bits().to_le_bytes()
    );
    assert_eq!(
        &expected[new_row + 12..new_row + 20],
        &date(-2.5).to_bits().to_le_bytes()
    );
    assert_eq!(
        &expected[new_row + 20..new_row + 28],
        &updated.to_bits().to_le_bytes()
    );
    let fresh = image(candidate.candidate_bytes());
    let saved = read_saved_query_definition(
        &mut fresh.reader(),
        CatalogScope::new(62032),
        "Target",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().native_id(), native_id);
    assert_eq!(saved.origin().type_code(), 5);
    assert_eq!(saved.object().name().as_str(), "Target");
    assert_eq!(
        fresh.catalog().catalog().objects().len(),
        image(before).catalog().catalog().objects().len()
    );
    match candidate.definition().body() {
        Body::Constant(_) | Body::Delete(_) => panic!("old candidate admitted a new body family"),
        Body::Select(_) => {
            assert_eq!(saved.origin().flags(), 0);
            assert_eq!(
                saved
                    .rows()
                    .iter()
                    .find(|row| row.attribute() == Some(QueryAttribute::Type))
                    .unwrap()
                    .flag(),
                Some(1)
            );
        }
        Body::Update(body) => {
            assert_eq!(saved.origin().flags(), 0x30);
            assert!(candidate.projected_native_numbers().is_empty());
            assert_eq!(
                saved
                    .rows()
                    .iter()
                    .find(|row| row.attribute() == Some(QueryAttribute::Type))
                    .unwrap()
                    .flag(),
                Some(4)
            );
            let columns = saved
                .rows()
                .iter()
                .filter(|row| row.attribute() == Some(QueryAttribute::Column))
                .collect::<Vec<_>>();
            assert_eq!(columns.len(), body.assignments().len());
            for (ordinal, (row, assignment)) in columns.iter().zip(body.assignments()).enumerate() {
                assert_eq!(row.flag(), Some(0));
                assert_eq!(row.name1(), None);
                assert_eq!(row.name2(), Some(assignment.target()));
                assert_eq!(row.expression(), Some(assignment.expression()));
                assert_eq!(
                    row.order(),
                    Some(u32::try_from(ordinal + 1).unwrap().to_be_bytes().as_slice())
                );
            }
        }
    }
    candidate
}

#[test]
fn read_update_and_update_read_transitions_preserve_native_identity_and_all_source_cohorts() {
    let old_columns = [raw_select::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let literal_assignments = [
        raw_update::Assignment {
            target: "[src].[Score]",
            expression: "[src].[Score] + [Floor]",
        },
        raw_update::Assignment {
            target: "[Table2].[col1]",
            expression: "NULL",
        },
    ];
    let assignments = [
        Assignment {
            target: "[src].[Score]",
            expression: "[src].[Score] + [Floor]",
        },
        Assignment {
            target: "[Table2].[col1]",
            expression: "NULL",
        },
    ];
    let parameters = [Parameter {
        name: "Floor",
        data_type: ParameterType::Int32,
    }];
    let raw_parameters = [raw_update::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let mut raw_new = update_request(&literal_assignments);
    raw_new.source_alias = Some("src");
    raw_new.parameters = &raw_parameters;
    raw_new.selection = Some("[src].[Id] >= [Floor]");
    let mut typed = update_spec(&assignments);
    typed.source_alias = Some("src");
    typed.parameters = &parameters;
    typed.selection = Some("[src].[Id] >= [Floor]");
    let next_columns = [raw_select::Projection {
        expression: "[Items].*",
        alias: None,
    }];
    let projections = [Projection::Wildcard {
        qualifier: Some("Items"),
    }];
    for case in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::GeneratedPrimary,
        Case::RequiredText,
        Case::MissingStorage,
    ] {
        let source = oracle::source(
            case,
            oracle::Body::Select(select_request(&old_columns)),
            oracle::Body::Update(raw_new),
            date(45000.5),
        );
        let definition =
            Definition::capture_update("Target", typed, date(45000.5), &mut budget(), &|| false)
                .unwrap();
        let candidate = check(
            &source.before,
            &source.expected,
            source.native_query_id,
            definition,
            date(45000.5),
        );
        let expected = oracle::after(
            candidate.candidate_bytes(),
            source.native_query_id,
            oracle::Body::Select(select_request(&next_columns)),
            date(45001.25),
        );
        let definition = Definition::capture_select(
            "Target",
            select_spec(&projections),
            date(45001.25),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let restored = check(
            candidate.candidate_bytes(),
            &expected,
            source.native_query_id,
            definition,
            date(45001.25),
        );
        assert_eq!(restored.projected_native_numbers(), &[None]);
    }
}

#[test]
fn update_read_replaces_every_clause_parameter_and_alias_without_old_assignment_roles() {
    let old_assignments = [raw_update::Assignment {
        target: "[Score]",
        expression: "NULL",
    }];
    let raw_parameters = [raw_select::Parameter {
        name: "Minimum",
        native_type: 4,
        length: None,
    }];
    let columns = [
        raw_select::Projection {
            expression: "[src].*",
            alias: None,
        },
        raw_select::Projection {
            expression: "Sum([src].[Score])",
            alias: Some("Total"),
        },
    ];
    let sorts = [raw_select::Sort {
        expression: "[Total]",
        direction: Some("D"),
    }];
    let mut request = select_request(&columns);
    request.source_alias = Some("src");
    request.flags = 50;
    request.top = Some("25");
    request.parameters = &raw_parameters;
    request.selection = Some("[src].[Score] >= [Minimum]");
    request.group_by = &["[src].[Id]"];
    request.having = Some("Sum([src].[Score]) > 10");
    request.order_by = &sorts;
    let parameters = [Parameter {
        name: "Minimum",
        data_type: ParameterType::Int32,
    }];
    let projections = [
        Projection::Wildcard {
            qualifier: Some("src"),
        },
        Projection::Expression {
            expression: "Sum([src].[Score])",
            alias: Some("Total"),
        },
    ];
    let typed_sorts = [Sort {
        expression: "[Total]",
        descending: true,
    }];
    let mut typed = select_spec(&projections);
    typed.source.alias = Some("src");
    typed.predicate = Predicate {
        distinct: Distinct::Distinct,
        top: Some(Top {
            count: 25,
            percent: true,
        }),
    };
    typed.parameters = &parameters;
    typed.selection = request.selection;
    typed.group_by = request.group_by;
    typed.having = request.having;
    typed.order_by = &typed_sorts;
    let source = oracle::source(
        Case::Ordinary,
        oracle::Body::Update(update_request(&old_assignments)),
        oracle::Body::Select(request),
        date(45002.5),
    );
    let definition =
        Definition::capture_select("Target", typed, date(45002.5), &mut budget(), &|| false)
            .unwrap();
    let candidate = check(
        &source.before,
        &source.expected,
        source.native_query_id,
        definition,
        date(45002.5),
    );
    let saved = read_saved_query_definition(
        &mut Cursor::new(candidate.candidate_bytes()),
        CatalogScope::new(62033),
        "Target",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let columns = saved
        .rows()
        .iter()
        .filter(|row| row.attribute() == Some(QueryAttribute::Column))
        .collect::<Vec<_>>();
    assert_eq!(columns.len(), 2);
    assert_eq!(columns[0].expression(), Some("[src].*"));
    assert_eq!(columns[1].name1(), Some("Total"));
    assert!(columns.iter().all(|row| row.name2().is_none()));
}
