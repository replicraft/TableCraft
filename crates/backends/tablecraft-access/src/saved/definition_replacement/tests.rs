//! Actual owned SQL models against independent cumulative native replacement images.
mod body;
mod relational;
use super::{
    SavedQueryDefinitionReplacementError as Error,
    inspect_saved_query_definition_replacement_source, prepare_saved_query_definition_replacement,
    prepare_saved_query_definition_replacement_candidate,
};
use crate::{SavedReadError, reconstruct_saved_query_inspection, saved_query_original_matches};
use std::io::Cursor;
use tablecraft_ace::{NativeImage, read_saved_query_definition};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, ParsedQuery, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement, replacement::definition as oracle, select as raw_select,
    update as raw_update,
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
        CatalogScope::new(62041),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn parsed(sql: &str) -> ParsedQuery {
    parse_query(sql, ParseLimits::default()).unwrap()
}

fn select_request<'a>(projections: &'a [raw_select::Projection<'a>]) -> raw_select::Request<'a> {
    raw_select::Request {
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

fn update_request<'a>(assignments: &'a [raw_update::Assignment<'a>]) -> raw_update::Request<'a> {
    raw_update::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
        captured_at: date(-2.5),
    }
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete image length");
    let first = actual
        .iter()
        .zip(expected)
        .position(|(left, right)| left != right);
    assert!(first.is_none(), "first differing image byte: {first:?}");
}

fn check(
    source: replacement::Source,
    original_sql: &str,
    proposed_sql: &str,
    updated: LegacyDateTime,
    flags: u32,
) {
    let original = parsed(original_sql);
    let proposed = parsed(proposed_sql);
    let observed = image(&source.before);
    assert_eq!(
        inspect_saved_query_definition_replacement_source(
            &observed,
            "Target",
            original.query(),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap(),
        source.native_query_id
    );
    let candidate = prepare_saved_query_definition_replacement_candidate(
        observed,
        "Target",
        &original,
        &proposed,
        updated,
        ParseLimits::default(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    equal_image(candidate.before_bytes(), &source.before);
    equal_image(candidate.candidate_bytes(), &source.expected);
    assert_eq!(candidate.native_query_id(), source.native_query_id);
    assert_eq!(candidate.source_native_id(), 7);
    assert_eq!(candidate.source_definition_page(), 7);
    let plan = prepare_saved_query_definition_replacement(
        image(&source.before),
        "Target",
        &original,
        &proposed,
        updated,
        ParseLimits::default(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    equal_image(plan.before_bytes(), &source.before);
    equal_image(plan.after_bytes(), &source.expected);
    assert_eq!(plan.native_query_id(), source.native_query_id);
    let encoded = plan.intent().encode(&mut budget(), &|| false).unwrap();
    assert_eq!(&encoded[..8], b"TCQR0002");
    plan.intent()
        .verify_before(&source.before, &mut budget(), &|| false)
        .unwrap();

    let saved = read_saved_query_definition(
        &mut Cursor::new(candidate.candidate_bytes()),
        CatalogScope::new(62042),
        "Target",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().flags(), flags);
    assert_eq!(saved.origin().native_id(), source.native_query_id);
    let actual =
        reconstruct_saved_query_inspection(saved, ParseLimits::default(), &mut budget(), &|| false)
            .unwrap();
    assert!(
        saved_query_original_matches(
            &proposed,
            &actual,
            ParseLimits::default(),
            &mut budget(),
            &|| false,
        )
        .unwrap()
    );
}

#[test]
fn all_family_transitions_retain_complete_models_and_semantic_parameter_aliases_without_evaluation()
{
    let old_columns = [raw_select::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let old_parameters = [raw_update::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let old_assignments = [raw_update::Assignment {
        target: "[Score]",
        expression: "[Floor]",
    }];
    let mut old_update = update_request(&old_assignments);
    old_update.parameters = &old_parameters;
    let parameters = [
        raw_update::Parameter {
            name: "Floor",
            native_type: 4,
            length: None,
        },
        raw_update::Parameter {
            name: "small",
            native_type: 9,
            length: None,
        },
        raw_update::Parameter {
            name: "large",
            native_type: 11,
            length: None,
        },
        raw_update::Parameter {
            name: "label",
            native_type: 10,
            length: Some(12),
        },
    ];
    let assignments = [
        raw_update::Assignment {
            target: "[src].[Score]",
            expression: "NeverRunMe([Floor])",
        },
        raw_update::Assignment {
            target: "[Table2].[col1]",
            expression: "NULL",
        },
    ];
    let mut update = update_request(&assignments);
    update.source_alias = Some("src");
    update.parameters = &parameters;
    update.selection = Some("([src].[Id] >= [Floor])");
    let proposed = "PARAMETERS [Floor] INT, [small] VARBINARY, [large] IMAGE, [label] CHAR(12); \
        UPDATE [Items] AS [src] SET [src].[Score] = NeverRunMe([Floor]), \
        [Table2].[col1] = NULL WHERE [src].[Id] >= [Floor]";
    for case in [Case::Ordinary, Case::Empty, Case::MissingStorage] {
        let updated = date(45000.5);
        let source = oracle::source(
            case,
            oracle::Body::Select(select_request(&old_columns)),
            oracle::Body::Update(update),
            updated,
        );
        check(source, "SELECT [Id] FROM [Items]", proposed, updated, 0x30);
        let source = oracle::source(
            case,
            oracle::Body::Update(old_update),
            oracle::Body::Update(update),
            updated,
        );
        check(
            source,
            "PARAMETERS [Floor] INTEGER; UPDATE [Items] SET [Score] = [Floor]",
            proposed,
            updated,
            0x30,
        );
    }

    let columns = [
        raw_select::Projection {
            expression: "[Items].*",
            alias: None,
        },
        raw_select::Projection {
            expression: "Sum([Score])",
            alias: Some("Total"),
        },
    ];
    let parameters = [raw_select::Parameter {
        name: "minimum",
        native_type: 4,
        length: None,
    }];
    let sorts = [raw_select::Sort {
        expression: "[Total]",
        direction: Some("D"),
    }];
    let mut select = select_request(&columns);
    select.flags = 50;
    select.top = Some("25");
    select.parameters = &parameters;
    select.selection = Some("([Score] >= [minimum])");
    select.group_by = &["[Id]"];
    select.having = Some("(Sum([Score]) > 10)");
    select.order_by = &sorts;
    let updated = date(45001.25);
    let source = oracle::source(
        Case::Nullable,
        oracle::Body::Update(old_update),
        oracle::Body::Select(select),
        updated,
    );
    check(
        source,
        "PARAMETERS [Floor] LONG; UPDATE [Items] SET [Score] = [Floor]",
        "PARAMETERS [minimum] INTEGER; SELECT DISTINCT TOP 25 PERCENT [Items].*, \
        Sum([Score]) AS [Total] FROM [Items] WHERE [Score] >= [minimum] \
        GROUP BY [Id] HAVING Sum([Score]) > 10 ORDER BY [Total] DESC",
        updated,
        0,
    );
}

#[test]
fn original_statement_parameter_family_and_order_changes_refuse_before_candidate_or_plan_publication()
 {
    let parameters = [
        raw_update::Parameter {
            name: "small",
            native_type: 9,
            length: None,
        },
        raw_update::Parameter {
            name: "large",
            native_type: 11,
            length: None,
        },
    ];
    let assignments = [raw_update::Assignment {
        target: "[Score]",
        expression: "1",
    }];
    let mut request = update_request(&assignments);
    request.parameters = &parameters;
    let source = raw_update::source(Case::Ordinary, request);
    let proposed = parsed("UPDATE [Items] SET [Score] = 2");
    for sql in [
        "PARAMETERS [small] LONGBINARY, [large] IMAGE; UPDATE [Items] SET [Score] = 1",
        "PARAMETERS [large] IMAGE, [small] BINARY; UPDATE [Items] SET [Score] = 1",
        "PARAMETERS [small] BINARY, [large] IMAGE; UPDATE [Items] SET [Score] = 3",
        "SELECT [Score] FROM [Items]",
    ] {
        let original = parsed(sql);
        assert!(matches!(
            prepare_saved_query_definition_replacement_candidate(
                image(&source.expected),
                "Target",
                &original,
                &proposed,
                date(45002.5),
                ParseLimits::default(),
                &mut budget(),
                &mut budget(),
                &|| false,
            ),
            Err(Error::OriginalChanged)
        ));
        assert!(matches!(
            prepare_saved_query_definition_replacement(
                image(&source.expected),
                "Target",
                &original,
                &proposed,
                date(45002.5),
                ParseLimits::default(),
                &mut budget(),
                &mut budget(),
                &|| false,
            ),
            Err(Error::OriginalChanged)
        ));
    }
    equal_image(image(&source.expected).as_bytes(), &source.expected);
}

#[test]
fn unsupported_models_and_independent_native_syntax_pools_never_publish_an_effect() {
    let assignments = [raw_update::Assignment {
        target: "[Score]",
        expression: "1",
    }];
    let source = raw_update::source(Case::Ordinary, update_request(&assignments));
    let original = parsed("UPDATE [Items] SET [Score] = 1");
    for sql in [
        "DELETE FROM [Items]",
        "UPDATE [Items] INNER JOIN [Other] ON [Items].[Id] = [Other].[Id] SET [Items].[Score] = 1",
        "SELECT TOP 0 [Id] FROM [Items]",
    ] {
        let proposed = parsed(sql);
        assert!(matches!(
            prepare_saved_query_definition_replacement_candidate(
                image(&source.expected),
                "Target",
                &original,
                &proposed,
                date(45003.5),
                ParseLimits::default(),
                &mut budget(),
                &mut budget(),
                &|| false,
            ),
            Err(Error::Unsupported)
        ));
        assert!(matches!(
            prepare_saved_query_definition_replacement(
                image(&source.expected),
                "Target",
                &original,
                &proposed,
                date(45003.5),
                ParseLimits::default(),
                &mut budget(),
                &mut budget(),
                &|| false,
            ),
            Err(Error::Unsupported)
        ));
    }
    let proposed = parsed("UPDATE [Items] SET [Score] = NeverRunMe([Score])");
    assert!(matches!(
        prepare_saved_query_definition_replacement_candidate(
            image(&source.expected),
            "Target",
            &original,
            &proposed,
            date(45003.5),
            ParseLimits::default(),
            &mut ResourceBudget::new(0, 0, 0),
            &mut budget(),
            &|| false,
        ),
        Err(Error::Native(_))
    ));
    assert!(matches!(
        prepare_saved_query_definition_replacement_candidate(
            image(&source.expected),
            "Target",
            &original,
            &proposed,
            date(45003.5),
            ParseLimits::default(),
            &mut budget(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false,
        ),
        Err(Error::Metadata(SavedReadError::Limit(_)))
    ));
    assert!(matches!(
        prepare_saved_query_definition_replacement_candidate(
            image(&source.expected),
            "Target",
            &original,
            &proposed,
            date(45003.5),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| true,
        ),
        Err(Error::Native(_))
    ));
    equal_image(image(&source.expected).as_bytes(), &source.expected);
}
