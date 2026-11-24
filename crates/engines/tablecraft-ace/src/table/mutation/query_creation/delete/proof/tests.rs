//! Independent readable DELETE images must satisfy exact requested roles and complement.
use super::{capture_source, verify};
use crate::{
    DeleteQueryCreationDefinition, DeleteQuerySpec, DeleteQueryTargets, NativeImage,
    QueryCreationError, table::mutation::query_creation::SourcePolicy,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as raw, local_select::Case,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62470),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

// Literal native17 fixture geometry is independent of production field offsets.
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
        let stored_id = i32::from_le_bytes(bytes[row + 2..row + 6].try_into().unwrap());
        if stored_id == native_id {
            assert!(selected.replace(row).is_none(), "duplicate raw catalog ID");
        }
    }
    selected.expect("raw appended catalog row")
}

#[test]
fn independent_delete_proof_rejects_family_type_target_date_and_user_data_faults() {
    let captured_at = LegacyDateTime::from_ole_days(-2.5).unwrap();
    let targets = ["[src].[Id]", "[Elsewhere].[Unbound]"];
    let expected = raw::Request {
        destination: "CreatedDelete",
        table: "Items",
        source_alias: Some("src"),
        parameters: &[],
        targets: Some(&targets),
        distinct_row: true,
        selection: Some("NeverRunMe([Elsewhere].[Unbound]) > 0"),
        captured_at,
    };
    let source = raw::source(Case::Ordinary, expected);
    let definition = DeleteQueryCreationDefinition::capture(
        "CreatedDelete",
        DeleteQuerySpec {
            table: "Items",
            source_alias: Some("src"),
            parameters: &[],
            targets: DeleteQueryTargets::Expressions(&targets),
            distinct_row: true,
            selection: expected.selection,
        },
        captured_at,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let before = image(&source.before);
    let selected =
        capture_source(&before, definition.declaration(), &mut budget(), &|| false).unwrap();
    // The valid AFTER is authored by the raw fixture, never a native candidate.
    verify(
        &before,
        &image(&source.expected),
        source.native_query_id,
        &definition,
        &selected,
        SourcePolicy::Fixed,
        &mut budget(),
        &|| false,
    )
    .unwrap();

    let row = catalog_row(&source.expected, source.native_query_id);
    let mut wrong_family = source.expected.clone();
    assert_eq!(&wrong_family[row + 28..row + 32], &0x20_u32.to_le_bytes());
    wrong_family[row + 28..row + 32].copy_from_slice(&0x30_u32.to_le_bytes());

    let mut wrong_type = source.expected.clone();
    let page = 10 * 4096;
    let count = usize::from(u16::from_le_bytes(
        wrong_type[page + 12..page + 14].try_into().unwrap(),
    ));
    let mut found_type = false;
    for slot in 0..count {
        let directory = page + 14 + 2 * slot;
        let row = page
            + usize::from(u16::from_le_bytes(
                wrong_type[directory..directory + 2].try_into().unwrap(),
            ));
        let stored_id = i32::from_le_bytes(wrong_type[row + 2..row + 6].try_into().unwrap());
        if stored_id == source.native_query_id && wrong_type[row + 6] == 1 {
            assert!(!found_type);
            assert_eq!(&wrong_type[row + 7..row + 9], &5_i16.to_le_bytes());
            wrong_type[row + 7..row + 9].copy_from_slice(&4_i16.to_le_bytes());
            found_type = true;
        }
    }
    assert!(found_type, "raw appended Type fragment");

    let wrong_targets = ["[src].[Score]", "[Elsewhere].[Unbound]"];
    let wrong_target = raw::after(
        &source.before,
        source.native_query_id,
        raw::Request {
            targets: Some(&wrong_targets),
            ..expected
        },
    );
    let wrong_mode = raw::after(
        &source.before,
        source.native_query_id,
        raw::Request {
            targets: None,
            ..expected
        },
    );

    let mut wrong_date = source.expected.clone();
    assert_eq!(
        &wrong_date[row + 12..row + 20],
        &captured_at.to_bits().to_le_bytes()
    );
    wrong_date[row + 12..row + 20].copy_from_slice(&100.5_f64.to_bits().to_le_bytes());

    let mut wrong_user_data = source.expected.clone();
    let page = 8 * 4096;
    let user_row = page
        + usize::from(u16::from_le_bytes(
            wrong_user_data[page + 14..page + 16].try_into().unwrap(),
        ));
    assert_eq!(
        &wrong_user_data[user_row + 6..user_row + 10],
        &10_i32.to_le_bytes()
    );
    wrong_user_data[user_row + 6..user_row + 10].copy_from_slice(&11_i32.to_le_bytes());

    for (fault, altered) in [
        ("catalog family", wrong_family),
        ("fragment type", wrong_type),
        ("ordered target expression", wrong_target),
        ("target mode", wrong_mode),
        ("DateCreate", wrong_date),
        ("unrelated user row", wrong_user_data),
    ] {
        // Every altered file remains readable; source-role or preservation proof
        // must independently reject it with the same original declaration.
        let altered = image(&altered);
        assert!(
            matches!(
                verify(
                    &before,
                    &altered,
                    source.native_query_id,
                    &definition,
                    &selected,
                    SourcePolicy::Fixed,
                    &mut budget(),
                    &|| false,
                ),
                Err(QueryCreationError::Source | QueryCreationError::Preservation)
            ),
            "accepted readable {fault} fault"
        );
    }
}
