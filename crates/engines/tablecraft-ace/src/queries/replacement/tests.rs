//! Complete independent BEFORE/AFTER images for retained existing-query identity.
mod history;
use crate::{
    LocalSelectField, NativeImage, QueryAttribute, QueryReplacementError,
    SelectQueryDistinct as Distinct, SelectQueryParameter as Parameter,
    SelectQueryParameterType as ParameterType, SelectQueryPredicate as Predicate,
    SelectQueryProjection as Projection, SelectQueryReplacementDefinition as Definition,
    SelectQuerySort as Sort, SelectQuerySource as Table, SelectQuerySpec as Spec,
    SelectQueryTop as Top, read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement as oracle, select as raw,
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
        CatalogScope::new(59000),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn request<'a>(projections: &'a [raw::Projection<'a>]) -> raw::Request<'a> {
    raw::Request {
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

fn spec<'a>(projections: &'a [Projection<'a>]) -> Spec<'a> {
    Spec {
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

fn check(source: oracle::Source, spec: Spec<'_>, updated: LegacyDateTime) {
    let definition =
        Definition::capture("Target", spec, updated, &mut budget(), &|| false).unwrap();
    let candidate = image(&source.before)
        .prepare_select_query_replacement(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.before_bytes(), source.before);
    assert_eq!(candidate.candidate_bytes(), source.expected);
    assert_eq!(candidate.native_query_id(), source.native_query_id);
    assert_eq!(candidate.source_native_id(), 7);
    assert_eq!(candidate.source_definition_page(), 7);
    let fresh = image(candidate.candidate_bytes());
    let saved = read_saved_query_definition(
        &mut fresh.reader(),
        fresh.catalog().catalog().scope(),
        "Target",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().native_id(), source.native_query_id);
    assert_eq!(
        saved
            .rows()
            .iter()
            .filter(|row| row.attribute() == Some(QueryAttribute::Type))
            .count(),
        1
    );
    assert_eq!(
        fresh.catalog().catalog().objects().len(),
        image(&source.before).catalog().catalog().objects().len()
    );
}

#[test]
fn growth_replaces_all_clauses_and_parameters_without_allocating_a_query() {
    let old = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let raw_parameters = [raw::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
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
    let raw_sorts = [raw::Sort {
        expression: "[Total]",
        direction: Some("D"),
    }];
    let mut replacement = request(&raw_projections);
    replacement.source_alias = Some("p");
    replacement.flags = 50;
    replacement.top = Some("25");
    replacement.parameters = &raw_parameters;
    replacement.selection = Some("[p].[Score] >= [Floor]");
    replacement.group_by = &["([p].[Id] Mod 2)"];
    replacement.having = Some("Sum([p].[Score]) > 10");
    replacement.order_by = &raw_sorts;
    let parameters = [Parameter {
        name: "Floor",
        data_type: ParameterType::Int32,
    }];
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
    let sorts = [Sort {
        expression: "[Total]",
        descending: true,
    }];
    let mut declaration = spec(&projections);
    declaration.source.alias = Some("p");
    declaration.predicate = Predicate {
        distinct: Distinct::Distinct,
        top: Some(Top {
            count: 25,
            percent: true,
        }),
    };
    declaration.parameters = &parameters;
    declaration.selection = replacement.selection;
    declaration.group_by = replacement.group_by;
    declaration.having = replacement.having;
    declaration.order_by = &sorts;
    for case in [Case::Ordinary, Case::Empty, Case::Nullable] {
        let source = oracle::source(case, request(&old), replacement, date(45000.125));
        check(source, declaration, date(45000.125));
    }
}

#[test]
fn shrink_removes_old_parameters_groups_sorts_and_preserves_following_query_records() {
    let old_projections = [raw::Projection {
        expression: "Sum([Score])",
        alias: Some("Total"),
    }];
    let old_parameters = [raw::Parameter {
        name: "P",
        native_type: 4,
        length: None,
    }];
    let old_sorts = [raw::Sort {
        expression: "[Total]",
        direction: Some("D"),
    }];
    let mut old = request(&old_projections);
    old.parameters = &old_parameters;
    old.selection = Some("[Score] >= [P]");
    old.group_by = &["[Id]"];
    old.having = Some("Sum([Score]) > 0");
    old.order_by = &old_sorts;
    let raw_new = [raw::Projection {
        expression: "*",
        alias: None,
    }];
    let following = [raw::Projection {
        expression: "[Score]",
        alias: Some("OtherScore"),
    }];
    let mut unrelated = request(&following);
    unrelated.destination = "Following";
    let source = oracle::with_following(
        oracle::source(Case::Ordinary, old, request(&raw_new), date(-1.25)),
        unrelated,
    );
    let projections = [Projection::Wildcard { qualifier: None }];
    check(source, spec(&projections), date(-1.25));
}

#[test]
fn protected_generated_index_and_property_pages_survive_a_definition_change() {
    let old = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let raw_new = [raw::Projection {
        expression: "[Id] + 1",
        alias: Some("NextId"),
    }];
    let projections = [Projection::Expression {
        expression: "[Id] + 1",
        alias: Some("NextId"),
    }];
    for case in [Case::GeneratedPrimary, Case::RequiredText] {
        let source = oracle::source(case, request(&old), request(&raw_new), date(100.75));
        check(source, spec(&projections), date(100.75));
    }
}

#[test]
fn equal_body_changes_only_the_explicit_update_date_and_equal_date_is_exact_noop() {
    let raw_projection = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let projections = [Projection::Expression {
        expression: "[Id]",
        alias: None,
    }];
    for updated in [date(-2.5), date(8.25)] {
        let source = oracle::source(
            Case::Ordinary,
            request(&raw_projection),
            request(&raw_projection),
            updated,
        );
        if updated == date(-2.5) {
            assert_eq!(source.before, source.expected);
        } else {
            let differing = source
                .before
                .iter()
                .zip(&source.expected)
                .filter(|(old, new)| old != new)
                .count();
            assert!(differing > 0 && differing <= 8);
        }
        check(source, spec(&projections), updated);
    }
}

#[test]
fn page_fit_unknown_target_and_cancelled_or_unpaid_requests_publish_no_candidate() {
    let old = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let source = raw::source(Case::Ordinary, request(&old));
    let projections = [Projection::Expression {
        expression: "[Id]",
        alias: None,
    }];
    let definition = Definition::capture(
        "Unknown",
        spec(&projections),
        date(1.0),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(
        image(&source.expected)
            .prepare_select_query_replacement(definition, &mut budget(), &|| false)
            .is_err()
    );
    let definition = Definition::capture(
        "Target",
        spec(&projections),
        date(1.0),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(&source.expected).prepare_select_query_replacement(
            definition,
            &mut budget(),
            &|| true
        ),
        Err(QueryReplacementError::Inspect(_))
    ));
    let definition = Definition::capture(
        "Target",
        spec(&projections),
        date(1.0),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(&source.expected).prepare_select_query_replacement(
            definition,
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        ),
        Err(QueryReplacementError::Inspect(_))
    ));
    // These individually valid short rows exceed the actual single DATA-page
    // record/directory space. Long Memo payloads use their own external storage.
    let projections = [Projection::Expression {
        expression: "[Score] + 1",
        alias: None,
    }; 100];
    let definition = Definition::capture(
        "Target",
        spec(&projections),
        date(1.0),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(
        image(&source.expected)
            .prepare_select_query_replacement(definition, &mut budget(), &|| false)
            .is_err()
    );
}

#[test]
fn direct_fields_keep_real_numbers_spelling_aliases_and_dynamic_wildcard_position() {
    let old = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let raw_new = [
        raw::Projection {
            expression: "[Items].[iD]",
            alias: Some("Key"),
        },
        raw::Projection {
            expression: "[Items].*",
            alias: None,
        },
        raw::Projection {
            expression: "[Score] + 2",
            alias: Some("Added"),
        },
    ];
    let source = oracle::source(
        Case::Ordinary,
        request(&old),
        request(&raw_new),
        date(100.25),
    );
    let projections = [
        Projection::Field(LocalSelectField {
            name: "iD",
            qualifier: Some("Items"),
            alias: Some("Key"),
        }),
        Projection::Wildcard {
            qualifier: Some("Items"),
        },
        Projection::Expression {
            expression: "[Score] + 2",
            alias: Some("Added"),
        },
    ];
    let definition = Definition::capture(
        "target",
        spec(&projections),
        date(100.25),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = image(&source.before)
        .prepare_select_query_replacement(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.native_query_id(), source.native_query_id);
    assert_eq!(candidate.candidate_bytes(), source.expected);
    assert_eq!(candidate.projected_native_numbers(), &[Some(0), None, None]);
}

#[test]
fn replacement_grows_real_chained_expression_storage_without_changing_query_identity() {
    let previous = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let expression = format!("'{}'", "R".repeat(2100));
    let raw_projection = [raw::Projection {
        expression: &expression,
        alias: Some("Long"),
    }];
    let source = oracle::source(
        Case::Ordinary,
        request(&previous),
        request(&raw_projection),
        date(45000.5),
    );
    assert!(source.expected.len() > source.before.len());
    let projections = [Projection::Expression {
        expression: &expression,
        alias: Some("Long"),
    }];
    check(source, spec(&projections), date(45000.5));
}
