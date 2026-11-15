//! VALUES shape and its consuming finish share actual declared prompt ownership.
use super::{Target, budget, query};
use crate::{
    InsertError, MutationOptions, QueryError, local_insert_table, plan_insert_with_options,
};
use std::cell::Cell;
use tablecraft_core::{limits::ResourceBudget, values::Value};

#[test]
fn unicode_prompt_values_complete_once_with_exact_carriers() {
    let prompt = "新".repeat(255);
    let parsed = query(&format!(
        "PARAMETERS [{prompt}] LONG; INSERT INTO Items (ID,Name) VALUES ([{prompt}],NULL)"
    ));
    assert_eq!(
        local_insert_table(parsed.query(), true, true, &mut budget(), &|| false).unwrap(),
        "Items"
    );
    let supplied = [(prompt.as_str(), Value::Int32(17))];
    let calls = Cell::new(0);
    let result = plan_insert_with_options(
        Target::ordinary(&calls),
        parsed.query(),
        &mut budget(),
        &mut budget(),
        MutationOptions {
            parameters: Some(&supplied),
            ..Default::default()
        },
        &|| false,
    )
    .unwrap();
    assert_eq!(result, vec![Value::Int32(17), Value::Null]);
    assert_eq!(calls.get(), 1);
    let wrong = [(prompt.as_str(), Value::Text("17".into()))];
    let calls = Cell::new(0);
    assert!(matches!(
        plan_insert_with_options(
            Target::ordinary(&calls),
            parsed.query(),
            &mut budget(),
            &mut budget(),
            MutationOptions {
                parameters: Some(&wrong),
                ..Default::default()
            },
            &|| false
        ),
        Err(InsertError::Query(QueryError::Parameter))
    ));
    assert_eq!(calls.get(), 0);
    assert!(matches!(
        local_insert_table(
            parsed.query(),
            true,
            true,
            &mut ResourceBudget::new(1_000_000, 100, 100),
            &|| false
        ),
        Err(QueryError::Limit(_))
    ));
    assert!(matches!(
        local_insert_table(parsed.query(), true, true, &mut budget(), &|| true),
        Err(QueryError::Cancelled)
    ));
}
