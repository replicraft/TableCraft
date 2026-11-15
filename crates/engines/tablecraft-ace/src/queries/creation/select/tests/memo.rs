//! Independent external Expression descriptors, maps and complete native images.
use crate::{
    InspectError, NativeImage, QueryCreationError, SelectQueryCreationDefinition,
    SelectQueryDistinct, SelectQueryParameter, SelectQueryParameterType, SelectQueryPredicate,
    SelectQueryProjection, SelectQuerySource, SelectQuerySpec, read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, memo, select as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(59010),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete native image length");
    let first = actual
        .iter()
        .zip(expected)
        .position(|(left, right)| left != right);
    assert!(
        first.is_none(),
        "complete native image first differing byte: {first:?}"
    );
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

fn definition<'a>(
    name: &str,
    projections: &'a [SelectQueryProjection<'a>],
    parameters: &'a [SelectQueryParameter<'a>],
) -> SelectQueryCreationDefinition {
    SelectQueryCreationDefinition::capture(
        name,
        SelectQuerySpec {
            source: SelectQuerySource {
                table: "Items",
                alias: None,
            },
            predicate: SelectQueryPredicate {
                distinct: SelectQueryDistinct::All,
                top: None,
            },
            parameters,
            projections,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
        },
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

#[test]
fn actual_unicode_prompt_projection_uses_single_lval_and_copy_reuses_owned_candidate_row() {
    let name = "新".repeat(255);
    let quoted = format!("[{name}]");
    let projections = [raw::Projection {
        expression: &quoted,
        alias: Some("Answer"),
    }];
    let parameters = [raw::Parameter {
        name: &name,
        native_type: 4,
        length: None,
    }];
    let mut request = request(&projections);
    request.parameters = &parameters;
    let source = raw::source(Case::Ordinary, request);
    let observed = memo::expressions(&source.expected, source.native_query_id);
    assert_eq!(observed.len(), 1);
    assert_eq!(observed[0].descriptor.len(), 12);
    assert_eq!(observed[0].references, [11 << 8]);
    assert_eq!(
        observed[0].payload,
        quoted
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>()
    );
    assert_eq!(memo::members(&source.expected), (vec![11], vec![11]));
    let native_projections = [SelectQueryProjection::Expression {
        expression: &quoted,
        alias: Some("Answer"),
    }];
    let native_parameters = [SelectQueryParameter {
        name: &name,
        data_type: SelectQueryParameterType::Int32,
    }];
    let candidate = image(&source.before)
        .prepare_select_query_creation(
            definition("Created", &native_projections, &native_parameters),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    equal_image(candidate.candidate_bytes(), &source.expected);
    let mut copied = request;
    copied.destination = "Copied";
    let copy_id = source.native_query_id + 1;
    let expected = raw::after(&source.expected, copy_id, copied);
    let copy = image(&source.expected)
        .prepare_select_query_creation(
            definition("Copied", &native_projections, &native_parameters),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    equal_image(copy.candidate_bytes(), &expected);
    assert_eq!(copy.native_query_id(), copy_id);
    assert_eq!(expected.len(), source.expected.len());
    let observed = memo::expressions(&expected, copy_id);
    assert_eq!(observed[0].references, [(11 << 8) | 1]);
}

#[test]
fn oversized_sql_literal_uses_chained_rows_with_real_map_candidate_and_eof_transitions() {
    let literal = format!("'{}'", "L".repeat(2100));
    let projections = [raw::Projection {
        expression: &literal,
        alias: Some("Large"),
    }];
    let source = raw::source(Case::Ordinary, request(&projections));
    let observed = memo::expressions(&source.expected, source.native_query_id);
    assert_eq!(observed[0].descriptor.len(), 12);
    assert_eq!(observed[0].references, [11 << 8, 12 << 8]);
    assert_eq!(observed[0].payload.len(), 4204);
    assert_eq!(source.expected.len(), 13 * 4096);
    assert_eq!(memo::members(&source.expected), (vec![11, 12], vec![12]));
    let projections = [SelectQueryProjection::Expression {
        expression: &literal,
        alias: Some("Large"),
    }];
    let candidate = image(&source.before)
        .prepare_select_query_creation(
            definition("Created", &projections, &[]),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    equal_image(candidate.candidate_bytes(), &source.expected);
    let fresh = image(candidate.candidate_bytes());
    let saved = read_saved_query_definition(
        &mut fresh.reader(),
        fresh.catalog().catalog().scope(),
        "Created",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(
        saved
            .rows()
            .iter()
            .find(|row| row
                .attribute()
                .is_some_and(|attribute| attribute.code() == 6))
            .unwrap()
            .expression(),
        Some(literal.as_str())
    );
}

#[test]
fn old_reserved_words_and_same_column_sharing_survive_but_cycles_and_truncation_refuse() {
    let expression = format!("'{}'", "X".repeat(2100));
    let projections = [
        raw::Projection {
            expression: &expression,
            alias: Some("First"),
        },
        raw::Projection {
            expression: &expression,
            alias: Some("Second"),
        },
    ];
    let source = raw::source(Case::Ordinary, request(&projections));
    let observed = memo::expressions(&source.expected, source.native_query_id);
    let next_projections = [SelectQueryProjection::Expression {
        expression: "99",
        alias: Some("Answer"),
    }];
    for fault in 0..4 {
        // NO_CLONE: Each independent source variation retains the original
        // literal oracle; only cycles and missing live storage are corruption.
        let mut bytes = source.expected.clone();
        match fault {
            0 => bytes[observed[0].descriptor.start + 8] = 1,
            1 => {
                let reference = observed[0].references[0].to_le_bytes();
                let at = observed[1].descriptor.start + 4;
                bytes[at..at + 4].copy_from_slice(&reference);
            }
            2 => {
                let reference = observed[0].references[0];
                let page = reference as usize >> 8;
                let row = page * 4096
                    + u16::from_le_bytes(
                        bytes[page * 4096 + 14..page * 4096 + 16]
                            .try_into()
                            .unwrap(),
                    ) as usize;
                bytes[row..row + 4].copy_from_slice(&reference.to_le_bytes());
            }
            3 => {
                bytes.truncate(bytes.len() - 4096);
            }
            _ => unreachable!(),
        }
        let captured = NativeImage::capture_retained(
            &mut Cursor::new(&bytes),
            CatalogScope::new(59011),
            &mut budget(),
            &|| false,
        );
        match captured {
            Ok(source_image) if fault < 2 => {
                // Existing reserved bytes and same-column references are source
                // data, not authority to canonicalize or retire old LVAL rows.
                let raw_projections = [raw::Projection {
                    expression: "99",
                    alias: Some("Answer"),
                }];
                let mut later = request(&raw_projections);
                later.destination = "Later";
                let expected = raw::after(&bytes, source.native_query_id + 1, later);
                let candidate = source_image
                    .prepare_select_query_creation(
                        definition("Later", &next_projections, &[]),
                        &mut budget(),
                        &|| false,
                    )
                    .unwrap();
                equal_image(candidate.before_bytes(), &bytes);
                equal_image(candidate.candidate_bytes(), &expected);
                assert_eq!(candidate.native_query_id(), source.native_query_id + 1);
                let fresh = image(candidate.candidate_bytes());
                let original = read_saved_query_definition(
                    &mut fresh.reader(),
                    fresh.catalog().catalog().scope(),
                    "Created",
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
                assert_eq!(original.origin().native_id(), source.native_query_id);
                let expressions = original
                    .rows()
                    .iter()
                    .filter(|row| {
                        row.attribute()
                            .is_some_and(|attribute| attribute.code() == 6)
                    })
                    .map(|row| row.expression())
                    .collect::<Vec<_>>();
                assert_eq!(
                    expressions,
                    [Some(expression.as_str()), Some(expression.as_str())]
                );
            }
            Ok(image) => assert!(matches!(
                image.prepare_select_query_creation(
                    definition("Later", &next_projections, &[]),
                    &mut budget(),
                    &|| false
                ),
                Err(QueryCreationError::Source | QueryCreationError::Inspect(_))
            )),
            Err(error) => assert!(
                fault == 3 && matches!(error, InspectError::Truncated | InspectError::Malformed)
            ),
        }
    }
}

#[test]
fn inline64_boundary_and_full_single_page_keep_distinct_canonical_storage() {
    for (characters, external) in [(30, false), (31, true)] {
        let literal = format!("'{}'", "A".repeat(characters));
        let projections = [raw::Projection {
            expression: &literal,
            alias: Some("Boundary"),
        }];
        let source = raw::source(Case::Ordinary, request(&projections));
        let observed = memo::expressions(&source.expected, source.native_query_id);
        assert_eq!(observed[0].payload.len(), if external { 66 } else { 64 });
        assert_eq!(observed[0].descriptor.len(), if external { 12 } else { 76 });
        assert_eq!(
            source.expected.len(),
            (if external { 12 } else { 11 }) * 4096
        );
        let projections = [SelectQueryProjection::Expression {
            expression: &literal,
            alias: Some("Boundary"),
        }];
        let candidate = image(&source.before)
            .prepare_select_query_creation(
                definition("Created", &projections, &[]),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        equal_image(candidate.candidate_bytes(), &source.expected);
    }

    let full = format!("'{}'", "F".repeat(2036));
    let next = format!("'{}'", "N".repeat(31));
    let projections = [
        raw::Projection {
            expression: &full,
            alias: Some("Full"),
        },
        raw::Projection {
            expression: &next,
            alias: Some("Next"),
        },
    ];
    let source = raw::source(Case::Ordinary, request(&projections));
    let observed = memo::expressions(&source.expected, source.native_query_id);
    assert_eq!(observed[0].payload.len(), 4076);
    assert_eq!(observed[0].references, [11 << 8]);
    assert_eq!(observed[1].references, [12 << 8]);
    assert_eq!(memo::members(&source.expected), (vec![11, 12], vec![12]));
    let projections = [
        SelectQueryProjection::Expression {
            expression: &full,
            alias: Some("Full"),
        },
        SelectQueryProjection::Expression {
            expression: &next,
            alias: Some("Next"),
        },
    ];
    let candidate = image(&source.before)
        .prepare_select_query_creation(
            definition("Created", &projections, &[]),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    equal_image(candidate.candidate_bytes(), &source.expected);
}
