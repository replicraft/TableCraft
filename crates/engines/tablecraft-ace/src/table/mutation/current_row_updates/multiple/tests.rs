//! Independent full images qualify every fixed carrier beside a LONG assignment.
use super::{Kind, proof};
use crate::{
    EditError, FittedColumnUpdates, FixedScalarUpdate, NativeFixedScalarKind, NativeImage,
};
use std::io::Cursor;
use tablecraft_core::{
    limits::ResourceBudget,
    values::{Double, Guid, LegacyDateTime, Single, Value},
};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::{
    exact_values, fields,
    fixed_scalars::{self, Column, Scalar, batch},
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(2_000_000_000, 4_000_000, 1_000_000_000)
}

fn image(before: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(before),
        CatalogScope::new(8197),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn scalar(value: Option<Scalar>) -> Value {
    match value {
        None => Value::Null,
        Some(Scalar::Byte(value)) => Value::Byte(value),
        Some(Scalar::Int16(value)) => Value::Int16(value),
        Some(Scalar::Int64(value)) => Value::Int64(value),
        Some(Scalar::SingleBits(value)) => Value::Single(Single::from_bits(value)),
        Some(Scalar::DoubleBits(value)) => Value::Double(Double::from_bits(value)),
        Some(Scalar::DateTimeBits(value)) => {
            Value::DateTime(LegacyDateTime::from_bits(value).unwrap())
        }
    }
}

fn kind(column: Column) -> Kind {
    Kind::Scalar(match column {
        Column::ByteValue => NativeFixedScalarKind::Byte,
        Column::ShortValue => NativeFixedScalarKind::Int16,
        Column::LargeValue => NativeFixedScalarKind::Int64,
        Column::SingleValue => NativeFixedScalarKind::Single,
        Column::DoubleValue => NativeFixedScalarKind::Double,
        Column::DateValue => NativeFixedScalarKind::DateTime,
    })
}

#[test]
fn all_six_exact_scalars_merge_with_long_once_per_original_row() {
    for column in fixed_scalars::COLUMNS_TO_EDIT {
        let initial = batch::initial(column);
        let replacement = batch::replacement(column);
        for (case, original_score, changed) in [
            (
                batch::values(column, &[Some(initial), None], &[None, Some(replacement)]),
                0,
                2,
            ),
            (batch::forwarded(column), 0, 2),
            (batch::materializing(column), 17, 2),
            (batch::empty(column), 0, 1),
            (batch::values(column, &[None, None], &[None, None]), 0, 1),
        ] {
            let expected =
                fixed_scalars::update_score(&case.expected, case.definition, 0, Some(55));
            let scalar_updates: Vec<_> = case
                .cells
                .iter()
                .map(|cell| {
                    FixedScalarUpdate::new(cell.row, scalar(cell.expected), scalar(cell.value))
                })
                .collect();
            let long_updates = [FixedScalarUpdate::new(
                0,
                Value::Int32(original_score),
                Value::Int32(55),
            )];
            let groups = [
                FittedColumnUpdates::Fixed {
                    column: column.name(),
                    updates: &scalar_updates,
                },
                FittedColumnUpdates::Fixed {
                    column: "Score",
                    updates: &long_updates,
                },
            ];
            let kinds = [kind(column), Kind::Int32];
            let plan = image(&case.before)
                .plan_retained_multi_column_updates(
                    case.table,
                    &groups,
                    &kinds,
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            assert_eq!(plan.before_bytes(), case.before);
            assert_eq!(plan.after_bytes(), expected);
            assert_eq!(plan.changed_rows(), changed);
            let observed = image(&case.before);
            proof::prove(
                &observed,
                case.table,
                &groups,
                &kinds,
                &expected,
                &mut budget(),
                &|| false,
            )
            .unwrap();
            let wrong_effect = fixed_scalars::update_score(&expected, case.definition, 0, Some(56));
            assert!(matches!(
                proof::prove(
                    &observed,
                    case.table,
                    &groups,
                    &kinds,
                    &wrong_effect,
                    &mut budget(),
                    &|| false,
                ),
                Err(EditError::Preservation)
            ));
            let mut wrong = expected;
            *wrong.last_mut().unwrap() ^= 1;
            assert!(matches!(
                proof::prove(
                    &observed,
                    case.table,
                    &groups,
                    &kinds,
                    &wrong,
                    &mut budget(),
                    &|| false
                ),
                Err(EditError::Preservation)
            ));
        }
    }
}

#[test]
fn guid_and_long_merge_without_touching_decimal_payloads_or_unrelated_fields() {
    let seed = fields::source(fields::Case::FirstNumber).bytes;
    let definition = (seed.len() / 4096) as u32;
    let table = exact_values::append_table(&seed, "ExactValues");
    let original = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    let replacement = [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
    let before = exact_values::append(&table, definition, Some(original), Some(123456));
    let expected = exact_values::update_guid(&before, definition, 0, Some(replacement));
    let expected = exact_values::update_score(&expected, definition, 0, Some(55));
    let token = [FixedScalarUpdate::new(
        0,
        Value::Guid(Guid::from_bytes(original)),
        Value::Guid(Guid::from_bytes(replacement)),
    )];
    let score = [FixedScalarUpdate::new(0, Value::Int32(0), Value::Int32(55))];
    let groups = [
        FittedColumnUpdates::Fixed {
            column: "Token",
            updates: &token,
        },
        FittedColumnUpdates::Fixed {
            column: "Score",
            updates: &score,
        },
    ];
    let kinds = [Kind::Guid, Kind::Int32];
    let plan = image(&before)
        .plan_retained_multi_column_updates("ExactValues", &groups, &kinds, &mut budget(), &|| {
            false
        })
        .unwrap();
    assert_eq!(plan.before_bytes(), before);
    assert_eq!(plan.after_bytes(), expected);
    assert_eq!(plan.changed_rows(), 1);
}

#[test]
fn empty_and_unchanged_mixed_groups_preserve_every_original_byte() {
    let column = Column::LargeValue;
    let case = batch::empty(column);
    for empty in [false, true] {
        let scalar_updates = [FixedScalarUpdate::new(
            0,
            scalar(Some(batch::initial(column))),
            scalar(Some(batch::initial(column))),
        )];
        let long_updates = [FixedScalarUpdate::new(0, Value::Int32(0), Value::Int32(0))];
        let groups = [
            FittedColumnUpdates::Fixed {
                column: column.name(),
                updates: if empty { &[] } else { &scalar_updates },
            },
            FittedColumnUpdates::Fixed {
                column: "Score",
                updates: if empty { &[] } else { &long_updates },
            },
        ];
        let kinds = [kind(column), Kind::Int32];
        let plan = image(&case.before)
            .plan_retained_multi_column_updates(case.table, &groups, &kinds, &mut budget(), &|| {
                false
            })
            .unwrap();
        assert_eq!(plan.after_bytes(), case.before);
        assert_eq!(plan.changed_rows(), 0);
        let wrong = [Kind::Int32, Kind::Int32];
        assert!(
            image(&case.before)
                .plan_retained_multi_column_updates(
                    case.table,
                    &groups,
                    &wrong,
                    &mut budget(),
                    &|| false,
                )
                .is_err()
        );
        assert!(
            image(&case.before)
                .plan_retained_multi_column_updates(
                    case.table,
                    &groups,
                    &kinds[..1],
                    &mut budget(),
                    &|| false,
                )
                .is_err()
        );
    }
}
