//! Actual SQL-owner models against independently authored complete native images.
use super::*;
use crate::{SavedQueryCreationPlan, prepare_saved_query_creation};
use tablecraft_ace::{
    InspectError, NativeQueryStorageChange, QueryCreationError,
    RelationalSelectQueryCreationIntentError,
};
use tablecraft_core::{limits::Resource, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{
    ParseLimits, parse_query,
    query::{ReadBody, Statement},
};
use tablecraft_testkit::fixtures::access::saved_queries::creation::local_select as raw;

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 1_000_000, 500_000_000)
}

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(1991),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn options() -> SavedQueryCreationOptions<'static> {
    SavedQueryCreationOptions {
        destination: "Created",
        captured_at: at(),
        limits: ParseLimits::default(),
    }
}

#[test]
fn actual_direct_and_mixed_wildcard_models_keep_complete_native_images_and_order() {
    for case in [
        raw::Case::Ordinary,
        raw::Case::Nullable,
        raw::Case::Empty,
        raw::Case::GeneratedPrimary,
        raw::Case::MissingStorage,
    ] {
        let source = raw::source(
            case,
            raw::Request {
                destination: "Created",
                table: "Items",
                source_alias: Some("P"),
                captured_at: at(),
                projections: &[
                    raw::Projection {
                        expression: "[p].[Score]",
                        alias: Some("Amount"),
                    },
                    raw::Projection {
                        expression: "*",
                        alias: None,
                    },
                    raw::Projection {
                        expression: "[P].*",
                        alias: None,
                    },
                    raw::Projection {
                        expression: "[Id]",
                        alias: None,
                    },
                ],
            },
        );
        let parsed = parse_query(
            "SELECT p.Score AS Amount, *, P.*, Id FROM Items AS P",
            ParseLimits::default(),
        )
        .unwrap();
        let selected = prepare_saved_query_creation(
            image(&source.before),
            parsed.query(),
            options(),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let SavedQueryCreationPlan::Local(plan) = selected else {
            panic!("local syntax must select TCQC2");
        };
        assert_eq!(plan.before_bytes(), source.before);
        assert_eq!(plan.after_bytes(), source.expected, "{case:?}");
        assert_eq!(
            plan.intent().projected_native_numbers(),
            &[Some(1), None, None, Some(0)]
        );
        assert_eq!(plan.intent().projections().len(), 4);
        assert_eq!(plan.native_query_id(), source.native_query_id);
        if matches!(case, raw::Case::MissingStorage) {
            assert!(matches!(
                plan.storage_change(),
                NativeQueryStorageChange::Initialized { .. }
            ));
        } else {
            assert_eq!(plan.storage_change(), NativeQueryStorageChange::Existing);
        }
    }
}

#[test]
fn local_shape_refusals_remain_distinct_from_generic_relational_capture() {
    let source = raw::source(
        raw::Case::Ordinary,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            captured_at: at(),
            projections: &[raw::Projection {
                expression: "[Id]",
                alias: None,
            }],
        },
    );
    for sql in [
        "SELECT A.Id FROM Items A INNER JOIN Items B ON A.Id=B.Id",
        "SELECT Items.Id FROM Items, Items AS Other",
    ] {
        let parsed = parse_query(sql, ParseLimits::default()).unwrap();
        let Statement::Read(read) = &parsed.query().statement else {
            panic!("literal is a read");
        };
        let ReadBody::Select(select) = &read.body else {
            panic!("literal is a SELECT");
        };
        assert!(
            matches!(
                prepare(
                    image(&source.before),
                    parsed.query(),
                    select,
                    options(),
                    &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                    &mut budget(),
                    &|| false,
                ),
                Err(Error::Unsupported)
            ),
            "local family: {sql}"
        );
        let result = prepare_saved_query_creation(
            image(&source.before),
            parsed.query(),
            options(),
            &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
            &mut budget(),
            &|| false,
        );
        let error = result
            .err()
            .expect("zero native Bytes cannot capture a declaration");
        assert!(
            matches!(
                &error,
                Error::RelationalIntent(RelationalSelectQueryCreationIntentError::Native(
                    QueryCreationError::Inspect(InspectError::Limit(error))
                )) if error.resource == Resource::Bytes
            ),
            "generic native declaration capture: {sql}: {error:?}"
        );
    }
    for sql in [
        "SELECT Id FROM (SELECT Id FROM Items) AS DerivedRows",
        "SELECT Id INTO Copy FROM Items",
        "SELECT Id FROM Items IN 'foreign.accdb'",
        "SELECT Id FROM Items UNION ALL SELECT Id FROM Items",
    ] {
        let parsed = parse_query(sql, ParseLimits::default())
            .unwrap_or_else(|error| panic!("{sql}: {error}"));
        let result = prepare_saved_query_creation(
            image(&source.before),
            parsed.query(),
            options(),
            &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
            &mut budget(),
            &|| false,
        );
        assert!(matches!(result, Err(Error::Unsupported)), "{sql}");
    }
}

#[test]
fn wrong_real_source_fields_and_qualifiers_keep_native_typed_refusals() {
    let source = raw::source(
        raw::Case::Ordinary,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            captured_at: at(),
            projections: &[raw::Projection {
                expression: "[Id]",
                alias: None,
            }],
        },
    );
    for sql in [
        "SELECT Missing FROM Items",
        "SELECT Items.Id FROM Items AS P",
        "SELECT Other.* FROM Items",
        "SELECT * FROM Saved",
    ] {
        let parsed = parse_query(sql, ParseLimits::default()).unwrap();
        let result = prepare_saved_query_creation(
            image(&source.before),
            parsed.query(),
            options(),
            &mut budget(),
            &mut budget(),
            &|| false,
        );
        assert!(matches!(result, Err(Error::LocalIntent(_))), "{sql}");
    }
    let parsed = parse_query("SELECT Id FROM Items", ParseLimits::default()).unwrap();
    let refused = prepare_saved_query_creation(
        image(&source.before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| true,
    );
    assert!(matches!(
        refused,
        Err(Error::Metadata(SavedReadError::Cancelled))
    ));
}
