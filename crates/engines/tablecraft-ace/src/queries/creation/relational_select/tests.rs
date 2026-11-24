//! Real relational candidates against complete independent native role images.
use crate::{
    InspectError, LocalSelectField, NativeImage, NativeQueryStorageChange, QueryAttribute,
    QueryCreationError, RelationalSelectJoinKind as Kind,
    RelationalSelectQueryCreationDefinition as Definition, RelationalSelectQueryNode as Node,
    RelationalSelectQuerySpec as Spec, SelectQueryDistinct, SelectQueryPredicate,
    SelectQueryProjection as Projection, SelectQuerySort, SelectQuerySource as Source,
    read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    relational_select as raw, replacement::bystanders, select,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(54100),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn spec<'a>(
    sources: &'a [Source<'a>],
    nodes: &'a [Node<'a>],
    roots: &'a [u32],
    projections: &'a [Projection<'a>],
) -> Spec<'a> {
    Spec {
        sources,
        nodes,
        roots,
        predicate: SelectQueryPredicate {
            distinct: SelectQueryDistinct::All,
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

fn field<'a>(name: &'a str, qualifier: Option<&'a str>, alias: Option<&'a str>) -> Projection<'a> {
    Projection::Field(LocalSelectField {
        name,
        qualifier,
        alias,
    })
}

fn pair(kind: Kind) -> [Node<'static>; 3] {
    [
        Node::Source { occurrence: 0 },
        Node::Source { occurrence: 1 },
        Node::Join {
            left_node: 0,
            right_node: 1,
            left_endpoint_occurrence: 0,
            right_endpoint_occurrence: 1,
            kind,
            condition: "([l].[Id] = [r].[Id])",
        },
    ]
}

fn raw_request<'a>(
    tables: &'a [raw::Table<'a>],
    joins: &'a [raw::Join<'a>],
    projections: &'a [select::Projection<'a>],
) -> raw::Request<'a> {
    raw::Request {
        destination: "Joined",
        tables,
        joins,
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

#[test]
fn actual_distinct_table_and_self_join_candidates_preserve_complete_raw_images_and_occurrence_bindings()
 {
    for (case, kind, flag) in [
        (raw::Case::DistinctTables, Kind::Inner, 1),
        (raw::Case::SelfJoin, Kind::Right, 3),
    ] {
        let source = raw::source(case);
        let sources = [
            Source {
                table: source.tables[0],
                alias: Some("l"),
            },
            Source {
                table: source.tables[1],
                alias: Some("r"),
            },
        ];
        let nodes = pair(kind);
        let literal = format!("'{}'", "memo".repeat(1200));
        let projections = [
            field("Id", Some("l"), Some("LeftId")),
            field("Score", Some("r"), Some("RightScore")),
            Projection::Wildcard {
                qualifier: Some("l"),
            },
            Projection::Expression {
                expression: &literal,
                alias: Some("LongValue"),
            },
        ];
        let tables = [
            raw::Table {
                name: source.tables[0],
                alias: Some("l"),
            },
            raw::Table {
                name: source.tables[1],
                alias: Some("r"),
            },
        ];
        let joins = [raw::Join {
            left: "l",
            right: "r",
            kind: flag,
            condition: "([l].[Id] = [r].[Id])",
        }];
        let columns = [
            select::Projection {
                expression: "[l].[Id]",
                alias: Some("LeftId"),
            },
            select::Projection {
                expression: "[r].[Score]",
                alias: Some("RightScore"),
            },
            select::Projection {
                expression: "[l].*",
                alias: None,
            },
            select::Projection {
                expression: &literal,
                alias: Some("LongValue"),
            },
        ];
        let sorts = [SelectQuerySort {
            expression: "[r].[Score]",
            descending: true,
        }];
        let raw_sorts = [select::Sort {
            expression: "[r].[Score]",
            direction: Some("D"),
        }];
        let mut request = raw_request(&tables, &joins, &columns);
        request.selection = Some("([l].[Id] > 0)");
        request.order_by = &raw_sorts;
        let expected = raw::after(&source.before, source.native_query_id, request);
        let mut declaration = spec(&sources, &nodes, &[2], &projections);
        declaration.selection = Some("([l].[Id] > 0)");
        declaration.order_by = &sorts;
        let definition =
            Definition::capture("Joined", declaration, date(), &mut budget(), &|| false).unwrap();
        let candidate = image(&source.before)
            .prepare_relational_select_query_creation(definition, &mut budget(), &|| false)
            .unwrap();
        assert_eq!(candidate.before_bytes(), source.before);
        assert_eq!(candidate.after_bytes(), expected);
        assert_eq!(candidate.native_query_id(), source.native_query_id);
        assert_eq!(
            candidate.storage_change(),
            NativeQueryStorageChange::Existing
        );
        assert_eq!(
            candidate
                .source_occurrences()
                .iter()
                .map(|entry| (entry.native_id(), entry.definition_page()))
                .collect::<Vec<_>>(),
            source.identities
        );
        assert_eq!(
            candidate
                .projected_native_bindings()
                .iter()
                .map(|entry| entry.map(|entry| (entry.occurrence(), entry.native_number())))
                .collect::<Vec<_>>(),
            [Some((0, 0)), Some((1, 1)), None, None]
        );

        let saved = read_saved_query_definition(
            &mut Cursor::new(candidate.after_bytes()),
            CatalogScope::new(54101),
            "Joined",
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let table_rows = saved
            .rows()
            .iter()
            .filter(|row| row.attribute() == Some(QueryAttribute::Table))
            .collect::<Vec<_>>();
        assert_eq!(table_rows.len(), 2);
        for (ordinal, row) in table_rows.iter().enumerate() {
            assert_eq!(row.name1(), Some(source.tables[ordinal]));
            assert_eq!(row.name2(), Some(if ordinal == 0 { "l" } else { "r" }));
            assert_eq!(
                row.order(),
                Some((ordinal as u32 + 1).to_be_bytes().as_slice())
            );
        }
        let joined = saved
            .rows()
            .iter()
            .find(|row| row.attribute() == Some(QueryAttribute::Join))
            .unwrap();
        assert_eq!(joined.flag(), Some(flag));
        assert_eq!((joined.name1(), joined.name2()), (Some("l"), Some("r")));
        assert_eq!(joined.expression(), Some("([l].[Id] = [r].[Id])"));
        assert_eq!(joined.extra(), None);
    }
}

#[test]
fn grouped_outer_join_candidate_keeps_full_subtrees_and_repeated_physical_sources() {
    let source = raw::source(raw::Case::DistinctTables);
    let sources = [
        Source {
            table: "Items",
            alias: Some("a"),
        },
        Source {
            table: "Changes",
            alias: Some("b"),
        },
        Source {
            table: "Items",
            alias: Some("c"),
        },
    ];
    let nodes = [
        Node::Source { occurrence: 0 },
        Node::Source { occurrence: 1 },
        Node::Source { occurrence: 2 },
        Node::Join {
            left_node: 1,
            right_node: 2,
            left_endpoint_occurrence: 1,
            right_endpoint_occurrence: 2,
            kind: Kind::Inner,
            condition: "([b].[Id] = [c].[Id])",
        },
        Node::Join {
            left_node: 0,
            right_node: 3,
            left_endpoint_occurrence: 0,
            right_endpoint_occurrence: 1,
            kind: Kind::Left,
            condition: "([a].[Id] = [b].[Id])",
        },
    ];
    let projections = [
        field("Id", Some("a"), None),
        field("Score", Some("c"), None),
    ];
    let tables = [
        raw::Table {
            name: "Items",
            alias: Some("a"),
        },
        raw::Table {
            name: "Changes",
            alias: Some("b"),
        },
        raw::Table {
            name: "Items",
            alias: Some("c"),
        },
    ];
    let joins = [
        raw::Join {
            left: "b",
            right: "c",
            kind: 1,
            condition: "([b].[Id] = [c].[Id])",
        },
        raw::Join {
            left: "a",
            right: "b",
            kind: 2,
            condition: "([a].[Id] = [b].[Id])",
        },
    ];
    let columns = [
        select::Projection {
            expression: "[a].[Id]",
            alias: None,
        },
        select::Projection {
            expression: "[c].[Score]",
            alias: None,
        },
    ];
    let expected = raw::after(
        &source.before,
        source.native_query_id,
        raw_request(&tables, &joins, &columns),
    );
    let definition = Definition::capture(
        "Joined",
        spec(&sources, &nodes, &[4], &projections),
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = image(&source.before)
        .prepare_relational_select_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.after_bytes(), expected);
    assert_eq!(
        candidate
            .source_occurrences()
            .iter()
            .map(|entry| (entry.native_id(), entry.definition_page()))
            .collect::<Vec<_>>(),
        [
            source.identities[0],
            source.identities[1],
            source.identities[0]
        ]
    );
    assert_eq!(
        candidate.projected_native_bindings()[1]
            .unwrap()
            .occurrence(),
        2
    );
    assert_eq!(candidate.definition().declaration().roots(), [4]);
}

#[test]
fn unqualified_ambiguity_and_unprojected_second_source_are_not_erased_by_schema_sharing() {
    for case in [raw::Case::DistinctTables, raw::Case::SelfJoin] {
        let source = raw::source(case);
        let sources = [
            Source {
                table: source.tables[0],
                alias: Some("l"),
            },
            Source {
                table: source.tables[1],
                alias: Some("r"),
            },
        ];
        let nodes = pair(Kind::Inner);
        let projections = [field("Id", None, None)];
        let definition = Definition::capture(
            "Joined",
            spec(&sources, &nodes, &[2], &projections),
            date(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(matches!(
            image(&source.before).prepare_relational_select_query_creation(
                definition,
                &mut budget(),
                &|| false
            ),
            Err(QueryCreationError::Definition)
        ));
    }

    let source = raw::source(raw::Case::DistinctTables);
    let sources = [
        Source {
            table: "Items",
            alias: Some("l"),
        },
        Source {
            table: "Absent",
            alias: Some("r"),
        },
    ];
    let nodes = pair(Kind::Inner);
    let projections = [field("Id", Some("l"), None)];
    let definition = Definition::capture(
        "Joined",
        spec(&sources, &nodes, &[2], &projections),
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(
        image(&source.before)
            .prepare_relational_select_query_creation(definition, &mut budget(), &|| false)
            .is_err()
    );

    let mut unsafe_source = source.before;
    let catalog = bystanders::catalog_range(&unsafe_source, source.identities[1].0);
    unsafe_source[catalog.start + 28..catalog.start + 32].copy_from_slice(&1_u32.to_le_bytes());
    let sources = [
        Source {
            table: "Items",
            alias: Some("l"),
        },
        Source {
            table: "Changes",
            alias: Some("r"),
        },
    ];
    let definition = Definition::capture(
        "Joined",
        spec(&sources, &nodes, &[2], &projections),
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(
        image(&unsafe_source)
            .prepare_relational_select_query_creation(definition, &mut budget(), &|| false)
            .is_err()
    );
}

#[test]
fn topology_root_order_aliases_endpoint_membership_and_caller_limits_are_explicit() {
    let source = raw::source(raw::Case::DistinctTables);
    let sources = [
        Source {
            table: "Items",
            alias: Some("l"),
        },
        Source {
            table: "Changes",
            alias: Some("r"),
        },
        Source {
            table: "Items",
            alias: Some("x"),
        },
    ];
    let nodes = [
        Node::Source { occurrence: 0 },
        Node::Source { occurrence: 1 },
        Node::Source { occurrence: 2 },
        Node::Join {
            left_node: 0,
            right_node: 1,
            left_endpoint_occurrence: 0,
            right_endpoint_occurrence: 1,
            kind: Kind::Inner,
            condition: "([l].[Id] = [r].[Id])",
        },
    ];
    let projections = [Projection::Wildcard { qualifier: None }];
    assert!(
        Definition::capture(
            "Joined",
            spec(&sources, &nodes, &[2, 3], &projections),
            date(),
            &mut budget(),
            &|| false
        )
        .is_ok()
    );
    assert!(
        Definition::capture(
            "Joined",
            spec(&sources, &nodes, &[3, 2], &projections),
            date(),
            &mut budget(),
            &|| false
        )
        .is_err()
    );
    let mut wrong = nodes;
    wrong[3] = Node::Join {
        left_node: 0,
        right_node: 1,
        left_endpoint_occurrence: 1,
        right_endpoint_occurrence: 0,
        kind: Kind::Inner,
        condition: "True",
    };
    assert!(
        Definition::capture(
            "Joined",
            spec(&sources, &wrong, &[2, 3], &projections),
            date(),
            &mut budget(),
            &|| false
        )
        .is_err()
    );
    let aliases = [
        Source {
            table: "Items",
            alias: Some("l"),
        },
        Source {
            table: "Changes",
            alias: Some("L"),
        },
    ];
    let nodes = pair(Kind::Inner);
    assert!(
        Definition::capture(
            "Joined",
            spec(&aliases, &nodes, &[2], &projections),
            date(),
            &mut budget(),
            &|| false
        )
        .is_err()
    );

    let sources = &sources[..2];
    for mut pool in [
        ResourceBudget::new(0, 2_000_000, 500_000_000),
        ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 0),
    ] {
        let definition = Definition::capture(
            "Joined",
            spec(sources, &nodes, &[2], &projections),
            date(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(matches!(
            image(&source.before).prepare_relational_select_query_creation(
                definition,
                &mut pool,
                &|| false
            ),
            Err(QueryCreationError::Inspect(InspectError::Limit(_)))
        ));
    }
    let definition = Definition::capture(
        "Joined",
        spec(sources, &nodes, &[2], &projections),
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(&source.before).prepare_relational_select_query_creation(
            definition,
            &mut budget(),
            &|| true
        ),
        Err(QueryCreationError::Inspect(InspectError::Cancelled))
    ));
}
