//! Normal construction selects a sealed original; engineering candidates stay separate.
use super::{Case, budget, date, image, options, raw, request};
use crate::{SavedQueryCreationError, SavedQueryCreationPlan, prepare_saved_query_creation};
use tablecraft_ace::SelectQueryCreationIntentError;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::local_tables;

#[test]
fn legacy_constant_and_unadorned_local_keep_their_originals_and_complete_raw_images() {
    let projections = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let source = raw::source(Case::Ordinary, request(&projections));
    let parsed = parse_query("SELECT Id FROM Items", ParseLimits::default()).unwrap();
    let selected = prepare_saved_query_creation(
        image(&source.before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let SavedQueryCreationPlan::Local(plan) = selected else {
        panic!("old unadorned family");
    };
    assert_eq!(plan.after_bytes(), source.expected);
    assert!(
        plan.intent()
            .encode(&mut budget(), &|| false)
            .unwrap()
            .starts_with(b"TCQC0002")
    );

    let parsed = parse_query("SELECT 99 AS Answer", ParseLimits::default()).unwrap();
    let selected = prepare_saved_query_creation(
        image(&source.before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let SavedQueryCreationPlan::Constant(plan) = selected else {
        panic!("old constant family");
    };
    assert_eq!(
        plan.after_bytes(),
        local_tables::after(
            &source.before,
            source.native_query_id,
            "Created",
            "Answer",
            99,
            date()
        )
    );
    assert!(
        plan.intent()
            .encode(&mut budget(), &|| false)
            .unwrap()
            .starts_with(b"TCQC0001")
    );
}

#[test]
fn inert_local_expression_uses_the_real_select_plan_without_evaluating_it() {
    let projections = [raw::Projection {
        expression: "([Score] / 0)",
        alias: Some("Broken"),
    }];
    let source = raw::source(Case::Ordinary, request(&projections));
    let parsed = parse_query(
        "SELECT Score/0 AS Broken FROM Items",
        ParseLimits::default(),
    )
    .unwrap();
    let selected = prepare_saved_query_creation(
        image(&source.before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let SavedQueryCreationPlan::Select(plan) = selected else {
        panic!("new expression family");
    };
    assert_eq!(plan.before_bytes(), source.before);
    assert_eq!(plan.after_bytes(), source.expected);
    assert_eq!(plan.intent().projected_native_numbers(), &[None]);
    assert!(
        plan.intent()
            .encode(&mut budget(), &|| false)
            .unwrap()
            .starts_with(b"TCQC0003")
    );
}

#[test]
fn native_failure_stays_in_its_selected_family_and_cannot_trigger_another_plan() {
    let projections = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let source = raw::source(Case::Ordinary, request(&projections));
    let parsed = parse_query("SELECT Missing FROM Items", ParseLimits::default()).unwrap();
    let result = prepare_saved_query_creation(
        image(&source.before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| false,
    );
    assert!(matches!(
        result,
        Err(SavedQueryCreationError::LocalIntent(_))
    ));

    // A saved-query name is not a local table. Its otherwise valid computed
    // shape reaches the actual new native source qualifier and remains terminal.
    let parsed = parse_query("SELECT 43 AS Answer FROM Saved", ParseLimits::default()).unwrap();
    let result = prepare_saved_query_creation(
        image(&source.before),
        parsed.query(),
        options(),
        &mut budget(),
        &mut budget(),
        &|| false,
    );
    assert!(matches!(
        result,
        Err(SavedQueryCreationError::SelectIntent(
            SelectQueryCreationIntentError::Native(_)
        ))
    ));
    assert_eq!(source.before, raw::before(Case::Ordinary));
}
