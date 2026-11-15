//! Literal raw fragments independently exercise saved UPDATE syntax ownership.
use super::reconstruct_saved_update;
use crate::{SavedReadError as E, reconstruct_saved_read};
use std::io::Cursor;
use tablecraft_ace::{SavedQueryDefinition, read_saved_query_definition};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query, query::Statement};
use tablecraft_testkit::fixtures::access::saved_queries::{
    Fragment, QUERY_ID, database_with_query_flags,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(64 * 1024 * 1024, 16_384, 1_000_000)
}

fn row(attribute: u8) -> Fragment<'static> {
    Fragment {
        object: Some(QUERY_ID),
        attribute: Some(attribute),
        order: Some(&[0, 0, 0, 1]),
        ..Fragment::default()
    }
}

fn basic() -> Vec<Fragment<'static>> {
    vec![
        row(0),
        Fragment {
            flag: Some(4),
            ..row(1)
        },
        Fragment {
            flag: Some(0),
            ..row(3)
        },
        Fragment {
            name1: Some("Items"),
            ..row(5)
        },
        Fragment {
            name2: Some("Score"),
            expression: Some("77"),
            ..row(6)
        },
        row(255),
    ]
}

fn definition(rows: &[Fragment<'_>], flags: u32) -> SavedQueryDefinition {
    let bytes = database_with_query_flags(rows, flags);
    read_saved_query_definition(
        &mut Cursor::new(bytes),
        CatalogScope::new(11),
        "Saved",
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn reconstruct(rows: &[Fragment<'_>]) -> Result<super::SavedUpdate, E> {
    reconstruct_saved_update(
        definition(rows, 0x30),
        ParseLimits::default(),
        &mut budget(),
        &|| false,
    )
}

#[test]
fn update_targets_rhs_parameters_and_join_sources_remain_inert_owned_metadata() {
    let mut rows = basic();
    rows[3].name1 = Some("Order Items");
    rows[3].name2 = Some("left source");
    rows[4].name2 = Some("[left source].[odd:name]");
    rows[4].expression = Some("NeverRunMe([Prompt?])");
    rows.extend([
        Fragment {
            name1: Some("Other"),
            name2: Some("right source"),
            order: Some(&[0, 0, 0, 2]),
            ..row(5)
        },
        Fragment {
            name1: Some("Prompt?"),
            flag: Some(4),
            ..row(2)
        },
        Fragment {
            name1: Some("left source"),
            name2: Some("right source"),
            flag: Some(2),
            expression: Some("[left source].[Id] = [right source].[Id]"),
            ..row(7)
        },
        Fragment {
            name2: Some("[right source].[Id]"),
            expression: Some("NULL"),
            order: Some(&[0, 0, 0, 2]),
            ..row(6)
        },
        Fragment {
            expression: Some("[right source].[Id] > [Prompt?]"),
            ..row(8)
        },
    ]);
    let result = reconstruct(&rows).unwrap();
    let expected = parse_query(
        "PARAMETERS [Prompt?] LONG; \
         UPDATE [Order Items] AS [left source] LEFT JOIN [Other] AS [right source] \
         ON [left source].[Id] = [right source].[Id] \
         SET [left source].[odd:name] = NeverRunMe([Prompt?]), [right source].[Id] = NULL \
         WHERE [right source].[Id] > [Prompt?];",
        ParseLimits::default(),
    )
    .unwrap();
    assert_eq!(result.query(), expected.query());
    assert_eq!(result.definition().origin().native_id(), QUERY_ID);
    assert_eq!(result.definition().origin().flags(), 0x30);
    assert_eq!(result.definition().rows().len(), rows.len());
    assert!(matches!(result.query().statement, Statement::Update(_)));
    assert_eq!(
        reconstruct_saved_read(
            definition(&rows, 0x30),
            ParseLimits::default(),
            &mut budget(),
            &|| false
        )
        .err(),
        Some(E::Unsupported)
    );
}

#[test]
fn complete_native_order_sorts_assignments_but_one_null_key_preserves_physical_order() {
    let mut rows = basic();
    rows[4].order = Some(&[0, 0, 0, 2]);
    rows.push(Fragment {
        name2: Some("Id"),
        expression: Some("1"),
        order: Some(&[0, 0, 0, 1]),
        ..row(6)
    });
    for (null, expected) in [(false, ["Id", "Score"]), (true, ["Score", "Id"])] {
        if null {
            rows[2].order = None;
        }
        let result = reconstruct(&rows).unwrap();
        let Statement::Update(update) = &result.query().statement else {
            panic!("UPDATE syntax");
        };
        assert_eq!(
            update
                .assignments
                .iter()
                .map(|value| value.target.name.as_str())
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn native_prompt_geometry_and_literal_brackets_reuse_existing_parameter_owner() {
    let name = "新".repeat(255);
    let mut rows = basic();
    rows.push(Fragment {
        name1: Some(&name),
        flag: Some(4),
        ..row(2)
    });
    let result = reconstruct(&rows).unwrap();
    assert_eq!(result.query().parameters[0].name.as_str(), name);
    assert_eq!(result.query().parameters[0].data_type.name, "LONG");
    rows.pop();
    rows.push(Fragment {
        name1: Some("[Forms!pick]"),
        flag: Some(4),
        ..row(2)
    });
    assert_eq!(
        reconstruct(&rows).unwrap().query().parameters[0]
            .name
            .as_str(),
        "Forms!pick"
    );
    let mut duplicate = row(2);
    duplicate.name1 = Some("P");
    duplicate.flag = Some(4);
    rows.pop();
    rows.push(duplicate);
    rows.push(Fragment {
        name1: Some("p"),
        flag: Some(4),
        order: Some(&[0, 0, 0, 2]),
        ..row(2)
    });
    assert_eq!(reconstruct(&rows).err(), Some(E::InvalidMetadata));
}

#[test]
fn incompatible_families_modifiers_and_unrelated_roles_cannot_become_update_syntax() {
    for family in [0, 0x10, 0x20, 0x40, 0x80] {
        assert_eq!(
            reconstruct_saved_update(
                definition(&basic(), family),
                ParseLimits::default(),
                &mut budget(),
                &|| false
            )
            .err(),
            Some(E::Unsupported)
        );
    }
    for modifier in [1, 2, 4, 8, 16, 32, 64] {
        let mut rows = basic();
        rows[2].flag = Some(modifier);
        assert_eq!(reconstruct(&rows).err(), Some(E::Unsupported));
    }
    for role in [4, 9, 10, 11, 200] {
        let mut rows = basic();
        rows.push(Fragment {
            expression: Some("NeverRunMe()"),
            ..row(role)
        });
        assert_eq!(reconstruct(&rows).err(), Some(E::Unsupported));
    }
}

#[test]
fn duplicate_singletons_missing_payload_and_column_alias_conflicts_refuse() {
    for (attribute, flag) in [(0, None), (1, Some(4)), (3, Some(0)), (255, None)] {
        let mut rows = basic();
        rows.push(Fragment {
            flag,
            ..row(attribute)
        });
        assert_eq!(reconstruct(&rows).err(), Some(E::InvalidMetadata));
    }
    let mut duplicate_where = basic();
    for _ in 0..2 {
        duplicate_where.push(Fragment {
            expression: Some("Id = 1"),
            ..row(8)
        });
    }
    assert_eq!(
        reconstruct(&duplicate_where).err(),
        Some(E::InvalidMetadata)
    );
    let mut rows = basic();
    rows[1].flag = Some(1);
    assert_eq!(reconstruct(&rows).err(), Some(E::InvalidMetadata));
    rows[1].flag = Some(4);
    rows[4].name1 = Some("NotAnOutputAlias");
    assert_eq!(reconstruct(&rows).err(), Some(E::Unsupported));
    rows[4].name1 = None;
    rows[4].name2 = None;
    assert_eq!(reconstruct(&rows).err(), Some(E::InvalidMetadata));
    rows[4].name2 = Some("Score");
    rows[4].expression = None;
    assert_eq!(reconstruct(&rows).err(), Some(E::InvalidMetadata));
}

#[test]
fn strict_target_and_rhs_parsing_never_repairs_incomplete_or_injected_sql() {
    for target in [
        "1 + 2",
        "[Score] AS [Alias]",
        "[Score]; DELETE FROM Items",
        "IIf(",
        "*",
    ] {
        let mut rows = basic();
        rows[4].name2 = Some(target);
        assert!(reconstruct(&rows).is_err(), "target {target}");
    }
    for rhs in ["IIf(", "1; DELETE FROM Items", "1) WHERE True --"] {
        let mut rows = basic();
        rows[4].expression = Some(rhs);
        assert!(reconstruct(&rows).is_err(), "RHS {rhs}");
    }
}

#[test]
fn cancellation_native_budget_and_parser_limits_precede_syntax_publication() {
    let rows = basic();
    assert_eq!(
        reconstruct_saved_update(
            definition(&rows, 0x30),
            ParseLimits::default(),
            &mut budget(),
            &|| true
        )
        .err(),
        Some(E::Cancelled)
    );
    assert!(matches!(
        reconstruct_saved_update(
            definition(&rows, 0x30),
            ParseLimits::default(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        ),
        Err(E::Limit(_))
    ));
    assert!(matches!(
        reconstruct_saved_update(
            definition(&rows, 0x30),
            ParseLimits {
                max_bytes: 4,
                ..ParseLimits::default()
            },
            &mut budget(),
            &|| false
        ),
        Err(E::SyntaxLimit)
    ));
}

#[test]
#[ignore = "requires Root-supplied pinned primary Jackcess queryTest resource; read-only observation"]
fn primary_query_database_reconstructs_actual_saved_update_without_execution() {
    let path = std::env::var_os("TABLECRAFT_SAVED_UPDATE_REFERENCE")
        .expect("explicit reference database path");
    let bytes = std::fs::read(&path).unwrap();
    let before = bytes.as_slice();
    let definition = read_saved_query_definition(
        &mut Cursor::new(before),
        CatalogScope::new(12),
        "UpdateQuery",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let result =
        reconstruct_saved_update(definition, ParseLimits::default(), &mut budget(), &|| false)
            .unwrap();
    let expected = parse_query(
        "PARAMETERS [User Name] TEXT; \
         UPDATE [Table1] SET [Table1].[col1] = 'foo', \
         [Table1].[col2] = [Table2].[col3], [Table2].[col1] = [User Name] \
         WHERE [Table2].[col1] IS NOT NULL;",
        ParseLimits::default(),
    )
    .unwrap();
    assert_eq!(result.query(), expected.query());
    assert_eq!(std::fs::read(path).unwrap(), bytes);
}

#[test]
fn unknown_join_kinds_endpoints_and_duplicate_source_labels_remain_refusals() {
    for (flag, endpoint, expected) in [
        (0, "b", E::Unsupported),
        (4, "b", E::Unsupported),
        (1, "missing", E::InvalidMetadata),
    ] {
        let mut rows = basic();
        rows[3].name2 = Some("a");
        rows.push(Fragment {
            name1: Some("Other"),
            name2: Some("b"),
            order: Some(&[0, 0, 0, 2]),
            ..row(5)
        });
        rows.push(Fragment {
            name1: Some("a"),
            name2: Some(endpoint),
            flag: Some(flag),
            expression: Some("[a].[Id] = [b].[Id]"),
            ..row(7)
        });
        assert_eq!(reconstruct(&rows).err(), Some(expected));
    }
    let mut rows = basic();
    rows.push(Fragment {
        name1: Some("Items"),
        order: Some(&[0, 0, 0, 2]),
        ..row(5)
    });
    assert_eq!(reconstruct(&rows).err(), Some(E::InvalidMetadata));
}
