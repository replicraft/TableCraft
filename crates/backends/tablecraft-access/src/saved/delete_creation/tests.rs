//! Full DELETE model lowering compared with independent complete native images.
use super::{
    SavedDeleteQueryCandidateError as Error, prepare_saved_delete_query_creation_candidate,
    readback,
};
use crate::saved::{
    context::Context,
    creation::{
        SavedQueryCreationError, SavedQueryCreationOptions, SavedQueryCreationPlan,
        prepare_saved_query_creation,
    },
};
use std::io::Cursor;
use tablecraft_ace::NativeImage;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as raw, local_select::Case, select,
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
        CatalogScope::new(62490),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn options() -> SavedQueryCreationOptions<'static> {
    SavedQueryCreationOptions {
        destination: "CreatedDelete",
        captured_at: date(),
        limits: ParseLimits::default(),
    }
}

#[test]
fn complete_alias_target_modes_and_semantic_parameter_aliases_match_independent_images() {
    let parameters = [
        select::Parameter {
            name: "Floor",
            native_type: 4,
            length: None,
        },
        select::Parameter {
            name: "Short",
            native_type: 9,
            length: None,
        },
        select::Parameter {
            name: "Long",
            native_type: 11,
            length: None,
        },
        select::Parameter {
            name: "Label",
            native_type: 10,
            length: Some(3),
        },
    ];
    let targets = ["[src].*", "[Unbound].*"];
    for (mode, sql) in [
        (
            None,
            "PARAMETERS [Floor] INTEGER, [Short] VARBINARY, [Long] IMAGE, [Label] CHAR(3); DELETE DISTINCTROW FROM [Items] AS [src] WHERE NeverRunMe([Floor]) > 0",
        ),
        (
            Some(targets.as_slice()),
            "PARAMETERS [Floor] INTEGER, [Short] VARBINARY, [Long] IMAGE, [Label] CHAR(3); DELETE DISTINCTROW [src].*, [Unbound].* FROM [Items] AS [src] WHERE NeverRunMe([Floor]) > 0",
        ),
    ] {
        let parsed = parse_query(sql, ParseLimits::default())
            .unwrap_or_else(|error| panic!("refusal input {sql:?}: {error}"));
        let request = raw::Request {
            destination: "CreatedDelete",
            table: "Items",
            source_alias: Some("src"),
            parameters: &parameters,
            targets: mode,
            distinct_row: true,
            selection: Some("(NeverRunMe([Floor]) > 0)"),
            captured_at: date(),
        };
        for case in [Case::Ordinary, Case::GeneratedPrimary, Case::MissingStorage] {
            let source = raw::source(case, request);
            let candidate = prepare_saved_delete_query_creation_candidate(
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
            assert_eq!(candidate.source_native_id(), source.source_native_id);
            assert_eq!(
                candidate.source_definition_page(),
                source.source_definition_page
            );
            let plan = prepare_saved_query_creation(
                image(&source.before),
                parsed.query(),
                options(),
                &mut budget(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
            assert_eq!(plan.before_bytes(), source.before);
            assert_eq!(plan.after_bytes(), source.expected);
            assert_eq!(plan.native_query_id(), source.native_query_id);
            assert_eq!(plan.name(), "CreatedDelete");
            assert_eq!(plan.captured_at(), date());
            let SavedQueryCreationPlan::Delete(plan) = plan else {
                panic!("normal DELETE factory selected another native family");
            };
            assert_eq!(
                &plan.intent().encode(&mut budget(), &|| false).unwrap()[..8],
                b"TCQC0005"
            );
            plan.intent()
                .verify_before(&source.before, &mut budget(), &|| false)
                .unwrap();
        }
    }
}

#[test]
fn unsupported_models_and_independent_native_syntax_or_cancel_refusals_return_no_candidate() {
    let before = raw::before(Case::Ordinary);
    for sql in [
        "SELECT * FROM Items",
        "DELETE FROM [unauthorized.accdb].Items",
        "DELETE Items.* FROM Items INNER JOIN Other ON Items.Id=Other.Id",
        "PARAMETERS [Amount] DECIMAL; DELETE FROM Items",
    ] {
        let parsed = parse_query(sql, ParseLimits::default())
            .unwrap_or_else(|error| panic!("refusal input {sql:?}: {error}"));
        assert!(matches!(
            prepare_saved_delete_query_creation_candidate(
                image(&before),
                parsed.query(),
                options(),
                &mut budget(),
                &mut budget(),
                &|| false
            ),
            Err(Error::Unsupported)
        ));
        if matches!(
            parsed.query().statement,
            tablecraft_sql::query::Statement::Delete(_)
        ) {
            assert!(matches!(
                prepare_saved_query_creation(
                    image(&before),
                    parsed.query(),
                    options(),
                    &mut budget(),
                    &mut budget(),
                    &|| false,
                ),
                Err(SavedQueryCreationError::Unsupported)
            ));
        }
    }
    let parsed = parse_query("DELETE FROM Items WHERE Id > 0", ParseLimits::default()).unwrap();
    for native_empty in [false, true] {
        let mut native = if native_empty {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let mut syntax = if native_empty {
            budget()
        } else {
            ResourceBudget::new(0, 0, 0)
        };
        assert!(
            prepare_saved_delete_query_creation_candidate(
                image(&before),
                parsed.query(),
                options(),
                &mut native,
                &mut syntax,
                &|| false
            )
            .is_err()
        );
        let mut native = if native_empty {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let mut syntax = if native_empty {
            budget()
        } else {
            ResourceBudget::new(0, 0, 0)
        };
        assert!(
            prepare_saved_query_creation(
                image(&before),
                parsed.query(),
                options(),
                &mut native,
                &mut syntax,
                &|| false,
            )
            .is_err()
        );
    }
    assert!(matches!(
        prepare_saved_delete_query_creation_candidate(
            image(&before),
            parsed.query(),
            options(),
            &mut budget(),
            &mut budget(),
            &|| true
        ),
        Err(Error::Metadata(crate::SavedReadError::Cancelled))
    ));
}

#[test]
fn fresh_readback_requires_written_target_order_and_ordered_semantic_parameter_types() {
    let parameters = [
        select::Parameter {
            name: "A",
            native_type: 9,
            length: None,
        },
        select::Parameter {
            name: "B",
            native_type: 11,
            length: None,
        },
    ];
    let targets = ["[Items].*", "[Other].*"];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "CreatedDelete",
            table: "Items",
            source_alias: None,
            parameters: &parameters,
            targets: Some(&targets),
            distinct_row: false,
            selection: None,
            captured_at: date(),
        },
    );
    for sql in [
        "PARAMETERS [B] IMAGE, [A] VARBINARY; DELETE Items.*, Other.* FROM Items",
        "PARAMETERS [A] IMAGE, [B] VARBINARY; DELETE Items.*, Other.* FROM Items",
        "PARAMETERS [A] VARBINARY, [B] IMAGE; DELETE Other.*, Items.* FROM Items",
    ] {
        let parsed = parse_query(sql, ParseLimits::default())
            .unwrap_or_else(|error| panic!("refusal input {sql:?}: {error}"));
        let mut syntax = budget();
        let mut context = Context::new(&mut syntax, &|| false, ParseLimits::default());
        assert!(matches!(
            readback::verify(
                &source.expected,
                source.native_query_id,
                CatalogScope::new(62491),
                parsed.query(),
                options(),
                &mut budget(),
                &mut context,
            ),
            Err(Error::Roundtrip)
        ));
    }
}
