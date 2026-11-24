//! Known bystanders stay literal through distinct, non-journalable body candidates.
use crate::{
    DeleteQuerySpec, DeleteQueryTargets, LocalSelectField, NativeImage,
    QueryDefinitionReplacementDefinition as Definition, QueryDefinitionReplacementError,
    SelectQueryDistinct, SelectQueryPredicate, SelectQueryProjection, SelectQuerySource,
    SelectQuerySpec, UpdateQueryAssignment, UpdateQuerySpec, read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::{
    Fragment,
    creation::{
        delete,
        local_select::Case,
        replacement::{bystanders, definition as raw},
        select, update,
    },
};

const TARGETS: &[&str] = &["[Items].*"];
const PROJECTIONS: &[select::Projection<'_>] = &[select::Projection {
    expression: "[Id]",
    alias: Some("Alias"),
}];
const ASSIGNMENTS: &[update::Assignment<'_>] = &[update::Assignment {
    target: "[Score]",
    expression: "77",
}];
const NAMES: [&str; 7] = [
    "CrossBystander",
    "AppendBystander",
    "MakeBystander",
    "DdlBystander",
    "PassBystander",
    "UnionBystander",
    "JoinedDeleteBystander",
];

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date(value: f64) -> LegacyDateTime {
    LegacyDateTime::from_ole_days(value).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62700),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn body(kind: usize, selection: Option<&str>) -> raw::Body<'_> {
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
            selection,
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
            selection,
            captured_at: date(-2.5),
        }),
        3 => raw::Body::Delete(delete::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: Some(TARGETS),
            distinct_row: false,
            selection,
            captured_at: date(-2.5),
        }),
        _ => unreachable!(),
    }
}

fn definition(kind: usize, selection: Option<&str>) -> Definition {
    let updated = date(45000.25);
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
                selection,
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
                selection,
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
                selection,
            },
            updated,
            &mut budget(),
            &|| false,
        ),
        _ => unreachable!(),
    }
    .unwrap()
}

#[derive(Debug, PartialEq, Eq)]
struct Cell {
    object: i32,
    attribute: Option<crate::QueryAttribute>,
    expression: Option<String>,
    flag: Option<i16>,
    extra: Option<i32>,
    name1: Option<String>,
    name2: Option<String>,
    order: Option<Vec<u8>>,
}

fn cells(bytes: &[u8], name: &str) -> (i32, u32, Vec<Cell>) {
    let query = read_saved_query_definition(
        &mut Cursor::new(bytes),
        CatalogScope::new(62701),
        name,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let rows = query
        .rows()
        .iter()
        .map(|row| Cell {
            object: row.native_object_id(),
            attribute: row.attribute(),
            expression: row.expression().map(str::to_owned),
            flag: row.flag(),
            extra: row.extra(),
            name1: row.name1().map(str::to_owned),
            name2: row.name2().map(str::to_owned),
            order: row.order().map(<[u8]>::to_vec),
        })
        .collect();
    (query.origin().native_id(), query.origin().flags(), rows)
}

#[test]
fn all_standard_bystanders_and_joined_delete_survive_full_raw_growth_and_shrink() {
    let long = format!("{}1=0", "NeverRunMe([Unbound]) > 0 OR ".repeat(220));
    let opaque = "SELECT [Id] FROM [Items] /* inert payload */ ".repeat(130);
    for (case, previous_kind, next_kind, previous_selection, next_selection) in [
        (Case::Ordinary, 0, 3, None, Some(long.as_str())),
        (Case::Nullable, 3, 0, Some(long.as_str()), None),
        (Case::Empty, 1, 2, None, Some("NeverRunMe([Unbound]) > 0")),
        (Case::Ordinary, 2, 1, Some(long.as_str()), None),
    ] {
        let original = raw::source(
            case,
            body(previous_kind, previous_selection),
            body(next_kind, next_selection),
            date(45000.25),
        );
        let first_id = original.native_query_id + 1;
        let before = bystanders::known_cohort(&original.before, first_id, &opaque);
        let expected = raw::after(
            &before,
            original.native_query_id,
            body(next_kind, next_selection),
            date(45000.25),
        );
        let observed = image(&before)
            .inspect_query_body_preservation_source("Target", &mut budget(), &|| false)
            .unwrap();
        assert_eq!(observed, original.native_query_id);
        let candidate = image(&before)
            .prepare_query_body_preservation(
                definition(next_kind, next_selection),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        assert_eq!(candidate.before_bytes(), before);
        assert_eq!(candidate.candidate_bytes(), expected);
        assert_eq!(candidate.native_query_id(), original.native_query_id);
        assert_eq!(candidate.source_native_id().is_none(), next_kind == 0);
        assert_eq!(candidate.source_definition_page().is_none(), next_kind == 0);
        assert_eq!(
            candidate.projected_native_numbers().len(),
            usize::from(next_kind == 1)
        );
        assert!(before.len() > original.before.len());
        for (offset, name) in NAMES.iter().enumerate() {
            let old = cells(&before, name);
            assert_eq!(old.0, first_id + offset as i32);
            assert_eq!(old, cells(candidate.candidate_bytes(), name));
        }
        assert!(matches!(
            image(&before)
                .inspect_query_body_replacement_source("Target", &mut budget(), &|| false),
            Err(QueryDefinitionReplacementError::Source)
        ));
        assert!(
            image(&before)
                .prepare_query_body_replacement(definition(2, None), &mut budget(), &|| false)
                .is_err()
        );
        assert!(
            image(&before)
                .prepare_query_definition_replacement(definition(2, None), &mut budget(), &|| false)
                .is_err()
        );
    }
}

#[test]
fn selected_other_family_unknown_metadata_and_bidirectional_ownership_still_refuse() {
    let original = raw::source(Case::Ordinary, body(0, None), body(0, None), date(45000.25));
    let id = original.native_query_id + 1;
    for (flags, kind, attribute, fragment_id, duplicate_type) in [
        (0x90, 9, 255, id, false),
        (0x80, 8, 255, id, false),
        (0x60, 7, 42, id, false),
        (0x60, 7, 255, id + 1, false),
        (0x60, 7, 255, id, true),
    ] {
        let mut fragments = vec![
            Fragment {
                object: Some(fragment_id),
                attribute: Some(0),
                ..Default::default()
            },
            Fragment {
                object: Some(fragment_id),
                attribute: Some(1),
                flag: Some(kind),
                expression: Some("CREATE TABLE [NeverRun] ([Id] LONG)"),
                ..Default::default()
            },
            Fragment {
                object: Some(fragment_id),
                attribute: Some(attribute),
                ..Default::default()
            },
        ];
        if duplicate_type {
            fragments.push(Fragment {
                object: Some(fragment_id),
                attribute: Some(1),
                flag: Some(kind),
                ..Default::default()
            });
        }
        let before = bystanders::append(&original.before, id, "Other", flags, &fragments);
        assert!(
            image(&before)
                .inspect_query_body_preservation_source("Target", &mut budget(), &|| false)
                .is_err()
        );
        assert!(
            image(&before)
                .prepare_query_body_preservation(definition(0, None), &mut budget(), &|| false)
                .is_err()
        );
    }
    let missing_type = [
        Fragment {
            object: Some(id),
            attribute: Some(0),
            ..Default::default()
        },
        Fragment {
            object: Some(id),
            attribute: Some(255),
            ..Default::default()
        },
    ];
    let before = bystanders::append(&original.before, id, "MissingType", 0x60, &missing_type);
    assert!(
        image(&before)
            .prepare_query_body_preservation(definition(0, None), &mut budget(), &|| false)
            .is_err()
    );
    let before = bystanders::append(&original.before, id, "EmptyDefinition", 0x60, &[]);
    assert!(
        image(&before)
            .prepare_query_body_preservation(definition(0, None), &mut budget(), &|| false)
            .is_err()
    );
    let before =
        bystanders::known_cohort(&original.before, id, "CREATE TABLE [NeverRun] ([Id] LONG)");
    for name in NAMES {
        assert!(
            image(&before)
                .inspect_query_body_preservation_source(name, &mut budget(), &|| false)
                .is_err()
        );
        let proposed = Definition::capture_constant(
            name,
            "Answer",
            42,
            date(45000.25),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(
            image(&before)
                .prepare_query_body_preservation(proposed, &mut budget(), &|| false)
                .is_err()
        );
    }
    assert!(
        image(&before)
            .prepare_query_body_preservation(definition(0, None), &mut budget(), &|| true)
            .is_err()
    );
    assert!(
        image(&before)
            .prepare_query_body_preservation(
                definition(0, None),
                &mut ResourceBudget::new(0, 2_000_000, 500_000_000),
                &|| false
            )
            .is_err()
    );
    assert!(
        image(&before)
            .prepare_query_body_preservation(
                definition(0, None),
                &mut ResourceBudget::new(512 * 1024 * 1024, 0, 500_000_000),
                &|| false
            )
            .is_err()
    );
}

#[test]
fn opaque_select_parameter_and_nullable_cells_keep_existing_positive_admission() {
    let original = raw::source(Case::Ordinary, body(0, None), body(0, None), date(45000.25));
    let id = original.native_query_id + 1;
    let fragments = [
        Fragment {
            object: Some(id),
            attribute: Some(0),
            ..Default::default()
        },
        Fragment {
            object: Some(id),
            attribute: Some(1),
            flag: Some(1),
            ..Default::default()
        },
        Fragment {
            object: Some(id),
            attribute: Some(2),
            flag: Some(32767),
            extra: Some(-99),
            name1: Some("Opaque parameter"),
            order: Some(&[8, 7, 6, 5]),
            ..Default::default()
        },
        Fragment {
            object: Some(id),
            attribute: Some(5),
            name1: Some("Unbound local source"),
            name2: Some("Opaque alias"),
            ..Default::default()
        },
        Fragment {
            object: Some(id),
            attribute: Some(6),
            expression: None,
            flag: Some(-7),
            extra: Some(0),
            name1: Some(""),
            name2: None,
            order: None,
        },
        Fragment {
            object: Some(id),
            attribute: Some(255),
            ..Default::default()
        },
    ];
    let before = bystanders::append(&original.before, id, "OpaqueSelect", 0, &fragments);
    let expected = raw::after(
        &before,
        original.native_query_id,
        body(0, None),
        date(45000.25),
    );
    assert_eq!(
        image(&before)
            .inspect_query_body_replacement_source("Target", &mut budget(), &|| false)
            .unwrap(),
        original.native_query_id
    );
    let candidate = image(&before)
        .prepare_query_body_preservation(definition(0, None), &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.candidate_bytes(), expected);
    assert_eq!(
        cells(&before, "OpaqueSelect"),
        cells(candidate.candidate_bytes(), "OpaqueSelect")
    );

    let long = "SELECT [Id] FROM [Items] /* inert */ ".repeat(130);
    let mut invalid = bystanders::known_cohort(&original.before, id, &long);
    let descriptor = bystanders::expression_descriptor(&invalid, id + 4, 1);
    invalid[descriptor.start + 4..descriptor.start + 8]
        .copy_from_slice(&(8_u32 << 8).to_le_bytes());
    assert!(
        image(&invalid)
            .prepare_query_body_preservation(definition(0, None), &mut budget(), &|| false)
            .is_err()
    );
}
