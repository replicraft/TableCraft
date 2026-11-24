//! Real local occurrences retain physical declarations and complete joined values.
#![cfg(feature = "journal")]

use super::{SCOPE, budget, image, prepare, syntax};
use crate::editing::sql::{
    NativeMakeTableError, NativeMakeTableOptions,
    prepare_parameterized_native_make_table_with_native_comparison,
};
use std::{cell::RefCell, io::Cursor};
use tablecraft_ace::{TableSnapshotLimits, inspect_table_schema};
use tablecraft_core::values::Value;
use tablecraft_query::{ExecutionOptions, MakeTableError, QueryError, SourceFailure};
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::{
    fields,
    populated::{self, joined_sources},
};

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len());
    assert_eq!(
        actual.iter().zip(expected).position(|(a, b)| a != b),
        None,
        "first differing complete native byte"
    );
}

#[test]
fn distinct_comma_self_and_left_join_results_keep_manual_physical_long_declarations() {
    let source = joined_sources::source();
    for (sql, values) in [
        (
            "SELECT l.CopiedScore INTO Archive FROM LeftValues AS l INNER JOIN RightValues AS r ON l.CopiedScore=r.CopiedScore ORDER BY l.CopiedScore DESC",
            vec![Some(3), Some(1)],
        ),
        (
            "SELECT l.CopiedScore INTO Archive FROM LeftValues AS l, RightValues AS r WHERE l.CopiedScore=r.CopiedScore ORDER BY l.CopiedScore DESC",
            vec![Some(3), Some(1)],
        ),
        (
            "SELECT l.CopiedScore INTO Archive FROM LeftValues AS l INNER JOIN RightValues AS r ON l.CopiedScore=r.CopiedScore ORDER BY CopiedScore DESC",
            vec![Some(3), Some(1)],
        ),
        (
            "SELECT l.* INTO Archive FROM LeftValues AS l INNER JOIN RightValues AS r ON l.CopiedScore=r.CopiedScore ORDER BY CopiedScore DESC",
            vec![Some(3), Some(1)],
        ),
        (
            "SELECT r.CopiedScore INTO Archive FROM LeftValues AS l INNER JOIN LeftValues AS r ON l.CopiedScore=r.CopiedScore ORDER BY l.CopiedScore DESC",
            vec![Some(3), Some(2), Some(1)],
        ),
        (
            "SELECT r.CopiedScore INTO Archive FROM LeftValues AS l LEFT JOIN RightValues AS r ON l.CopiedScore=r.CopiedScore ORDER BY l.CopiedScore",
            vec![Some(1), None, Some(3)],
        ),
    ] {
        let staged = prepare(&source.before, sql).unwrap();
        let expected_rows: Vec<_> = values
            .iter()
            .map(|value| vec![value.map_or(Value::Null, Value::Int32)])
            .collect();
        assert_eq!(staged.rows(), expected_rows, "{sql}");
        assert!(staged.definition().is_native());
        assert!(staged.definition().is_manual());
        assert_eq!(staged.definition().primary_position(), None);
        equal_image(staged.original().as_bytes(), &source.before);
        let expected = populated::numbers(&source.before, "Archive", &values);
        let plan = staged.finish(&mut budget(), &|| false).unwrap();
        equal_image(plan.after_bytes(), &expected);
        let schema = inspect_table_schema(
            &mut Cursor::new(plan.after_bytes()),
            SCOPE,
            "Archive",
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert_eq!(schema.columns().len(), 1);
        assert_eq!(schema.columns()[0].native_type(), 4);
        assert_eq!(schema.columns()[0].storage_length(), 4);
    }
}

#[test]
fn wholly_null_and_empty_outer_sides_keep_actual_text_capacity_and_decimal_precision() {
    let seed = fields::source(fields::Case::FirstNumber).bytes;
    let before = populated::text_decimals(
        &seed,
        "Facts",
        &[
            (Some("A🦀"), Some(90_071_992_547_409_931_234)),
            (None, None),
        ],
    );
    for empty in [false, true] {
        let sql = format!(
            "SELECT r.Label,r.Amount INTO Archive FROM Facts AS l LEFT JOIN Facts AS r ON False{}",
            if empty { " WHERE False" } else { "" }
        );
        let staged = prepare(&before, &sql).unwrap();
        let values = if empty {
            vec![]
        } else {
            vec![(None, None), (None, None)]
        };
        assert_eq!(staged.rows().len(), values.len());
        assert!(
            staged
                .rows()
                .iter()
                .flatten()
                .all(|value| matches!(value, Value::Null))
        );
        let expected = populated::text_decimals(&before, "Archive", &values);
        let plan = staged.finish(&mut budget(), &|| false).unwrap();
        equal_image(plan.after_bytes(), &expected);
        let schema = inspect_table_schema(
            &mut Cursor::new(plan.after_bytes()),
            SCOPE,
            "Archive",
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert_eq!(schema.columns().len(), 2);
        assert_eq!(schema.columns()[0].name(), "Label");
        assert_eq!(schema.columns()[0].native_type(), 10);
        assert_eq!(schema.columns()[0].storage_length(), 14);
        assert_eq!(schema.columns()[1].name(), "Amount");
        assert_eq!(schema.columns()[1].native_type(), 16);
        assert_eq!(schema.columns()[1].decimal_parameters(), Some((28, 4)));
    }
}

#[test]
fn every_logical_occurrence_is_resolved_before_parameter_fallback_or_user_record_scans() {
    let source = joined_sources::source();
    let parameters = [("CopiedScore", Value::Int32(9))];
    let sql = "PARAMETERS [CopiedScore] LONG; SELECT CopiedScore INTO Archive FROM LeftValues AS l INNER JOIN LeftValues AS r ON l.CopiedScore=r.CopiedScore ORDER BY l.CopiedScore";
    let result = prepare_parameterized_native_make_table_with_native_comparison(
        image(&source.before),
        syntax(sql),
        &RefCell::new(budget()),
        &RefCell::new(budget()),
        &mut budget(),
        NativeMakeTableOptions {
            absent_like_mode: None,
            parameters: &parameters,
            execution: ExecutionOptions::default(),
            snapshot_limits: TableSnapshotLimits::default(),
        },
    );
    assert!(matches!(result, Err(NativeMakeTableError::Shape)));
    let qualified = sql.replace("SELECT CopiedScore", "SELECT l.CopiedScore");
    let staged = prepare_parameterized_native_make_table_with_native_comparison(
        image(&source.before),
        syntax(&qualified),
        &RefCell::new(budget()),
        &RefCell::new(budget()),
        &mut budget(),
        NativeMakeTableOptions {
            absent_like_mode: None,
            parameters: &parameters,
            execution: ExecutionOptions::default(),
            snapshot_limits: TableSnapshotLimits::default(),
        },
    )
    .unwrap();
    assert_eq!(
        staged.rows(),
        &[
            vec![Value::Int32(1)],
            vec![Value::Int32(2)],
            vec![Value::Int32(3)]
        ]
    );

    let mut truncated = source.before;
    let page = (source.right_definition as usize + 1) * 4096;
    assert_eq!(
        u16::from_le_bytes(truncated[page + 12..page + 14].try_into().unwrap()),
        2
    );
    let start = usize::from(u16::from_le_bytes(
        truncated[page + 16..page + 18].try_into().unwrap(),
    ));
    let previous = usize::from(u16::from_le_bytes(
        truncated[page + 14..page + 16].try_into().unwrap(),
    ));
    let shortened = previous - 1;
    truncated[page + 16..page + 18].copy_from_slice(&(shortened as u16).to_le_bytes());
    let free = u16::from_le_bytes(truncated[page + 2..page + 4].try_into().unwrap());
    truncated[page + 2..page + 4]
        .copy_from_slice(&(free + (shortened - start) as u16).to_le_bytes());
    assert!(matches!(
        prepare(
            &truncated,
            "SELECT CopiedScore INTO Archive FROM LeftValues AS l,RightValues AS r"
        ),
        Err(NativeMakeTableError::Shape)
    ));
    assert!(matches!(
        prepare(
            &truncated,
            "SELECT l.CopiedScore INTO Archive FROM LeftValues AS l,RightValues AS r"
        ),
        Err(NativeMakeTableError::Query(MakeTableError::Query(
            QueryError::SourceFailure(SourceFailure::Truncated)
        )))
    ));
    assert!(matches!(
        prepare(
            &truncated,
            "SELECT l.CopiedScore INTO Archive FROM LeftValues AS l,Missing AS r WHERE False"
        ),
        Err(NativeMakeTableError::Shape)
    ));
}
