//! Fresh independent proof must reject readable semantic and complement changes.
use super::verify;
use crate::{
    NativeImage, QueryCreationError, SelectQueryDistinct, SelectQueryPredicate,
    SelectQueryProjection, SelectQueryReplacementDefinition, SelectQuerySource, SelectQuerySpec,
    queries::creation::source_identity::QuerySourceIdentity,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement as raw, select,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(59100),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn request<'a>(projections: &'a [select::Projection<'a>]) -> select::Request<'a> {
    select::Request {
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
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

#[test]
fn readable_wrong_role_payload_creation_date_and_unrelated_data_each_fail_fresh_proof() {
    let previous = [select::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let replacement = [select::Projection {
        expression: "[Score] + 2",
        alias: Some("Added"),
    }];
    let updated = LegacyDateTime::from_ole_days(45000.25).unwrap();
    let source = raw::source(
        Case::Ordinary,
        request(&previous),
        request(&replacement),
        updated,
    );
    let projections = [SelectQueryProjection::Expression {
        expression: "[Score] + 2",
        alias: Some("Added"),
    }];
    let definition = SelectQueryReplacementDefinition::capture(
        "Target",
        SelectQuerySpec {
            source: SelectQuerySource {
                table: "Items",
                alias: None,
            },
            predicate: SelectQueryPredicate {
                distinct: SelectQueryDistinct::All,
                top: None,
            },
            parameters: &[],
            projections: &projections,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
        },
        updated,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let selected = QuerySourceIdentity {
        native_id: 7,
        definition: 7,
        numbers: vec![None],
    };
    let before = image(&source.before);
    verify(
        &before,
        &image(&source.expected),
        &definition,
        &selected,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    for kind in 0..3 {
        // NO_CLONE: Each independent fault case mutates its own complete raw
        // AFTER while retaining the literal oracle and BEFORE for exact proof.
        let mut altered = source.expected.clone();
        match kind {
            0 => {
                let expression: Vec<u8> = "[Score] + 2"
                    .encode_utf16()
                    .flat_map(u16::to_le_bytes)
                    .collect();
                let offsets: Vec<_> = altered
                    .windows(expression.len())
                    .enumerate()
                    .filter_map(|(offset, bytes)| (bytes == expression).then_some(offset))
                    .collect();
                assert_eq!(offsets.len(), 1);
                altered[offsets[0] + expression.len() - 2] = b'3';
            }
            1 => {
                let page = 4 * 4096;
                let count = usize::from(u16::from_le_bytes(
                    altered[page + 12..page + 14].try_into().unwrap(),
                ));
                let mut found = false;
                for slot in 0..count {
                    let at = page + 14 + 2 * slot;
                    let row = page
                        + usize::from(u16::from_le_bytes(altered[at..at + 2].try_into().unwrap()));
                    let id = i32::from_le_bytes(altered[row + 2..row + 6].try_into().unwrap());
                    if id == source.native_query_id {
                        altered[row + 12..row + 20]
                            .copy_from_slice(&100.5_f64.to_bits().to_le_bytes());
                        found = true;
                    }
                }
                assert!(found);
            }
            2 => {
                let page = 8 * 4096;
                let row = page
                    + usize::from(u16::from_le_bytes(
                        altered[page + 14..page + 16].try_into().unwrap(),
                    ));
                assert_eq!(&altered[row + 6..row + 10], &10_i32.to_le_bytes());
                altered[row + 6..row + 10].copy_from_slice(&11_i32.to_le_bytes());
            }
            _ => unreachable!(),
        }
        // Every fault remains a genuinely readable native image; refusal is
        // demanded from fresh requested-role/preservation proof, not raw framing.
        let altered = image(&altered);
        assert!(matches!(
            verify(
                &before,
                &altered,
                &definition,
                &selected,
                &mut budget(),
                &|| false
            ),
            Err(QueryCreationError::Preservation)
        ));
    }
}
