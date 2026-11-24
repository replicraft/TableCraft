//! Independent literal UPDATE output and readable preservation faults.
use super::verify_definition;
use crate::{
    NativeImage, QueryCreationError, QueryDefinitionReplacementBody,
    QueryDefinitionReplacementDefinition, UpdateQueryAssignment, UpdateQuerySpec,
    queries::creation::source_identity::QuerySourceIdentity,
    table::mutation::query_creation::replacement::body::Body,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement::definition as raw, select, update,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(59300),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn request<'a>(assignments: &'a [update::Assignment<'a>]) -> update::Request<'a> {
    update::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: Some("[Id] >= 2"),
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

#[test]
fn fresh_update_body_proof_rejects_readable_assignment_family_date_and_complement_faults() {
    let previous = [update::Assignment {
        target: "[Score]",
        expression: "[Score] + 1",
    }];
    let replacement = [update::Assignment {
        target: "[Score]",
        expression: "[Score] + 2",
    }];
    let wrong_assignment = [update::Assignment {
        target: "[Score]",
        expression: "[Score] + 3",
    }];
    let projection = [select::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let read_body = select::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections: &projection,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    };
    let updated = LegacyDateTime::from_ole_days(45000.25).unwrap();
    let assignments = [UpdateQueryAssignment {
        target: "[Score]",
        expression: "[Score] + 2",
    }];
    let definition = QueryDefinitionReplacementDefinition::capture_update(
        "Target",
        UpdateQuerySpec {
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: &assignments,
            selection: Some("[Id] >= 2"),
        },
        updated,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let QueryDefinitionReplacementBody::Update(declaration) = definition.body() else {
        panic!("captured UPDATE declaration changed family");
    };
    let selected = QuerySourceIdentity {
        native_id: 7,
        definition: 7,
        numbers: vec![],
    };
    for previous_body in [
        raw::Body::Select(read_body),
        raw::Body::Update(request(&previous)),
    ] {
        let source = raw::source(
            Case::Ordinary,
            previous_body,
            raw::Body::Update(request(&replacement)),
            updated,
        );
        let before = image(&source.before);
        verify_definition(
            &before,
            &image(&source.expected),
            Body::Update(declaration),
            &selected,
            &mut budget(),
            &|| false,
        )
        .unwrap();

        let wrong_expression = raw::after(
            &source.before,
            source.native_query_id,
            raw::Body::Update(request(&wrong_assignment)),
            updated,
        );
        let wrong_family = raw::after(
            &source.before,
            source.native_query_id,
            raw::Body::Select(read_body),
            updated,
        );
        let mut wrong_date = source.expected.clone();
        // Literal catalog layout belongs to the independent raw fixture. Locate
        // the actual target ID instead of assuming its catalog slot.
        let page = 4 * 4096;
        let count = usize::from(u16::from_le_bytes(
            wrong_date[page + 12..page + 14].try_into().unwrap(),
        ));
        let mut found = false;
        for slot in 0..count {
            let at = page + 14 + 2 * slot;
            let row = page
                + usize::from(u16::from_le_bytes(
                    wrong_date[at..at + 2].try_into().unwrap(),
                ));
            let id = i32::from_le_bytes(wrong_date[row + 2..row + 6].try_into().unwrap());
            if id == source.native_query_id {
                wrong_date[row + 12..row + 20].copy_from_slice(&100.5_f64.to_bits().to_le_bytes());
                found = true;
            }
        }
        assert!(found);

        let mut wrong_user_data = source.expected.clone();
        let page = 8 * 4096;
        let row = page
            + usize::from(u16::from_le_bytes(
                wrong_user_data[page + 14..page + 16].try_into().unwrap(),
            ));
        assert_eq!(&wrong_user_data[row + 6..row + 10], &10_i32.to_le_bytes());
        wrong_user_data[row + 6..row + 10].copy_from_slice(&11_i32.to_le_bytes());

        for altered in [wrong_expression, wrong_family, wrong_date, wrong_user_data] {
            // Native framing is readable; the owning fresh proof must reject
            // requested-body or literal-complement changes independently.
            let altered = image(&altered);
            assert!(matches!(
                verify_definition(
                    &before,
                    &altered,
                    Body::Update(declaration),
                    &selected,
                    &mut budget(),
                    &|| false,
                ),
                Err(QueryCreationError::Preservation)
            ));
        }
    }
}
