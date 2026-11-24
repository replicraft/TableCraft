//! New selected-relation capability retains exact all-family bodies and raw complement.
use crate::{
    DeleteQuerySpec, DeleteQueryTargets, LocalSelectField, NativeImage,
    NativeQueryRelationalReplacementSources as Sources,
    QueryDefinitionReplacementDefinition as Ordinary,
    QueryRelationalReplacementDefinition as Definition, RelationalSelectJoinKind as Kind,
    RelationalSelectQueryNode as Node, RelationalSelectQuerySpec, SelectQueryDistinct,
    SelectQueryPredicate, SelectQueryProjection as Projection, SelectQuerySource, SelectQuerySpec,
    UpdateQueryAssignment, UpdateQuerySpec,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete,
    local_select::Case,
    relational_select as relations,
    replacement::{bystanders, definition as raw},
    select, update,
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
        CatalogScope::new(62650),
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

fn definition(kind: usize, updated: LegacyDateTime) -> Ordinary {
    match kind {
        0 => Ordinary::capture_constant("Target", "Answer", -17, updated, &mut budget(), &|| false),
        1 => Ordinary::capture_select(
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
                projections: &[Projection::Field(LocalSelectField {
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
        2 => Ordinary::capture_update(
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
        3 => Ordinary::capture_delete(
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

fn with_join<T>(
    tables: [&str; 2],
    expression: Option<&str>,
    consume: impl FnOnce(relations::Request<'_>, RelationalSelectQuerySpec<'_>) -> T,
) -> T {
    let source_rows = [
        relations::Table {
            name: tables[0],
            alias: Some("l"),
        },
        relations::Table {
            name: tables[1],
            alias: Some("r"),
        },
    ];
    let joins = [relations::Join {
        left: "l",
        right: "r",
        kind: 1,
        condition: "([l].[Id] = [r].[Id])",
    }];
    let mut columns = vec![
        select::Projection {
            expression: "[l].[Id]",
            alias: Some("Key"),
        },
        select::Projection {
            expression: "[r].[Score]",
            alias: Some("Amount"),
        },
    ];
    let mut projections = vec![
        Projection::Field(LocalSelectField {
            name: "Id",
            qualifier: Some("l"),
            alias: Some("Key"),
        }),
        Projection::Field(LocalSelectField {
            name: "Score",
            qualifier: Some("r"),
            alias: Some("Amount"),
        }),
    ];
    if let Some(expression) = expression {
        columns.push(select::Projection {
            expression,
            alias: Some("Memo"),
        });
        projections.push(Projection::Expression {
            expression,
            alias: Some("Memo"),
        });
    }
    let sources = [
        SelectQuerySource {
            table: tables[0],
            alias: Some("l"),
        },
        SelectQuerySource {
            table: tables[1],
            alias: Some("r"),
        },
    ];
    let nodes = [
        Node::Source { occurrence: 0 },
        Node::Source { occurrence: 1 },
        Node::Join {
            left_node: 0,
            right_node: 1,
            left_endpoint_occurrence: 0,
            right_endpoint_occurrence: 1,
            kind: Kind::Inner,
            condition: "([l].[Id] = [r].[Id])",
        },
    ];
    consume(
        relations::Request {
            destination: "Target",
            tables: &source_rows,
            joins: &joins,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &columns,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: date(-2.5),
        },
        RelationalSelectQuerySpec {
            sources: &sources,
            nodes: &nodes,
            roots: &[2],
            predicate: SelectQueryPredicate {
                distinct: SelectQueryDistinct::All,
                top: None,
            },
            parameters: &[],
            projections: &projections,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
        },
    )
}

#[test]
fn selected_join_transitions_to_all_actual_body_families_with_exact_image_and_truthful_sources() {
    let source = relations::source(relations::Case::DistinctTables);
    with_join(source.tables, None, |request, spec| {
        let before = relations::after(&source.before, source.native_query_id, request);
        for kind in 0..5 {
            let updated = date(45001.25);
            let expected = raw::after(
                &before,
                source.native_query_id,
                if kind == 4 {
                    raw::Body::RelationalSelect(request)
                } else {
                    body(kind)
                },
                updated,
            );
            let definition = if kind == 4 {
                Definition::capture_relational_select(
                    "Target",
                    spec,
                    updated,
                    &mut budget(),
                    &|| false,
                )
                .unwrap()
            } else {
                Definition::from_ordinary(definition(kind, updated))
            };
            let selected = image(&before);
            assert_eq!(
                selected
                    .inspect_query_relational_replacement_source("Target", &mut budget(), &|| false)
                    .unwrap(),
                source.native_query_id
            );
            assert!(
                selected
                    .inspect_query_body_replacement_source("Target", &mut budget(), &|| false)
                    .is_err()
            );
            let candidate = selected
                .prepare_query_relational_replacement(definition, &mut budget(), &|| false)
                .unwrap();
            assert_eq!(candidate.before_bytes(), before);
            assert_eq!(candidate.after_bytes(), expected);
            assert_eq!(candidate.native_query_id(), source.native_query_id);
            match (kind, candidate.source_observations()) {
                (0, Sources::SourceFree) => {}
                (
                    1..=3,
                    Sources::Single {
                        native_id,
                        definition_page,
                        projected_native_numbers,
                    },
                ) => {
                    assert_eq!((native_id, definition_page), (7, 7));
                    assert_eq!(
                        projected_native_numbers,
                        if kind == 1 { &[Some(0)][..] } else { &[] }
                    );
                }
                (
                    4,
                    Sources::Relational {
                        occurrences,
                        projected_native_bindings,
                    },
                ) => {
                    assert_eq!(occurrences.len(), 2);
                    for (actual, expected) in occurrences.iter().zip(source.identities) {
                        assert_eq!((actual.native_id(), actual.definition_page()), expected);
                    }
                    let facts: Vec<_> = projected_native_bindings
                        .iter()
                        .map(|value| value.map(|v| (v.occurrence(), v.native_number())))
                        .collect();
                    assert_eq!(facts, [Some((0, 0)), Some((1, 1))]);
                }
                _ => panic!("source observations must reflect the actual proposed family"),
            }
        }
    });
}

#[test]
fn ordinary_to_joined_and_joined_memo_growth_shrink_preserve_complete_original_storage() {
    with_join(["Items", "Items"], None, |request, _| {
        let previous = raw::source(
            Case::Ordinary,
            body(1),
            raw::Body::RelationalSelect(request),
            date(45001.25),
        );
        let mut current = previous.before;
        for expression in [Some(format!("'{}'", "memo original ".repeat(600))), None] {
            with_join(
                ["Items", "Items"],
                expression.as_deref(),
                |request, spec| {
                    let expected = raw::after(
                        &current,
                        previous.native_query_id,
                        raw::Body::RelationalSelect(request),
                        date(45001.25),
                    );
                    let definition = Definition::capture_relational_select(
                        "Target",
                        spec,
                        date(45001.25),
                        &mut budget(),
                        &|| false,
                    )
                    .unwrap();
                    let candidate = image(&current)
                        .prepare_query_relational_replacement(definition, &mut budget(), &|| false)
                        .unwrap();
                    assert_eq!(candidate.before_bytes(), current);
                    assert_eq!(candidate.after_bytes(), expected);
                    let Sources::Relational { occurrences, .. } = candidate.source_observations()
                    else {
                        panic!("two source occurrences")
                    };
                    assert_eq!(occurrences.len(), 2);
                    assert!(
                        occurrences
                            .iter()
                            .all(|source| (source.native_id(), source.definition_page()) == (7, 7))
                    );
                    current = expected;
                },
            );
        }
    });
}

#[test]
fn selected_metadata_and_every_proposed_occurrence_remain_independently_qualified() {
    let source = relations::source(relations::Case::DistinctTables);
    with_join(source.tables, None, |request, spec| {
        let before = relations::after(&source.before, source.native_query_id, request);
        let mut unknown = before.clone();
        raw::set_boundary_flag(&mut unknown, source.native_query_id, false, 99);
        assert!(
            image(&unknown)
                .inspect_query_relational_replacement_source("Target", &mut budget(), &|| false)
                .is_err()
        );
        assert!(
            image(&unknown)
                .prepare_query_relational_replacement(
                    Definition::from_ordinary(definition(0, date(45001.25))),
                    &mut budget(),
                    &|| false,
                )
                .is_err()
        );
        assert!(
            image(&before)
                .prepare_query_body_replacement(
                    definition(0, date(45001.25)),
                    &mut budget(),
                    &|| false,
                )
                .is_err()
        );

        let ambiguous = [Projection::Field(LocalSelectField {
            name: "Id",
            qualifier: None,
            alias: None,
        })];
        let proposed = Definition::capture_relational_select(
            "Target",
            RelationalSelectQuerySpec {
                projections: &ambiguous,
                ..spec
            },
            date(45001.25),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(
            image(&before)
                .prepare_query_relational_replacement(proposed, &mut budget(), &|| false)
                .is_err()
        );

        let first_only = [Projection::Field(LocalSelectField {
            name: "Id",
            qualifier: Some("l"),
            alias: None,
        })];
        let absent_sources = [
            SelectQuerySource {
                table: "Items",
                alias: Some("l"),
            },
            SelectQuerySource {
                table: "Absent",
                alias: Some("r"),
            },
        ];
        let proposed = Definition::capture_relational_select(
            "Target",
            RelationalSelectQuerySpec {
                sources: &absent_sources,
                projections: &first_only,
                ..spec
            },
            date(45001.25),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(
            image(&before)
                .prepare_query_relational_replacement(proposed, &mut budget(), &|| false)
                .is_err()
        );

        let mut unsafe_source = before.clone();
        let catalog = bystanders::catalog_range(&unsafe_source, source.identities[1].0);
        unsafe_source[catalog.start + 28..catalog.start + 32].copy_from_slice(&1_u32.to_le_bytes());
        let proposed = Definition::capture_relational_select(
            "Target",
            RelationalSelectQuerySpec {
                projections: &first_only,
                ..spec
            },
            date(45001.25),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(
            image(&unsafe_source)
                .prepare_query_relational_replacement(proposed, &mut budget(), &|| false)
                .is_err()
        );
        assert_eq!(
            before,
            relations::after(&source.before, source.native_query_id, request)
        );
    });
}

#[test]
fn caller_limits_and_cancellation_do_not_produce_a_replacement_candidate() {
    with_join(["Items", "Items"], None, |request, spec| {
        let fixture = raw::source(
            Case::Ordinary,
            raw::Body::RelationalSelect(request),
            body(0),
            date(45001.25),
        );
        for mut limited in [
            ResourceBudget::new(0, 2_000_000, 500_000_000),
            ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 0),
        ] {
            let proposed = Definition::capture_relational_select(
                "Target",
                spec,
                date(45001.25),
                &mut budget(),
                &|| false,
            )
            .unwrap();
            assert!(
                image(&fixture.before)
                    .prepare_query_relational_replacement(proposed, &mut limited, &|| false)
                    .is_err()
            );
        }
        let proposed = Definition::from_ordinary(definition(0, date(45001.25)));
        assert!(
            image(&fixture.before)
                .prepare_query_relational_replacement(proposed, &mut budget(), &|| true)
                .is_err()
        );
        assert_eq!(
            image(&fixture.before)
                .inspect_query_relational_replacement_source("Target", &mut budget(), &|| false)
                .unwrap(),
            fixture.native_query_id
        );
    });
}
