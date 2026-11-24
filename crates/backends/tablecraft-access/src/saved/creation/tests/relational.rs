//! Exact SQL models consume independent distinct-table and self-join native images.
use super::{at, budget, image, options};
use crate::SavedReadError;
use crate::saved::creation::{
    SavedRelationalSelectQueryCandidateError,
    prepare_saved_relational_select_query_creation_candidate,
};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::parse_query;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    relational_select as raw, select,
};

#[test]
fn qualified_relations_and_source_free_parameter_keep_complete_independent_images_and_bindings() {
    for case in [raw::Case::DistinctTables, raw::Case::SelfJoin] {
        let source = raw::source(case);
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
            kind: 1,
            condition: "([l].[Id] = [r].[Id])",
        }];
        let parameters = [select::Parameter {
            name: "Prompt",
            native_type: 4,
            length: None,
        }];
        let projections = [
            select::Projection {
                expression: "[Prompt]",
                alias: Some("Input"),
            },
            select::Projection {
                expression: "[l].[Id]",
                alias: Some("LeftId"),
            },
            select::Projection {
                expression: "[r].[Score]",
                alias: Some("RightScore"),
            },
        ];
        let sorts = [select::Sort {
            expression: "[LeftId]",
            direction: Some("D"),
        }];
        let expected = raw::after(
            &source.before,
            source.native_query_id,
            raw::Request {
                destination: "Created",
                tables: &tables,
                joins: &joins,
                flags: 0,
                top: None,
                parameters: &parameters,
                projections: &projections,
                selection: Some("([r].[Score] >= 20)"),
                group_by: &[],
                having: None,
                order_by: &sorts,
                captured_at: at(),
            },
        );
        let text = format!(
            "PARAMETERS [Prompt] INTEGER; \
             SELECT [Prompt] AS [Input], [l].[Id] AS [LeftId], [r].[Score] AS [RightScore] \
             FROM [{}] AS [l] INNER JOIN [{}] AS [r] ON [l].[Id] = [r].[Id] \
             WHERE [r].[Score] >= 20 ORDER BY [LeftId] DESC;",
            source.tables[0], source.tables[1]
        );
        let parsed = parse_query(&text, Default::default()).unwrap();
        let candidate = prepare_saved_relational_select_query_creation_candidate(
            image(&source.before),
            parsed.query(),
            options("Created"),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert_eq!(candidate.before_bytes(), source.before);
        assert_eq!(candidate.after_bytes(), expected);
        assert_eq!(candidate.native_query_id(), source.native_query_id);
        assert_eq!(
            candidate
                .source_occurrences()
                .iter()
                .map(|source| (source.native_id(), source.definition_page()))
                .collect::<Vec<_>>(),
            source.identities
        );
        assert_eq!(
            candidate
                .projected_native_bindings()
                .iter()
                .map(|binding| { binding.map(|field| (field.occurrence(), field.native_number())) })
                .collect::<Vec<_>>(),
            [None, Some((0, 0)), Some((1, 1))]
        );
    }
}

#[test]
fn bare_field_parameter_collision_checks_every_occurrence_before_parameter_fallback() {
    for case in [raw::Case::DistinctTables, raw::Case::SelfJoin] {
        let source = raw::source(case);
        let text = format!(
            "PARAMETERS [Id] LONG; SELECT [Id] FROM [{}] AS [l] \
             INNER JOIN [{}] AS [r] ON [l].[Id] = [r].[Id];",
            source.tables[0], source.tables[1]
        );
        let parsed = parse_query(&text, Default::default()).unwrap();
        let result = prepare_saved_relational_select_query_creation_candidate(
            image(&source.before),
            parsed.query(),
            options("Created"),
            &mut budget(),
            &mut budget(),
            &|| false,
        );
        assert!(matches!(
            result,
            Err(SavedRelationalSelectQueryCandidateError::Unsupported)
        ));
    }
}

#[test]
fn aliases_external_sources_and_independent_pools_remain_refusals_without_candidate_authority() {
    let source = raw::source(raw::Case::DistinctTables);
    for text in [
        "SELECT a.Id FROM Items AS a INNER JOIN Changes AS a ON a.Id=a.Id",
        "SELECT l.Id FROM Items AS l INNER JOIN Changes AS r ON l.Id=r.Id IN 'closed.accdb'",
    ] {
        let parsed = parse_query(text, Default::default()).unwrap();
        let result = prepare_saved_relational_select_query_creation_candidate(
            image(&source.before),
            parsed.query(),
            options("Created"),
            &mut budget(),
            &mut budget(),
            &|| false,
        );
        assert!(matches!(
            result,
            Err(SavedRelationalSelectQueryCandidateError::Unsupported)
        ));
    }
    let parsed = parse_query(
        "SELECT l.Id FROM Items AS l INNER JOIN Changes AS r ON l.Id=r.Id",
        Default::default(),
    )
    .unwrap();
    for (mut native, mut syntax) in [
        (ResourceBudget::new(0, 0, 0), budget()),
        (budget(), ResourceBudget::new(0, 0, 0)),
    ] {
        assert!(
            prepare_saved_relational_select_query_creation_candidate(
                image(&source.before),
                parsed.query(),
                options("Created"),
                &mut native,
                &mut syntax,
                &|| false,
            )
            .is_err()
        );
    }
    assert!(matches!(
        prepare_saved_relational_select_query_creation_candidate(
            image(&source.before),
            parsed.query(),
            options("Created"),
            &mut budget(),
            &mut budget(),
            &|| true,
        ),
        Err(SavedRelationalSelectQueryCandidateError::Metadata(
            SavedReadError::Cancelled
        ))
    ));
}
