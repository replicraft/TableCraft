//! Canonical new payload proof is separate from preserved legacy-source admission.
use super::MemoProof;
use crate::{NativeImage, QueryCreationError, inspect_table_schema};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, memo, select as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(59120),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

#[test]
fn new_after_reserved_descriptor_and_cross_value_row_reuse_fail_actual_private_proof() {
    let expression = format!("'{}'", "P".repeat(2100));
    let projections = [
        raw::Projection {
            expression: &expression,
            alias: Some("First"),
        },
        raw::Projection {
            expression: &expression,
            alias: Some("Second"),
        },
    ];
    let source = raw::source(
        Case::Ordinary,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &projections,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
        },
    );
    let observed = memo::expressions(&source.expected, source.native_query_id);
    assert_eq!(observed.len(), 2);
    assert_ne!(observed[0].references[0], observed[1].references[0]);
    let before = image(&source.before);
    let schema = inspect_table_schema(
        &mut before.reader(),
        before.catalog().catalog().scope(),
        "MSysQueries",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let valid = image(&source.expected);
    let mut proof = MemoProof::new(&before, &valid, &schema);
    for row in &observed {
        proof
            .cell(
                &source.expected[row.descriptor.start..row.descriptor.end],
                &expression,
                &mut budget(),
                &|| false,
            )
            .unwrap();
    }
    proof.finish(&mut budget(), &|| false).unwrap();

    for fault in 0..2 {
        // NO_CLONE: Each fault owns a writable complete AFTER while the valid
        // independent image and immutable BEFORE remain available for proof.
        let mut bytes = source.expected.clone();
        if fault == 0 {
            bytes[observed[0].descriptor.start + 8] = 1;
        } else {
            bytes[observed[1].descriptor.start + 4..observed[1].descriptor.start + 8]
                .copy_from_slice(&observed[0].references[0].to_le_bytes());
        }
        // These changes remain natively capturable; the operation's canonical
        // emitted-payload proof must refuse them without changing old inputs.
        let after = image(&bytes);
        let mut proof = MemoProof::new(&before, &after, &schema);
        if fault == 0 {
            assert!(matches!(
                proof.cell(
                    &bytes[observed[0].descriptor.start..observed[0].descriptor.end],
                    &expression,
                    &mut budget(),
                    &|| false
                ),
                Err(QueryCreationError::Preservation)
            ));
        } else {
            for row in &observed {
                proof
                    .cell(
                        &bytes[row.descriptor.start..row.descriptor.end],
                        &expression,
                        &mut budget(),
                        &|| false,
                    )
                    .unwrap();
            }
            assert!(matches!(
                proof.finish(&mut budget(), &|| false),
                Err(QueryCreationError::Preservation)
            ));
        }
    }
}
