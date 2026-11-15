//! Typed source identities and complete independent local SELECT images.
use crate::{
    InspectError, LocalSelectField, LocalSelectProjection as Projection,
    LocalSelectQueryCreationDefinition as Definition, NativeImage, NativeQueryStorageChange,
    QueryAttribute, QueryCreationError, inspect_table_schema, read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::local_select as raw;

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 1_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(32000),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn field<'a>(name: &'a str, qualifier: Option<&'a str>, alias: Option<&'a str>) -> Projection<'a> {
    Projection::Field(LocalSelectField {
        name,
        qualifier,
        alias,
    })
}

fn check(
    case: raw::Case,
    table: &str,
    source_alias: Option<&str>,
    typed: &[Projection<'_>],
    memo: &[raw::Projection<'_>],
    numbers: &[Option<u16>],
) {
    let source = raw::source(
        case,
        raw::Request {
            destination: "Local projection 新",
            table,
            source_alias,
            projections: memo,
            captured_at: date(),
        },
    );
    let definition = Definition::capture(
        "Local projection 新",
        table,
        source_alias,
        typed,
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = image(&source.before)
        .prepare_local_select_query_creation(definition, &mut budget(), &|| false)
        .unwrap_or_else(|error| panic!("{case:?}: {error}"));

    assert_eq!(candidate.before_bytes(), source.before);
    assert_eq!(candidate.candidate_bytes(), source.expected, "{case:?}");
    assert_eq!(candidate.native_query_id(), source.native_query_id);
    assert_eq!(candidate.source_native_id(), source.source_native_id);
    assert_eq!(
        candidate.source_definition_page(),
        source.source_definition_page
    );
    assert_eq!(candidate.projected_native_numbers(), numbers);
    assert_eq!(candidate.definition().table(), table);
    assert_eq!(candidate.definition().source_alias(), source_alias);
    match case {
        raw::Case::MissingStorage => assert!(matches!(
            candidate.storage_change(),
            NativeQueryStorageChange::Initialized { .. }
        )),
        _ => assert_eq!(
            candidate.storage_change(),
            NativeQueryStorageChange::Existing
        ),
    }

    let definition = read_saved_query_definition(
        &mut Cursor::new(candidate.candidate_bytes()),
        CatalogScope::new(32001),
        "Local projection 新",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(definition.rows().len(), memo.len() + 5);
    let table_row = &definition.rows()[3];
    assert_eq!(table_row.attribute(), Some(QueryAttribute::Table));
    assert_eq!(table_row.name1(), Some(table));
    assert_eq!(table_row.name2(), source_alias);
    for (index, projection) in memo.iter().enumerate() {
        let row = &definition.rows()[index + 4];
        assert_eq!(row.attribute(), Some(QueryAttribute::Column));
        assert_eq!(row.expression(), Some(projection.expression));
        assert_eq!(row.name1(), projection.alias);
        assert_eq!(row.name2(), None);
        assert_eq!(row.flag(), None);
        assert_eq!(row.extra(), None);
        let order = u32::try_from(index + 1).unwrap().to_be_bytes();
        assert_eq!(row.order(), Some(order.as_slice()));
    }
    if !matches!(case, raw::Case::MissingStorage) {
        for name in ["Saved", "Empty"] {
            let old = read_saved_query_definition(
                &mut Cursor::new(candidate.candidate_bytes()),
                CatalogScope::new(32002),
                name,
                &mut budget(),
                &|| false,
            )
            .unwrap();
            assert!(!old.rows().is_empty());
        }
    }
}

#[test]
fn real_metadata_not_row_values_binds_ordered_repeated_case_preserving_projections() {
    let typed = [
        field("sCoRe", Some("p"), Some("Amount")),
        field("Id", None, None),
        field("Score", Some("P"), Some("Again")),
    ];
    let memo = [
        raw::Projection {
            expression: "[p].[sCoRe]",
            alias: Some("Amount"),
        },
        raw::Projection {
            expression: "[Id]",
            alias: None,
        },
        raw::Projection {
            expression: "[P].[Score]",
            alias: Some("Again"),
        },
    ];
    for case in [
        raw::Case::Ordinary,
        raw::Case::Empty,
        raw::Case::Nullable,
        raw::Case::GeneratedPrimary,
        raw::Case::MissingStorage,
    ] {
        check(
            case,
            "iTeMs",
            Some("P"),
            &typed,
            &memo,
            &[Some(1), Some(0), Some(1)],
        );
    }
}

#[test]
fn wildcard_remains_one_ordered_dynamic_column_and_does_not_expand_or_steal_aliases() {
    let typed = [
        Projection::Wildcard { qualifier: None },
        field("Score", Some("Source"), Some("Explicit score")),
        Projection::Wildcard {
            qualifier: Some("sOuRcE"),
        },
        field("Id", None, None),
    ];
    let memo = [
        raw::Projection {
            expression: "*",
            alias: None,
        },
        raw::Projection {
            expression: "[Source].[Score]",
            alias: Some("Explicit score"),
        },
        raw::Projection {
            expression: "[sOuRcE].*",
            alias: None,
        },
        raw::Projection {
            expression: "[Id]",
            alias: None,
        },
    ];
    check(
        raw::Case::Ordinary,
        "Items",
        Some("Source"),
        &typed,
        &memo,
        &[None, Some(1), None, Some(0)],
    );
}

#[test]
fn spaced_unicode_fields_and_protected_required_scalar_metadata_keep_complete_source_bytes() {
    check(
        raw::Case::SpacedField,
        "Items",
        None,
        &[field("Score Value: Ω", Some("Items"), Some("Total: 新🦀"))],
        &[raw::Projection {
            expression: "[Items].[Score Value: Ω]",
            alias: Some("Total: 新🦀"),
        }],
        &[Some(1)],
    );
    check(
        raw::Case::Ordinary,
        "Items",
        Some("\u{feff}Source"),
        &[field(
            "Score",
            Some("\u{feff}Source"),
            Some("\u{feff}Heading"),
        )],
        &[raw::Projection {
            expression: "[\u{feff}Source].[Score]",
            alias: Some("\u{feff}Heading"),
        }],
        &[Some(1)],
    );

    check(
        raw::Case::RequiredText,
        "Items",
        None,
        &[
            field("DecimalValue", None, Some("Amount")),
            field("BinaryValue", None, None),
            field("TextValue", None, None),
            field("Flag", None, None),
        ],
        &[
            raw::Projection {
                expression: "[DecimalValue]",
                alias: Some("Amount"),
            },
            raw::Projection {
                expression: "[BinaryValue]",
                alias: None,
            },
            raw::Projection {
                expression: "[TextValue]",
                alias: None,
            },
            raw::Projection {
                expression: "[Flag]",
                alias: None,
            },
        ],
        &[Some(3), Some(2), Some(1), Some(4)],
    );
}

#[test]
fn projection_list_is_not_limited_by_the_visual_grid_or_current_unique_field_count() {
    let typed = [field("Id", None, None); 33];
    let memo = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }; 33];
    check(
        raw::Case::Empty,
        "Items",
        None,
        &typed,
        &memo,
        &[Some(0); 33],
    );
}

#[test]
fn wrong_metadata_qualifiers_names_and_caller_failures_do_not_acquire_a_candidate() {
    let source = raw::source(
        raw::Case::Ordinary,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            projections: &[raw::Projection {
                expression: "[Id]",
                alias: None,
            }],
            captured_at: date(),
        },
    );
    for (table, name) in [
        ("Items", "Missing"),
        ("Missing", "Id"),
        ("MSysObjects", "Id"),
    ] {
        let definition = Definition::capture(
            "Created",
            table,
            None,
            &[field(name, None, None)],
            date(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(
            image(&source.before)
                .prepare_local_select_query_creation(definition, &mut budget(), &|| false)
                .is_err()
        );
    }
    for projection in [
        field("*", None, None),
        field("Id", Some("Items"), None),
        Projection::Wildcard {
            qualifier: Some("Items"),
        },
    ] {
        assert!(matches!(
            Definition::capture(
                "Created",
                "Items",
                Some("Alias"),
                &[projection],
                date(),
                &mut budget(),
                &|| false
            ),
            Err(QueryCreationError::Definition)
        ));
    }
    assert!(
        Definition::capture(
            "Created",
            "Items",
            None,
            &[],
            date(),
            &mut budget(),
            &|| false
        )
        .is_err()
    );
    let complex = raw::complex_foreign_key_source();
    let metadata = inspect_table_schema(
        &mut Cursor::new(&complex),
        CatalogScope::new(32003),
        "Items",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(
        metadata.columns()[1].scalar_type().is_some(),
        "an ordinary readable carrier alone must not qualify complex projection metadata"
    );
    assert_eq!(metadata.columns()[1].extended_flags(), 0x08);
    for projection in [
        field("Score", None, None),
        Projection::Wildcard { qualifier: None },
    ] {
        let definition = Definition::capture(
            "Created",
            "Items",
            None,
            &[projection],
            date(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(matches!(
            image(&complex)
                .prepare_local_select_query_creation(definition, &mut budget(), &|| false),
            Err(QueryCreationError::Source)
        ));
    }

    let definition = || {
        Definition::capture(
            "Created",
            "Items",
            None,
            &[field("Id", None, None)],
            date(),
            &mut budget(),
            &|| false,
        )
        .unwrap()
    };
    assert!(matches!(
        image(&source.before).prepare_local_select_query_creation(
            definition(),
            &mut budget(),
            &|| true
        ),
        Err(QueryCreationError::Inspect(InspectError::Cancelled))
    ));
    assert!(matches!(
        image(&source.before).prepare_local_select_query_creation(
            definition(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        ),
        Err(QueryCreationError::Inspect(InspectError::Limit(_)))
    ));
}
