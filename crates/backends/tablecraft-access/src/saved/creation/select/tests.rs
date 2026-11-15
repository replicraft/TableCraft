//! Actual SQL models against literal native rows and complete independent images.
mod planning;
use super::*;
use crate::saved::declaration;
use std::io::Cursor;
use tablecraft_core::values::LegacyDateTime;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, select as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(55000),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn options() -> SavedQueryCreationOptions<'static> {
    SavedQueryCreationOptions {
        destination: "Created",
        captured_at: date(),
        limits: ParseLimits::default(),
    }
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

#[test]
fn combined_clauses_and_parameter_synonyms_keep_full_native_images() {
    let parsed = parse_query(
        "PARAMETERS Floor INTEGER, Blob IMAGE, [P!Q] CHAR(7); \
         SELECT DISTINCT TOP 25 PERCENT p.Id AS Bucket, Sum(p.Score) AS Total \
         FROM Items AS p WHERE p.Score >= Floor GROUP BY p.Id \
         HAVING Sum(p.Score) > 0 ORDER BY Total DESC, Bucket;",
        ParseLimits::default(),
    )
    .unwrap();
    let projections = [
        raw::Projection {
            expression: "[p].[Id]",
            alias: Some("Bucket"),
        },
        raw::Projection {
            expression: "Sum([p].[Score])",
            alias: Some("Total"),
        },
    ];
    let parameters = [
        raw::Parameter {
            name: "Floor",
            native_type: 4,
            length: None,
        },
        raw::Parameter {
            name: "Blob",
            native_type: 11,
            length: None,
        },
        raw::Parameter {
            name: "[P!Q]",
            native_type: 10,
            length: Some(7),
        },
    ];
    let sorts = [
        raw::Sort {
            expression: "[Total]",
            direction: Some("D"),
        },
        raw::Sort {
            expression: "[Bucket]",
            direction: None,
        },
    ];
    let mut expected = request(&projections);
    expected.source_alias = Some("p");
    expected.parameters = &parameters;
    expected.flags = 50;
    expected.top = Some("25");
    expected.selection = Some("([p].[Score] >= [Floor])");
    expected.group_by = &["[p].[Id]"];
    expected.having = Some("(Sum([p].[Score]) > 0)");
    expected.order_by = &sorts;
    for case in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::MissingStorage,
    ] {
        let source = raw::source(case, expected);
        let candidate = prepare_saved_select_query_creation_candidate(
            image(&source.before),
            parsed.query(),
            options(),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert_eq!(candidate.before_bytes(), source.before);
        assert_eq!(candidate.candidate_bytes(), source.expected);
        assert_eq!(candidate.native_query_id(), source.native_query_id);
        assert_eq!(candidate.projected_native_numbers(), &[Some(0), None]);
        // A successful factory has already read back the real native declaration
        // and compared ordered parameter families plus the complete statement.
        assert_eq!(parsed.query().parameters[0].data_type.name, "INTEGER");
        assert_eq!(parsed.query().parameters[1].data_type.name, "IMAGE");
        assert_eq!(parsed.query().parameters[2].data_type.name, "CHAR");
    }
}

#[test]
fn mixed_wildcards_and_inert_failure_expression_do_not_scan_or_expand_source_rows() {
    let parsed = parse_query(
        "SELECT TOP 1 *, p.Id AS [First], p.Score / 0 AS Later, p.* FROM Items AS p",
        ParseLimits::default(),
    )
    .unwrap();
    let projections = [
        raw::Projection {
            expression: "*",
            alias: None,
        },
        raw::Projection {
            expression: "[p].[Id]",
            alias: Some("First"),
        },
        raw::Projection {
            expression: "([p].[Score] / 0)",
            alias: Some("Later"),
        },
        raw::Projection {
            expression: "[p].*",
            alias: None,
        },
    ];
    let mut expected = request(&projections);
    expected.source_alias = Some("p");
    expected.flags = 16;
    expected.top = Some("1");
    let source = raw::source(Case::GeneratedPrimary, expected);
    let candidate = prepare_saved_select_query_creation_candidate(
        image(&source.before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(candidate.before_bytes(), source.before);
    assert_eq!(candidate.candidate_bytes(), source.expected);
    assert_eq!(
        candidate.projected_native_numbers(),
        &[None, Some(0), None, None]
    );
}

#[test]
fn unsupported_sources_subqueries_and_unqualified_parameter_types_do_not_publish_candidates() {
    let before = raw::before(Case::Ordinary);
    for sql in [
        "SELECT 1 AS Answer",
        "SELECT TOP 0 Id FROM Items",
        "SELECT DISTINCT TOP 0 Id FROM Items",
        "SELECT DISTINCTROW TOP 0 PERCENT Id FROM Items",
        "SELECT Id FROM Items IN 'external.accdb'",
        "SELECT p.Id FROM Items AS p INNER JOIN Items AS q ON p.Id=q.Id",
        "SELECT (SELECT 1) AS Answer FROM Items",
        "SELECT Id INTO Copied FROM Items",
        "PARAMETERS P BIGINT; SELECT Id FROM Items",
        "PARAMETERS P DECIMAL(12,4); SELECT Id FROM Items",
        "PARAMETERS P DATETIMEEXTENDED; SELECT Id FROM Items",
        "PARAMETERS P MEMO; SELECT Id FROM Items",
    ] {
        let parsed = parse_query(sql, ParseLimits::default()).unwrap();
        let result = prepare_saved_select_query_creation_candidate(
            image(&before),
            parsed.query(),
            options(),
            &mut budget(),
            &mut budget(),
            &|| false,
        );
        assert!(
            matches!(result, Err(SavedSelectQueryCandidateError::Unsupported)),
            "{sql}"
        );
    }
    assert_eq!(before, raw::before(Case::Ordinary));
}

#[test]
fn readback_normalizes_only_qualified_parameter_families_and_keeps_statement_exact() {
    let mut pool = budget();
    let mut context = Context::new(&mut pool, &|| false, ParseLimits::default());
    let original = parse_query(
        "PARAMETERS P INTEGER; SELECT Id FROM Items ORDER BY Score DESC",
        Default::default(),
    )
    .unwrap();
    let canonical = parse_query(
        "PARAMETERS P LONG; SELECT Id FROM Items ORDER BY Score DESC",
        Default::default(),
    )
    .unwrap();
    assert!(declaration::matches(original.query(), canonical.query(), &mut context).unwrap());
    let changed = parse_query(
        "PARAMETERS P LONG; SELECT Id FROM Items ORDER BY Score",
        Default::default(),
    )
    .unwrap();
    assert!(!declaration::matches(original.query(), changed.query(), &mut context).unwrap());

    for (left, right) in [
        ("BINARY", "IMAGE"),
        ("MEMO", "MEMO"),
        ("TEXT(7)", "TEXT(8)"),
    ] {
        let left = parse_query(
            &format!("PARAMETERS P {left}; SELECT Id FROM Items"),
            Default::default(),
        )
        .unwrap();
        let right = parse_query(
            &format!("PARAMETERS P {right}; SELECT Id FROM Items"),
            Default::default(),
        )
        .unwrap();
        assert!(!declaration::matches(left.query(), right.query(), &mut context).unwrap());
    }
}

#[test]
fn cancellation_and_each_paid_pool_refuse_before_returning_a_candidate() {
    let before = raw::before(Case::Ordinary);
    let parsed = parse_query("SELECT Id FROM Items", ParseLimits::default()).unwrap();
    let cancelled = prepare_saved_select_query_creation_candidate(
        image(&before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| true,
    );
    assert!(matches!(
        cancelled,
        Err(SavedSelectQueryCandidateError::Metadata(
            SavedReadError::Cancelled
        ))
    ));
    let exhausted_syntax = prepare_saved_select_query_creation_candidate(
        image(&before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut ResourceBudget::new(0, 0, 0),
        &|| false,
    );
    assert!(matches!(
        exhausted_syntax,
        Err(SavedSelectQueryCandidateError::Metadata(
            SavedReadError::Limit(_)
        ))
    ));
    let exhausted_native = prepare_saved_select_query_creation_candidate(
        image(&before),
        parsed.query(),
        options(),
        &mut ResourceBudget::new(0, 0, 0),
        &mut budget(),
        &|| false,
    );
    assert!(matches!(
        exhausted_native,
        Err(SavedSelectQueryCandidateError::Construction(
            QueryCreationError::Inspect(InspectError::Limit(_))
        ))
    ));
    assert_eq!(before, raw::before(Case::Ordinary));
}

#[test]
fn declared_parameter_projection_respects_real_source_column_precedence() {
    for (sql, name, expression, number) in [
        (
            "PARAMETERS P LONG; SELECT P AS Answer FROM Items",
            "P",
            "[P]",
            None,
        ),
        (
            "PARAMETERS Id LONG; SELECT Id AS Answer FROM Items",
            "Id",
            "[Id]",
            Some(0),
        ),
    ] {
        let parsed = parse_query(sql, ParseLimits::default()).unwrap();
        let projections = [raw::Projection {
            expression,
            alias: Some("Answer"),
        }];
        let parameters = [raw::Parameter {
            name,
            native_type: 4,
            length: None,
        }];
        let mut expected = request(&projections);
        expected.parameters = &parameters;
        let source = raw::source(Case::Ordinary, expected);
        let candidate = prepare_saved_select_query_creation_candidate(
            image(&source.before),
            parsed.query(),
            options(),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert_eq!(candidate.before_bytes(), source.before);
        assert_eq!(candidate.candidate_bytes(), source.expected);
        assert_eq!(candidate.projected_native_numbers(), &[number]);
    }
}
