//! Actual SQL-owned UPDATE bodies against independent complete native images.
use super::{
    SavedUpdateQueryCandidateError as Error, prepare_saved_update_query_creation_candidate,
    readback,
};
use crate::saved::{context::Context, creation::SavedQueryCreationOptions, declaration};
use std::io::Cursor;
use tablecraft_ace::{NativeImage, NativeUpdateQueryCreationCandidate};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, ParsedQuery, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, update as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn options() -> SavedQueryCreationOptions<'static> {
    SavedQueryCreationOptions {
        destination: "CreatedUpdate",
        captured_at: date(),
        limits: ParseLimits::default(),
    }
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(61600),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn parsed(sql: &str) -> ParsedQuery {
    parse_query(sql, ParseLimits::default()).unwrap()
}

fn check(source: &raw::Source, query: &ParsedQuery) -> NativeUpdateQueryCreationCandidate {
    let candidate = prepare_saved_update_query_creation_candidate(
        image(&source.before),
        query.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(candidate.before_bytes(), source.before);
    assert_eq!(candidate.candidate_bytes(), source.expected);
    assert_eq!(candidate.native_query_id(), source.native_query_id);
    assert_eq!(candidate.source_native_id(), source.source_native_id);
    assert_eq!(
        candidate.source_definition_page(),
        source.source_definition_page
    );
    candidate
}

#[test]
fn full_ast_aliases_multiple_assignments_and_unbound_targets_match_literal_complete_images() {
    // Unknown function text is persisted inertly; this asserts no callability or
    // execution. Table2 target/RHS are likewise intentionally not source-bound.
    let query = parsed(
        "PARAMETERS [wanted] INTEGER; UPDATE [Items] AS [src] SET \
        [src].[odd:name] = NeverRunMe([wanted]), [Table2].[col1] = NULL \
        WHERE [src].[Id] >= [wanted]",
    );
    let parameters = [raw::Parameter {
        name: "wanted",
        native_type: 4,
        length: None,
    }];
    let assignments = [
        raw::Assignment {
            target: "[src].[odd:name]",
            expression: "NeverRunMe([wanted])",
        },
        raw::Assignment {
            target: "[Table2].[col1]",
            expression: "NULL",
        },
    ];
    let expected = raw::Request {
        destination: "CreatedUpdate",
        table: "Items",
        source_alias: Some("src"),
        parameters: &parameters,
        assignments: &assignments,
        selection: Some("([src].[Id] >= [wanted])"),
        captured_at: date(),
    };
    for case in [Case::Ordinary, Case::GeneratedPrimary, Case::MissingStorage] {
        let source = raw::source(case, expected);
        check(&source, &query);
    }
}

#[test]
fn unicode_prompt_reference_uses_real_memo_storage_and_control_looking_prompt_stays_literal() {
    let prompt = "新".repeat(255);
    let reference = format!("[{prompt}]");
    let sql = format!(
        "PARAMETERS [{prompt}] INT, [Forms!pick] LONG; \
        UPDATE [Items] SET [Table2].[Id] = {reference}"
    );
    let query = parsed(&sql);
    let parameters = [
        raw::Parameter {
            name: &prompt,
            native_type: 4,
            length: None,
        },
        raw::Parameter {
            name: "[Forms!pick]",
            native_type: 4,
            length: None,
        },
    ];
    let assignments = [raw::Assignment {
        target: "[Table2].[Id]",
        expression: &reference,
    }];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "CreatedUpdate",
            table: "Items",
            source_alias: None,
            parameters: &parameters,
            assignments: &assignments,
            selection: None,
            captured_at: date(),
        },
    );
    let candidate = check(&source, &query);
    assert!(candidate.candidate_bytes().len() > candidate.before_bytes().len());
}

#[test]
fn binary_declaration_aliases_normalize_but_native_families_and_statement_changes_do_not() {
    let query = parsed("PARAMETERS [small] VARBINARY, [large] IMAGE; UPDATE [Items] SET [Id]=1");
    let parameters = [
        raw::Parameter {
            name: "small",
            native_type: 9,
            length: None,
        },
        raw::Parameter {
            name: "large",
            native_type: 11,
            length: None,
        },
    ];
    let assignments = [raw::Assignment {
        target: "[Id]",
        expression: "1",
    }];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "CreatedUpdate",
            table: "Items",
            source_alias: None,
            parameters: &parameters,
            assignments: &assignments,
            selection: None,
            captured_at: date(),
        },
    );
    let candidate = check(&source, &query);
    for sql in [
        "PARAMETERS [small] LONGBINARY, [large] IMAGE; UPDATE [Items] SET [Id]=1",
        "PARAMETERS [small] VARBINARY, [large] IMAGE; UPDATE [Items] SET [Id]=2",
        "PARAMETERS [large] IMAGE, [small] VARBINARY; UPDATE [Items] SET [Id]=1",
    ] {
        let changed = parsed(sql);
        let mut syntax = budget();
        let mut context = Context::new(&mut syntax, &|| false, ParseLimits::default());
        assert!(matches!(
            readback::verify(
                candidate.candidate_bytes(),
                candidate.native_query_id(),
                CatalogScope::new(61600),
                changed.query(),
                options(),
                &mut budget(),
                &mut context
            ),
            Err(Error::Roundtrip)
        ));
    }
}

#[test]
fn unsupported_source_and_leaf_shapes_never_gain_native_candidate_authority() {
    let before = raw::before(Case::Ordinary);
    for sql in [
        "SELECT [Id] FROM [Items]",
        "UPDATE [Items], [Other] SET [Items].[Id]=1",
        "UPDATE [Items] INNER JOIN [Other] ON [Items].[Id]=[Other].[Id] SET [Items].[Id]=1",
        "UPDATE [foreign-token].[Items] SET [Id]=1",
        "UPDATE [Items] SET [Id]=(SELECT MAX([Id]) FROM [Items])",
    ] {
        let query = parsed(sql);
        assert!(
            matches!(
                prepare_saved_update_query_creation_candidate(
                    image(&before),
                    query.query(),
                    options(),
                    &mut budget(),
                    &mut budget(),
                    &|| false,
                ),
                Err(Error::Unsupported)
            ),
            "{sql}"
        );
    }
}

#[test]
fn independent_native_and_syntax_pools_and_cancellation_refuse_without_a_candidate() {
    let before = raw::before(Case::Ordinary);
    let query = parsed("UPDATE [Items] SET [Id]=1");
    assert!(
        prepare_saved_update_query_creation_candidate(
            image(&before),
            query.query(),
            options(),
            &mut budget(),
            &mut budget(),
            &|| true
        )
        .is_err()
    );
    assert!(
        prepare_saved_update_query_creation_candidate(
            image(&before),
            query.query(),
            options(),
            &mut ResourceBudget::new(0, 0, 0),
            &mut budget(),
            &|| false
        )
        .is_err()
    );
    assert!(
        prepare_saved_update_query_creation_candidate(
            image(&before),
            query.query(),
            options(),
            &mut budget(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        )
        .is_err()
    );
    let left = parsed("PARAMETERS [P] INT; UPDATE [Items] SET [Id]=[P]");
    let right = parsed("PARAMETERS [P] LONG; UPDATE [Items] SET [Id]=[P]");
    let mut syntax = budget();
    let mut context = Context::new(&mut syntax, &|| false, ParseLimits::default());
    assert!(declaration::matches(left.query(), right.query(), &mut context).unwrap());
    assert_eq!(image(&before).as_bytes(), before);
}
