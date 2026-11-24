//! Independent whole-image proof controls for genuine absent and local sources.
use super::verify_complete;
use crate::{
    DeleteQuerySpec, DeleteQueryTargets, NativeImage, QueryCreationError,
    QueryDefinitionReplacementBody, QueryDefinitionReplacementDefinition,
    table::mutation::query_creation::replacement::body::Body,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete, local_select::Case, replacement::definition as raw, update,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62520),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn borrowed(definition: &QueryDefinitionReplacementDefinition) -> Body<'_> {
    match definition.body() {
        QueryDefinitionReplacementBody::Constant(body) => Body::Constant(body),
        QueryDefinitionReplacementBody::Delete(body) => Body::Delete(body),
        QueryDefinitionReplacementBody::Select(body) => Body::Select(body),
        QueryDefinitionReplacementBody::Update(body) => Body::Update(body),
    }
}

fn delete_request<'a>() -> delete::Request<'a> {
    delete::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets: Some(&["[Items].*"]),
        distinct_row: false,
        selection: Some("NeverRunMe([Unbound]) > 0"),
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

fn constant<'a>(value: i32) -> raw::Body<'a> {
    raw::Body::Constant {
        destination: "Target",
        alias: "Answer",
        value,
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

// Literal catalog layout belongs to the independent native17 raw fixture.
fn catalog_row(bytes: &[u8], native_id: i32) -> usize {
    let page = 4 * 4096;
    let count = usize::from(u16::from_le_bytes(
        bytes[page + 12..page + 14].try_into().unwrap(),
    ));
    let mut selected = None;
    for slot in 0..count {
        let directory = page + 14 + 2 * slot;
        let row = page
            + usize::from(u16::from_le_bytes(
                bytes[directory..directory + 2].try_into().unwrap(),
            ));
        let id = i32::from_le_bytes(bytes[row + 2..row + 6].try_into().unwrap());
        if id == native_id {
            assert!(
                selected.replace(row).is_none(),
                "duplicate native catalog ID"
            );
        }
    }
    selected.expect("raw target catalog row")
}

#[test]
fn complete_body_proof_rejects_source_kind_roles_dates_and_unrelated_data_changes() {
    let updated = LegacyDateTime::from_ole_days(45000.25).unwrap();
    let targets = ["[Items].*"];
    let delete_definition = QueryDefinitionReplacementDefinition::capture_delete(
        "Target",
        DeleteQuerySpec {
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: DeleteQueryTargets::Expressions(&targets),
            distinct_row: false,
            selection: Some("NeverRunMe([Unbound]) > 0"),
        },
        updated,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let constant_definition = QueryDefinitionReplacementDefinition::capture_constant(
        "Target",
        "Answer",
        42,
        updated,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    for constant_result in [false, true] {
        let (previous, replacement, definition) = if constant_result {
            (
                raw::Body::Delete(delete_request()),
                constant(42),
                &constant_definition,
            )
        } else {
            (
                constant(-7),
                raw::Body::Delete(delete_request()),
                &delete_definition,
            )
        };
        let source = raw::source(Case::Ordinary, previous, replacement, updated);
        let before = image(&source.before);
        let expected = image(&source.expected);
        let body = borrowed(definition);
        let selected = body
            .capture_source(&before, &mut budget(), &|| false)
            .unwrap();
        assert_eq!(selected.is_none(), constant_result);
        verify_complete(
            &before,
            &expected,
            body,
            selected.as_ref(),
            &mut budget(),
            &|| false,
        )
        .unwrap();

        // Use an actual local-table observation as the wrong source kind for a
        // constant, not a fabricated zero identity. Local bodies require Some.
        let actual_local = borrowed(&delete_definition)
            .capture_source(&before, &mut budget(), &|| false)
            .unwrap()
            .unwrap();
        let wrong_source = if constant_result {
            Some(&actual_local)
        } else {
            None
        };
        assert!(matches!(
            verify_complete(
                &before,
                &expected,
                body,
                wrong_source,
                &mut budget(),
                &|| false
            ),
            Err(QueryCreationError::Preservation | QueryCreationError::Source)
        ));

        let assignments = [update::Assignment {
            target: "[Score]",
            expression: "77",
        }];
        let wrong_family = raw::after(
            &source.before,
            source.native_query_id,
            raw::Body::Update(update::Request {
                destination: "Target",
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: &assignments,
                selection: None,
                captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
            }),
            updated,
        );
        let wrong_targets = ["[Items].[Score]"];
        let wrong_body = if constant_result {
            constant(43)
        } else {
            raw::Body::Delete(delete::Request {
                targets: Some(&wrong_targets),
                ..delete_request()
            })
        };
        let wrong_expression =
            raw::after(&source.before, source.native_query_id, wrong_body, updated);

        let mut wrong_date = source.expected.clone();
        let target = catalog_row(&wrong_date, source.native_query_id);
        assert_eq!(
            &wrong_date[target + 12..target + 20],
            &(-2.5_f64).to_bits().to_le_bytes()
        );
        wrong_date[target + 12..target + 20].copy_from_slice(&100.5_f64.to_bits().to_le_bytes());

        let mut wrong_user_data = source.expected.clone();
        let page = 8 * 4096;
        let row = page
            + usize::from(u16::from_le_bytes(
                wrong_user_data[page + 14..page + 16].try_into().unwrap(),
            ));
        assert_eq!(&wrong_user_data[row + 6..row + 10], &10_i32.to_le_bytes());
        wrong_user_data[row + 6..row + 10].copy_from_slice(&11_i32.to_le_bytes());

        for (fault, bytes) in [
            ("catalog/type family", wrong_family),
            ("requested literal/target expression", wrong_expression),
            ("original DateCreate", wrong_date),
            ("unrelated user row", wrong_user_data),
        ] {
            // Framing remains readable. This actual proof must reject the
            // changed role or complement under the original complete request.
            let altered = image(&bytes);
            assert!(
                matches!(
                    verify_complete(
                        &before,
                        &altered,
                        body,
                        selected.as_ref(),
                        &mut budget(),
                        &|| false,
                    ),
                    Err(QueryCreationError::Preservation | QueryCreationError::Source)
                ),
                "accepted {fault}; constant result={constant_result}",
            );
        }
    }
}
