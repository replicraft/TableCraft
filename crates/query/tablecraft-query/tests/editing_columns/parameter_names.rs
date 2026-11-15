//! Complete mutation staging accepts native-width Unicode prompt identities.
use super::{budget, create_editor};
use tablecraft_core::values::Value;
use tablecraft_query::{MutationOptions, QueryError, UpdateError, plan_batch_update_with_options};
use tablecraft_sql::{ParseLimits, parse_query};

#[test]
fn unicode_prompt_updates_one_original_row_and_bad_carriers_never_finish() {
    let prompt = "新".repeat(255);
    let query = parse_query(
        &format!("PARAMETERS [{prompt}] LONG; UPDATE Items SET Score=[{prompt}] WHERE Id=2"),
        ParseLimits::default(),
    )
    .unwrap();
    let supplied = [(prompt.as_str(), Value::Int32(17))];
    let (editor, calls) = create_editor();
    let plan = plan_batch_update_with_options(
        editor,
        query.query(),
        &mut budget(),
        &mut budget(),
        MutationOptions {
            parameters: Some(&supplied),
            ..Default::default()
        },
        &|| false,
    )
    .unwrap();
    assert_eq!(plan.matched_rows(), 1);
    assert_eq!(
        plan.into_backend(),
        vec![("Score".into(), vec![(1, Value::Int32(17))])]
    );
    assert_eq!(calls.get(), 1);
    let bad = [(prompt.as_str(), Value::Text("17".into()))];
    let (editor, calls) = create_editor();
    assert!(matches!(
        plan_batch_update_with_options(
            editor,
            query.query(),
            &mut budget(),
            &mut budget(),
            MutationOptions {
                parameters: Some(&bad),
                ..Default::default()
            },
            &|| false
        ),
        Err(UpdateError::Query(QueryError::Parameter))
    ));
    assert_eq!(calls.get(), 0);
}
