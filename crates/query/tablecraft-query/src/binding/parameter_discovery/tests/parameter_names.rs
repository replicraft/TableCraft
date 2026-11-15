//! Logical prompts do not inherit relation-name byte geometry.
use super::{Data, budget, scalar};
use crate::{
    ExecutionOptions, ParameterOrigin, PreparationOptions, QueryError, prepare,
    prepare_with_parameter_discovery, source::MemoryTable,
};
use tablecraft_core::{limits::ResourceBudget, values::Value};
use tablecraft_schema::{Column, ScalarType};
use tablecraft_sql::{ParseLimits, parse_query};

#[test]
fn explicit_native_width_unicode_prompt_executes_with_strict_supplied_values() {
    let prompt = "新".repeat(255);
    assert_eq!(prompt.encode_utf16().count(), 255);
    assert_eq!(prompt.len(), 765);
    let query = parse_query(
        &format!("PARAMETERS [{prompt}] LONG; SELECT Id FROM Items WHERE Score > [{prompt}]"),
        ParseLimits::default(),
    )
    .unwrap();
    let source = Data::new();
    let prepared = prepare(query.query(), &source).unwrap();
    assert_eq!(source.scans.get(), 0);
    let supplied = [(prompt.as_str(), Value::Int32(6))];
    assert_eq!(
        prepared
            .execute_collections(&source, &supplied, ExecutionOptions::default())
            .unwrap()
            .rows(),
        &[vec![scalar(Value::Int32(2))]]
    );
    for supplied in [
        vec![],
        vec![(prompt.as_str(), Value::Int16(6))],
        vec![
            (prompt.as_str(), Value::Int32(6)),
            (prompt.as_str(), Value::Int32(7)),
        ],
    ] {
        let scans = source.scans.get();
        assert!(matches!(
            prepared.execute_collections(&source, &supplied, ExecutionOptions::default()),
            Err(QueryError::Parameter)
        ));
        assert_eq!(source.scans.get(), scans);
    }
    // Source objects and columns keep their independent existing byte policy.
    // NO_CLONE: The invalid table-name case consumes an independent buffer;
    // the original prompt remains needed by the separate invalid column case.
    assert!(MemoryTable::new(prompt.clone(), vec![], vec![]).is_err());
    assert!(
        MemoryTable::new(
            "Items".into(),
            vec![Column::new(prompt, ScalarType::Int32, false).unwrap()],
            vec![]
        )
        .is_err()
    );
}

#[test]
fn implicit_unicode_prompt_reuses_ascii_case_identity_without_row_sampling() {
    let upper = format!("{}P", "新".repeat(254));
    let lower = format!("{}p", "新".repeat(254));
    assert_eq!(upper.encode_utf16().count(), 255);
    let query = parse_query(
        &format!("SELECT Id FROM Items WHERE Score > [{upper}] AND [{lower}] > 0"),
        ParseLimits::default(),
    )
    .unwrap();
    let source = Data::new();
    assert!(matches!(
        prepare(query.query(), &source),
        Err(QueryError::UnknownName)
    ));
    let prepared = prepare_with_parameter_discovery(
        query.query(),
        &source,
        PreparationOptions::default(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let inputs: Vec<_> = prepared.parameters().collect();
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0].origin, ParameterOrigin::Implicit);
    assert_eq!(inputs[0].name, upper);
    assert_eq!(source.scans.get(), 0);
    assert_eq!(
        prepared
            .execute_collections(
                &source,
                &[(lower.as_str(), Value::Int32(6))],
                ExecutionOptions::default()
            )
            .unwrap()
            .rows(),
        &[vec![scalar(Value::Int32(2))]]
    );
}

#[test]
fn long_prompt_discovery_still_pays_work_and_observes_cancellation_before_scans() {
    let prompt = "新".repeat(255);
    let query = parse_query(
        &format!("SELECT Id FROM Items WHERE Score > [{prompt}]"),
        ParseLimits::default(),
    )
    .unwrap();
    let source = Data::new();
    let mut limited = ResourceBudget::new(16_000_000, 100_000, 100);
    assert!(matches!(
        prepare_with_parameter_discovery(
            query.query(),
            &source,
            PreparationOptions::default(),
            &mut limited,
            &|| false
        ),
        Err(QueryError::Limit(_))
    ));
    assert!(matches!(
        prepare_with_parameter_discovery(
            query.query(),
            &source,
            PreparationOptions::default(),
            &mut budget(),
            &|| true
        ),
        Err(QueryError::Cancelled)
    ));
    assert_eq!(source.scans.get(), 0);
}
