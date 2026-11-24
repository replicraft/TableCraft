//! Opaque bystander cells and external Memo history remain complete-image obligations.
use super::verify_preserved;
use crate::{
    DeleteQuerySpec, DeleteQueryTargets, NativeImage, QueryDefinitionReplacementBody,
    QueryDefinitionReplacementDefinition, table::mutation::query_creation::replacement::body::Body,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete,
    local_select::Case,
    replacement::{bystanders, definition as raw, metadata},
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62720),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

#[test]
fn preserved_body_proof_rejects_readable_bystander_cell_memo_map_and_user_changes() {
    let created = LegacyDateTime::from_ole_days(-2.5).unwrap();
    let updated = LegacyDateTime::from_ole_days(45000.25).unwrap();
    let targets = ["[Items].*"];
    let request = delete::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets: Some(&targets),
        distinct_row: false,
        selection: Some("NeverRunMe([Unbound]) > 0"),
        captured_at: created,
    };
    let definition = QueryDefinitionReplacementDefinition::capture_delete(
        "Target",
        DeleteQuerySpec {
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: DeleteQueryTargets::Expressions(&targets),
            distinct_row: false,
            selection: request.selection,
        },
        updated,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let QueryDefinitionReplacementBody::Delete(declaration) = definition.body() else {
        panic!("real captured DELETE declaration");
    };
    let body = Body::Delete(declaration);
    let initial = raw::source(
        Case::Ordinary,
        raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: created,
        },
        raw::Body::Delete(request),
        updated,
    );
    let first_id = initial.native_query_id + 1;
    let opaque = "SELECT [Id] FROM [Items] /* literal-only */ ".repeat(130);
    let before_bytes = bystanders::known_cohort(&initial.before, first_id, &opaque);
    let expected_bytes = raw::after(
        &before_bytes,
        initial.native_query_id,
        raw::Body::Delete(request),
        updated,
    );
    let before = image(&before_bytes);
    let expected = image(&expected_bytes);
    let source = body
        .capture_source(&before, &mut budget(), &|| false)
        .unwrap();
    assert!(source.is_some());
    verify_preserved(
        &before,
        &expected,
        body,
        source.as_ref(),
        &mut budget(),
        &|| false,
    )
    .unwrap();

    let pass_id = first_id + 4;
    let mut catalog = expected_bytes.clone();
    let row = bystanders::catalog_range(&catalog, pass_id);
    catalog[row.start + 12..row.start + 20].copy_from_slice(&99.5_f64.to_bits().to_le_bytes());

    let mut order = expected_bytes.clone();
    let row = bystanders::row_range(&order, first_id, 2);
    order[row.start + 13] ^= 1;

    let mut nullable = expected_bytes.clone();
    metadata::override_role(
        &mut nullable,
        first_id,
        2,
        metadata::Cells {
            extra: Some(Some(0)),
            ..Default::default()
        },
    );

    let mut connection = expected_bytes.clone();
    metadata::override_role(
        &mut connection,
        pass_id,
        1,
        metadata::Cells {
            name1: Some(Some("ODBC;DRIVER=OtherUnopenedProvider;")),
            ..Default::default()
        },
    );

    let descriptor = bystanders::expression_descriptor(&expected_bytes, pass_id, 1);
    let tag = u32::from_le_bytes(
        expected_bytes[descriptor.start..descriptor.start + 4]
            .try_into()
            .unwrap(),
    );
    assert_eq!(
        tag & 0xc000_0000,
        0,
        "independent payload uses chained Memo"
    );
    let reference = u32::from_le_bytes(
        expected_bytes[descriptor.start + 4..descriptor.start + 8]
            .try_into()
            .unwrap(),
    );
    let page_number = reference as usize >> 8;
    let page = page_number * 4096;
    let slot = reference as usize & 255;
    let at = page + 14 + 2 * slot;
    let chunk = page
        + usize::from(u16::from_le_bytes(
            expected_bytes[at..at + 2].try_into().unwrap(),
        ));
    let mut memo = expected_bytes.clone();
    memo[chunk + 4] ^= 1;

    let mut map = expected_bytes.clone();
    let owned = bystanders::expression_owned_map(&map);
    let at = owned.start + 5 + page_number / 8;
    assert_ne!(map[at] & (1 << (page_number % 8)), 0);
    map[at] &= !(1 << (page_number % 8));

    let mut user = expected_bytes.clone();
    let page = 8 * 4096;
    let row = page
        + usize::from(u16::from_le_bytes(
            user[page + 14..page + 16].try_into().unwrap(),
        ));
    assert_eq!(&user[row + 6..row + 10], &10_i32.to_le_bytes());
    user[row + 6..row + 10].copy_from_slice(&11_i32.to_le_bytes());

    for (fault, bytes) in [
        ("unrelated catalog date", catalog),
        ("unrelated native Order", order),
        ("unrelated NULL-versus-zero", nullable),
        ("unopened provider token", connection),
        ("unrelated Memo chunk", memo),
        ("Memo ownership map", map),
        ("unrelated user record", user),
    ] {
        let changed = image(&bytes);
        assert!(
            verify_preserved(
                &before,
                &changed,
                body,
                source.as_ref(),
                &mut budget(),
                &|| false
            )
            .is_err(),
            "accepted {fault} while the proposed target declaration stayed unchanged",
        );
    }
}
