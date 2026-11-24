//! Four real body kinds retain complete raw images and genuine optional source facts.
use crate::{
    DeleteQuerySpec, DeleteQueryTargets, LocalSelectField, NativeImage,
    NativeQueryBodyReplacementCandidate as Candidate,
    QueryDefinitionReplacementDefinition as Definition, SelectQueryDistinct, SelectQueryPredicate,
    SelectQueryProjection, SelectQuerySource, SelectQuerySpec, UpdateQueryAssignment,
    UpdateQuerySpec,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    self as creation, delete, local_select::Case, replacement::definition as raw, select, update,
};

const PROJECTIONS: &[select::Projection<'_>] = &[select::Projection {
    expression: "[Id]",
    alias: Some("Alias"),
}];
const ASSIGNMENTS: &[update::Assignment<'_>] = &[update::Assignment {
    target: "[Score]",
    expression: "77",
}];
const TARGETS: &[&str] = &["[Items].*"];

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date(value: f64) -> LegacyDateTime {
    LegacyDateTime::from_ole_days(value).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62600),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn body(kind: usize) -> raw::Body<'static> {
    match kind {
        0 => raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: date(-2.5),
        },
        1 => raw::Body::Select(select::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &[],
            projections: PROJECTIONS,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: date(-2.5),
        }),
        2 => raw::Body::Update(update::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: ASSIGNMENTS,
            selection: None,
            captured_at: date(-2.5),
        }),
        3 => raw::Body::Delete(delete::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: Some(TARGETS),
            distinct_row: false,
            selection: None,
            captured_at: date(-2.5),
        }),
        _ => unreachable!(),
    }
}

fn definition(kind: usize, updated: LegacyDateTime) -> Definition {
    match kind {
        0 => {
            Definition::capture_constant("Target", "Answer", -17, updated, &mut budget(), &|| false)
        }
        1 => Definition::capture_select(
            "Target",
            SelectQuerySpec {
                source: SelectQuerySource {
                    table: "Items",
                    alias: None,
                },
                predicate: SelectQueryPredicate {
                    distinct: SelectQueryDistinct::All,
                    top: None,
                },
                parameters: &[],
                projections: &[SelectQueryProjection::Field(LocalSelectField {
                    name: "Id",
                    qualifier: None,
                    alias: Some("Alias"),
                })],
                selection: None,
                group_by: &[],
                having: None,
                order_by: &[],
            },
            updated,
            &mut budget(),
            &|| false,
        ),
        2 => Definition::capture_update(
            "Target",
            UpdateQuerySpec {
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: &[UpdateQueryAssignment {
                    target: "[Score]",
                    expression: "77",
                }],
                selection: None,
            },
            updated,
            &mut budget(),
            &|| false,
        ),
        3 => Definition::capture_delete(
            "Target",
            DeleteQuerySpec {
                table: "Items",
                source_alias: None,
                parameters: &[],
                targets: DeleteQueryTargets::Expressions(TARGETS),
                distinct_row: false,
                selection: None,
            },
            updated,
            &mut budget(),
            &|| false,
        ),
        _ => unreachable!(),
    }
    .unwrap()
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete native image length");
    let first = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(
        first.is_none(),
        "first differing complete image byte {first:?}"
    );
}

fn check(before: &[u8], expected: &[u8], id: i32, proposed: Definition) -> Candidate {
    let source = image(before);
    assert_eq!(
        source
            .inspect_query_body_replacement_source("Target", &mut budget(), &|| false)
            .unwrap(),
        id
    );
    let candidate = source
        .prepare_query_body_replacement(proposed, &mut budget(), &|| false)
        .unwrap();
    equal_image(candidate.before_bytes(), before);
    equal_image(candidate.candidate_bytes(), expected);
    assert_eq!(candidate.native_query_id(), id);
    candidate
}

#[test]
fn all_sixteen_body_transitions_keep_exact_existing_identity_and_optional_source_truth() {
    for case in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::GeneratedPrimary,
        Case::RequiredText,
        Case::SpacedField,
    ] {
        for previous in 0..4 {
            for proposed in 0..4 {
                let updated = date(45001.25);
                let source = raw::source(case, body(previous), body(proposed), updated);
                let candidate = check(
                    &source.before,
                    &source.expected,
                    source.native_query_id,
                    definition(proposed, updated),
                );
                assert_eq!(candidate.source_native_id(), (proposed != 0).then_some(7));
                assert_eq!(
                    candidate.source_definition_page(),
                    (proposed != 0).then_some(7)
                );
                assert_eq!(
                    candidate.projected_native_numbers(),
                    if proposed == 1 { &[Some(0)][..] } else { &[] }
                );
            }
        }
    }
}

#[test]
fn genuine_source_free_before_never_requires_or_fabricates_a_table_identity() {
    let source = creation::source("Target", "Before", 42, date(-2.5));
    let proposed = raw::Body::Constant {
        destination: "Target",
        alias: "Answer",
        value: -17,
        captured_at: date(1.0),
    };
    let expected = raw::after(
        &source.expected,
        source.native_query_id,
        proposed,
        date(45001.25),
    );
    let candidate = check(
        &source.expected,
        &expected,
        source.native_query_id,
        definition(0, date(45001.25)),
    );
    assert_eq!(candidate.source_native_id(), None);
    assert_eq!(candidate.source_definition_page(), None);
    assert!(candidate.projected_native_numbers().is_empty());

    // A real local body still needs its actual source; failure cannot become a constant.
    assert!(
        image(&source.expected)
            .prepare_query_body_replacement(definition(1, date(45001.25)), &mut budget(), &|| false)
            .is_err()
    );
}

#[test]
fn cumulative_long_delete_constant_and_read_transitions_preserve_all_old_memo_history() {
    let long = format!("NeverRunMe('{}')", "long新".repeat(700));
    let targets = ["[Items].*", "[Elsewhere].[Field]"];
    let delete = delete::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets: Some(&targets),
        distinct_row: true,
        selection: Some(&long),
        captured_at: date(-2.5),
    };
    let source = raw::source(
        Case::Ordinary,
        body(2),
        raw::Body::Delete(delete),
        date(45001.25),
    );
    let proposed = Definition::capture_delete(
        "Target",
        DeleteQuerySpec {
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: DeleteQueryTargets::Expressions(&targets),
            distinct_row: true,
            selection: Some(&long),
        },
        date(45001.25),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = check(
        &source.before,
        &source.expected,
        source.native_query_id,
        proposed,
    );
    assert!(candidate.candidate_bytes().len() > source.before.len());
    let mut before = source.expected;
    for kind in [0, 1, 3, 0] {
        let updated = date(45002.5 + kind as f64);
        let expected = raw::after(&before, source.native_query_id, body(kind), updated);
        let candidate = check(
            &before,
            &expected,
            source.native_query_id,
            definition(kind, updated),
        );
        assert_eq!(candidate.candidate_bytes().len(), before.len());
        before = expected;
    }
}

#[test]
fn legacy_definition_admission_stays_closed_to_new_bodies_and_selected_unknown_parameter_data() {
    let source = raw::source(Case::Ordinary, body(1), body(0), date(45001.25));
    for kind in [0, 3] {
        assert!(
            image(&source.before)
                .prepare_query_definition_replacement(
                    definition(kind, date(45001.25)),
                    &mut budget(),
                    &|| false
                )
                .is_err()
        );
    }
    let delete = raw::source(Case::Ordinary, body(3), body(0), date(45001.25));
    assert!(
        image(&delete.before)
            .inspect_query_definition_replacement_source("Target", &mut budget(), &|| false)
            .is_err()
    );

    let unknown = [update::Parameter {
        name: "Opaque",
        native_type: 99,
        length: None,
    }];
    let raw::Body::Update(mut previous) = body(2) else {
        unreachable!()
    };
    previous.parameters = &unknown;
    let selected = raw::source(
        Case::Ordinary,
        raw::Body::Update(previous),
        body(0),
        date(45001.25),
    );
    assert!(
        image(&selected.before)
            .prepare_query_body_replacement(definition(0, date(45001.25)), &mut budget(), &|| false)
            .is_err()
    );

    // Unknown parameter metadata is preserved literally when its query is unrelated.
    previous.destination = "Unrelated";
    let before = update::after(&source.before, source.native_query_id + 1, previous);
    let expected = raw::after(&before, source.native_query_id, body(0), date(45001.25));
    check(
        &before,
        &expected,
        source.native_query_id,
        definition(0, date(45001.25)),
    );
}

#[test]
fn selected_unknown_read_boundary_flags_refuse_but_unrelated_bytes_remain_literal() {
    for previous in [0, 1] {
        for end_boundary in [false, true] {
            let mut source = raw::source(Case::Ordinary, body(previous), body(0), date(45001.25));
            raw::set_boundary_flag(&mut source.before, source.native_query_id, end_boundary, 99);
            assert!(
                image(&source.before)
                    .inspect_query_body_replacement_source("Target", &mut budget(), &|| false)
                    .is_err()
            );
            assert!(
                image(&source.before)
                    .prepare_query_body_replacement(
                        definition(0, date(45001.25)),
                        &mut budget(),
                        &|| false
                    )
                    .is_err()
            );
        }
    }

    let source = raw::source(Case::Ordinary, body(1), body(0), date(45001.25));
    let raw::Body::Select(mut unrelated) = body(1) else {
        unreachable!()
    };
    unrelated.destination = "Unrelated";
    let unrelated_id = source.native_query_id + 1;
    let mut before = select::after(&source.before, unrelated_id, unrelated);
    raw::set_boundary_flag(&mut before, unrelated_id, false, 99);
    let expected = raw::after(&before, source.native_query_id, body(0), date(45001.25));
    check(
        &before,
        &expected,
        source.native_query_id,
        definition(0, date(45001.25)),
    );
}

#[test]
fn cancellation_and_independent_caller_resources_refuse_before_candidate_publication() {
    let source = raw::source(Case::Ordinary, body(3), body(0), date(45001.25));
    for cancelled in [false, true] {
        assert!(
            image(&source.before)
                .prepare_query_body_replacement(
                    definition(0, date(45001.25)),
                    &mut ResourceBudget::new(0, 0, 0),
                    &|| cancelled
                )
                .is_err()
        );
    }
    assert!(
        image(&source.before)
            .inspect_query_body_replacement_source("Missing", &mut budget(), &|| false)
            .is_err()
    );
}

#[test]
fn expanded_read_targets_retain_known_explicit_ascending_and_descending_metadata() {
    for direction in [None, Some("A"), Some("a"), Some("D"), Some("d")] {
        let sorts = [select::Sort {
            expression: "[Id]",
            direction,
        }];
        let raw::Body::Select(previous) = body(1) else {
            unreachable!()
        };
        let old = select::Request {
            order_by: &sorts,
            ..previous
        };
        let updated = date(45001.25);
        let source = raw::source(Case::Ordinary, raw::Body::Select(old), body(0), updated);
        let candidate = check(
            &source.before,
            &source.expected,
            source.native_query_id,
            definition(0, updated),
        );
        assert_eq!(candidate.source_native_id(), None);
        assert_eq!(candidate.source_definition_page(), None);
    }
}
