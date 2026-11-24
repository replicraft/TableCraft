//! Independent TCAC15 literals and descriptor-only complete native images.
mod recovery;

use super::{BinaryFieldAdditionIntentError as Error, NativeBinaryFieldAdditionIntent as Intent};
use crate::{
    BinaryFieldAdditionDefinition as Definition, CreateColumn, CreateDatabaseError, InspectError,
    NativeImage, NativeUnadornedFieldAdditionIntent, UnadornedFieldAdditionDefinition,
};
use sha2::{Digest, Sha256};
use std::io::Cursor;
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::{
    declared_fields, fields, unadorned_fields as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 1_000_000, 500_000_000)
}

struct Case {
    before: Vec<u8>,
    definition: u32,
    table: &'static str,
    source: u8,
}

fn cases() -> [Case; 2] {
    let plain = declared_fields::source();
    let indexed = fields::source(fields::Case::FirstNumber);
    [
        Case {
            before: plain.bytes,
            definition: plain.definition,
            table: "Items",
            source: 1,
        },
        Case {
            before: indexed.bytes,
            definition: indexed.definition,
            table: "Table1",
            source: 2,
        },
    ]
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(64200),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn literal(case: &Case, width: u16) -> Vec<u8> {
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((case.before.len() as u64).to_le_bytes());
    digest.update(&case.before);
    raw::binary_original(
        case.before.len() as u64,
        digest.finalize().into(),
        case.table,
        case.definition,
        width,
        case.source,
    )
}

fn definition(width: usize) -> Definition {
    Definition::capture(
        CreateColumn::short_binary("Payload", width).unwrap(),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn plan(case: &Case, width: usize) -> crate::RecoverableBinaryFieldAdditionPlan {
    image(&case.before)
        .plan_recoverable_retained_binary_field_addition(
            case.table,
            definition(width),
            &mut budget(),
            &|| false,
        )
        .unwrap()
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len());
    assert_eq!(
        actual
            .iter()
            .zip(expected)
            .position(|(left, right)| left != right),
        None,
        "first different complete image byte"
    );
}

#[test]
fn explicit_binary_widths_keep_full_images_historical_nulls_and_closed_old_language() {
    for case in cases() {
        for width in [1_u16, 16, 255] {
            let expected = raw::binary_after(&case.before, case.definition, "Payload", width);
            let plan = plan(&case, usize::from(width));
            equal_image(plan.before_bytes(), &case.before);
            equal_image(plan.after_bytes(), &expected);
            assert_eq!(plan.native_number(), 2);
            assert_eq!(plan.column_id(), 2);
            assert_eq!(plan.column_count(), if case.source == 1 { 2 } else { 3 });
            assert_eq!(
                plan.definition().column().max_binary_bytes(),
                Some(usize::from(width))
            );
            let wire = literal(&case, width);
            assert_eq!(
                plan.intent().encode(&mut budget(), &|| false).unwrap(),
                wire
            );
            let decoded = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
            assert_eq!(decoded.table(), case.table);
            assert_eq!(decoded.column(), "Payload");
            assert_eq!(decoded.native_table_id(), case.definition as i32);
            assert_eq!(decoded.definition_page(), case.definition);
            assert_eq!(
                decoded.definition().column().max_binary_bytes(),
                Some(usize::from(width))
            );
            assert_eq!(decoded.encode(&mut budget(), &|| false).unwrap(), wire);
            decoded
                .verify_before(&case.before, &mut budget(), &|| false)
                .unwrap();
            assert!(
                NativeUnadornedFieldAdditionIntent::decode(&wire, &mut budget(), &|| false)
                    .is_err()
            );
            let mut old_profile = wire.clone();
            old_profile[..8].copy_from_slice(b"TCAC0014");
            old_profile[12..14].copy_from_slice(&14_u16.to_le_bytes());
            assert!(
                NativeUnadornedFieldAdditionIntent::decode(&old_profile, &mut budget(), &|| false)
                    .is_err()
            );
            assert!(Intent::decode(&old_profile, &mut budget(), &|| false).is_err());
            let schema = crate::inspect_table_schema(
                &mut Cursor::new(&expected),
                CatalogScope::new(64201),
                case.table,
                &mut budget(),
                &|| false,
            )
            .unwrap();
            let column = schema.columns().last().unwrap();
            assert_eq!(column.name(), "Payload");
            assert_eq!(column.native_type(), 9);
            assert_eq!(column.storage_length(), usize::from(width));
            assert!(!column.fixed());
            let rows = crate::read_table(
                &mut Cursor::new(&expected),
                CatalogScope::new(64202),
                case.table,
                &mut budget(),
                &|| false,
            )
            .unwrap();
            assert!(!rows.rows().is_empty());
            assert!(
                rows.rows()
                    .iter()
                    .all(|row| row.last() == Some(&Value::Null))
            );
            let properties = crate::inspect_table_properties(
                &mut Cursor::new(&expected),
                CatalogScope::new(64203),
                case.table,
                &mut budget(),
                &|| false,
            )
            .unwrap();
            assert!(
                properties
                    .groups()
                    .iter()
                    .all(|group| !group.name().eq_ignore_ascii_case("Payload"))
            );
            let shared = plan.after_shared_bytes();
            assert_eq!(shared.as_ptr(), plan.after_bytes().as_ptr());
            let requalified = plan
                .requalify_with_budgets(image(&case.before), &mut budget(), &mut budget(), &|| {
                    false
                })
                .unwrap();
            equal_image(requalified.after_bytes(), &shared);
        }
    }
    for width in [0, 256] {
        assert!(CreateColumn::short_binary("Payload", width).is_err());
    }
    let binary = CreateColumn::short_binary("Payload", 16).unwrap();
    assert!(UnadornedFieldAdditionDefinition::capture(binary, &mut budget(), &|| false).is_err());
    assert!(Definition::capture(binary.with_required(false), &mut budget(), &|| false).is_err());
    assert!(
        Definition::capture(
            CreateColumn::new("Payload", tablecraft_schema::ScalarType::Int32),
            &mut budget(),
            &|| false
        )
        .is_err()
    );
}

#[test]
fn malformed_complete_and_late_frames_refuse_before_allocation_or_native_authority() {
    let [case, _] = cases();
    let wire = literal(&case, 16);
    for end in 0..wire.len() {
        assert!(Intent::decode(&wire[..end], &mut budget(), &|| false).is_err());
    }
    let mut faults = Vec::new();
    for offset in [12, 14, 70, 71, 76, 77, 80, 81, 82, 87] {
        let mut wrong = wire.clone();
        wrong[offset] = if offset == 70 {
            10
        } else if offset == 76 {
            0
        } else {
            1
        };
        faults.push(wrong);
    }
    let mut late = wire.clone();
    *late.last_mut().unwrap() = 0xff;
    faults.push(late);
    let mut trailing = wire.clone();
    trailing.push(0);
    let length = trailing.len() as u32;
    trailing[8..12].copy_from_slice(&length.to_le_bytes());
    faults.push(trailing);
    for wrong in faults {
        assert!(matches!(
            Intent::decode(
                &wrong,
                &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                &|| false
            ),
            Err(Error::InvalidRecord)
        ));
    }
    for width in [0_u16, 256] {
        let mut invalid_width = wire.clone();
        invalid_width[78..80].copy_from_slice(&width.to_le_bytes());
        assert!(matches!(
            Intent::decode(
                &invalid_width,
                &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                &|| false,
            ),
            Err(Error::Declaration(CreateDatabaseError::Declaration))
        ));
    }
    let failure = match Intent::decode(
        &wire,
        &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
        &|| false,
    ) {
        Err(error) => error,
        Ok(_) => panic!("valid frame requires retained declaration allocation"),
    };
    let Error::Declaration(CreateDatabaseError::Inspect(InspectError::Limit(limit))) = failure
    else {
        panic!("valid framing must reach its byte-budget failure");
    };
    assert_eq!(limit.resource, Resource::Bytes);
    assert!(matches!(
        Intent::decode(&wire, &mut budget(), &|| true),
        Err(Error::Inspect(InspectError::Cancelled))
    ));
    let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    let mut changed = case.before;
    *changed.last_mut().unwrap() ^= 1;
    assert!(matches!(
        intent.verify_before(&changed, &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
}
