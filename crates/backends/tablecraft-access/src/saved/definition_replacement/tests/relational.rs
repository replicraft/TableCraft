//! Actual joined selected bodies share ordinary lowering and complete-model proof.
use super::{Error, budget, date, equal_image, image, parsed};
use crate::saved::definition_replacement::{
    prepare_saved_query_body_replacement_candidate,
    prepare_saved_query_relational_replacement_candidate,
};
use tablecraft_ace::{InspectError, NativeQueryRelationalReplacementSources};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::ParseLimits;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete, relational_select as relational, replacement::definition as raw, select, update,
};

const JOINED: &str = "SELECT [l].[Id] AS [LeftId], [r].[Score] AS [RightScore] FROM [Items] AS [l] INNER JOIN [Changes] AS [r] ON [l].[Id] = [r].[Id]";
const PROJECTIONS: &[select::Projection<'_>] = &[
    select::Projection {
        expression: "[l].[Id]",
        alias: Some("LeftId"),
    },
    select::Projection {
        expression: "[r].[Score]",
        alias: Some("RightScore"),
    },
];
const TABLES: &[relational::Table<'_>] = &[
    relational::Table {
        name: "Items",
        alias: Some("l"),
    },
    relational::Table {
        name: "Changes",
        alias: Some("r"),
    },
];
const JOINS: &[relational::Join<'_>] = &[relational::Join {
    left: "l",
    right: "r",
    kind: 1,
    condition: "([l].[Id] = [r].[Id])",
}];
const ONE_FIELD: &[select::Projection<'_>] = &[select::Projection {
    expression: "[Id]",
    alias: Some("Alias"),
}];
const ASSIGNMENTS: &[update::Assignment<'_>] = &[update::Assignment {
    target: "[Score]",
    expression: "([Score] + 1)",
}];

fn joined() -> relational::Request<'static> {
    relational::Request {
        destination: "Target",
        tables: TABLES,
        joins: JOINS,
        flags: 0,
        top: None,
        parameters: &[],
        projections: PROJECTIONS,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: date(-2.5),
    }
}

fn ordinary(kind: usize) -> (raw::Body<'static>, &'static str) {
    match kind {
        0 => (
            raw::Body::Constant {
                destination: "Target",
                alias: "Answer",
                value: -17,
                captured_at: date(99.0),
            },
            "SELECT -17 AS [Answer]",
        ),
        1 => (
            raw::Body::Select(select::Request {
                destination: "Target",
                table: "Items",
                source_alias: None,
                flags: 0,
                top: None,
                parameters: &[],
                projections: ONE_FIELD,
                selection: None,
                group_by: &[],
                having: None,
                order_by: &[],
                captured_at: date(99.0),
            }),
            "SELECT [Id] AS [Alias] FROM [Items]",
        ),
        2 => (
            raw::Body::Update(update::Request {
                destination: "Target",
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: ASSIGNMENTS,
                selection: None,
                captured_at: date(99.0),
            }),
            "UPDATE [Items] SET [Score] = [Score] + 1",
        ),
        3 => (
            raw::Body::Delete(delete::Request {
                destination: "Target",
                table: "Items",
                source_alias: None,
                parameters: &[],
                targets: None,
                distinct_row: false,
                selection: None,
                captured_at: date(99.0),
            }),
            "DELETE FROM [Items]",
        ),
        _ => unreachable!(),
    }
}

#[test]
fn joined_selected_definition_can_become_each_ordinary_body_without_changing_native_identity() {
    let source = relational::source(relational::Case::DistinctTables);
    let before = relational::after(&source.before, source.native_query_id, joined());
    let original = parsed(JOINED);
    for kind in 0..4 {
        let (body, sql) = ordinary(kind);
        let proposed = parsed(sql);
        let expected = raw::after(&before, source.native_query_id, body, date(45000.5));
        let candidate = prepare_saved_query_relational_replacement_candidate(
            image(&before),
            "Target",
            &original,
            &proposed,
            date(45000.5),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert_eq!(candidate.native_query_id(), source.native_query_id);
        equal_image(candidate.before_bytes(), &before);
        equal_image(candidate.after_bytes(), &expected);
        match (kind, candidate.source_observations()) {
            (0, NativeQueryRelationalReplacementSources::SourceFree) => {}
            (
                1..=3,
                NativeQueryRelationalReplacementSources::Single {
                    native_id,
                    definition_page,
                    ..
                },
            ) => {
                assert_eq!((native_id, definition_page), source.identities[0]);
            }
            _ => panic!(
                "the actual proposed body must retain genuine source absence or one physical source"
            ),
        }
    }
    let constant = parsed(ordinary(0).1);
    assert!(
        prepare_saved_query_body_replacement_candidate(
            image(&before),
            "Target",
            &original,
            &constant,
            date(45000.5),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .is_err(),
        "the old TCQR3 candidate profile remains closed to selected joined definitions"
    );
}

#[test]
fn actual_update_selected_source_becomes_joined_with_all_occurrences_and_full_readback() {
    let source = relational::source(relational::Case::DistinctTables);
    let selected = relational::after(&source.before, source.native_query_id, joined());
    let (body, text) = ordinary(2);
    let before = raw::after(&selected, source.native_query_id, body, date(4.5));
    let expected = raw::after(
        &before,
        source.native_query_id,
        raw::Body::RelationalSelect(joined()),
        date(45000.5),
    );
    let candidate = prepare_saved_query_relational_replacement_candidate(
        image(&before),
        "Target",
        &parsed(text),
        &parsed(JOINED),
        date(45000.5),
        ParseLimits::default(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(candidate.native_query_id(), source.native_query_id);
    equal_image(candidate.before_bytes(), &before);
    equal_image(candidate.after_bytes(), &expected);
    let NativeQueryRelationalReplacementSources::Relational {
        occurrences,
        projected_native_bindings,
    } = candidate.source_observations()
    else {
        panic!("actual relational body must retain all source observations");
    };
    assert_eq!(occurrences.len(), 2);
    for (actual, expected) in occurrences.iter().zip(source.identities) {
        assert_eq!((actual.native_id(), actual.definition_page()), expected);
    }
    let projected: Vec<_> = projected_native_bindings
        .iter()
        .map(|value| value.map(|binding| (binding.occurrence(), binding.native_number())))
        .collect();
    assert_eq!(projected, [Some((0, 0)), Some((1, 1))]);
}

#[test]
fn stale_original_external_source_cancellation_and_independent_pools_never_return_a_candidate() {
    let source = relational::source(relational::Case::DistinctTables);
    let before = relational::after(&source.before, source.native_query_id, joined());
    let original = parsed(JOINED);
    let proposed = parsed(ordinary(0).1);
    assert!(matches!(
        prepare_saved_query_relational_replacement_candidate(
            image(&before),
            "Target",
            &parsed("SELECT 42 AS [Answer]"),
            &proposed,
            date(45000.5),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| false,
        ),
        Err(Error::OriginalChanged)
    ));
    let external = parsed(
        "SELECT [l].[Id] FROM [foreign.accdb].Items AS [l] INNER JOIN [Changes] AS [r] ON [l].[Id] = [r].[Id]",
    );
    assert!(matches!(
        prepare_saved_query_relational_replacement_candidate(
            image(&before),
            "Target",
            &original,
            &external,
            date(45000.5),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| false,
        ),
        Err(Error::Unsupported)
    ));
    assert!(matches!(
        prepare_saved_query_relational_replacement_candidate(
            image(&before),
            "Target",
            &original,
            &proposed,
            date(45000.5),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| true,
        ),
        Err(Error::Native(InspectError::Cancelled))
    ));
    assert!(matches!(
        prepare_saved_query_relational_replacement_candidate(
            image(&before),
            "Target",
            &original,
            &proposed,
            date(45000.5),
            ParseLimits::default(),
            &mut ResourceBudget::new(0, 0, 0),
            &mut budget(),
            &|| false,
        ),
        Err(Error::Native(InspectError::Limit(_)))
    ));
    assert!(matches!(
        prepare_saved_query_relational_replacement_candidate(
            image(&before),
            "Target",
            &original,
            &proposed,
            date(45000.5),
            ParseLimits::default(),
            &mut budget(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false,
        ),
        Err(Error::Metadata(crate::SavedReadError::Limit(_)))
    ));
}
