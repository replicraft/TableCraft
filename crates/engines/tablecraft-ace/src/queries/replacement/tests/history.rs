//! Successive replacements retain actual LVAL history and unrelated query records.
use super::{Definition, Projection, budget, date, image, request, spec};
use crate::{QueryAttribute, read_saved_query_definition};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, memo, replacement as oracle, select as raw,
};

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete image length");
    let first = actual
        .iter()
        .zip(expected)
        .position(|(actual, expected)| actual != expected);
    assert!(first.is_none(), "first differing image byte: {first:?}");
}

fn expression(bytes: &[u8], name: &str) -> String {
    let observed = image(bytes);
    let saved = read_saved_query_definition(
        &mut observed.reader(),
        observed.catalog().catalog().scope(),
        name,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    saved
        .rows()
        .iter()
        .find(|row| row.attribute() == Some(QueryAttribute::Column))
        .unwrap()
        .expression()
        .unwrap()
        .to_string()
}

#[test]
fn repeated_external_and_inline_saves_preserve_retained_pages_and_query_identity() {
    let old = format!("'{}'", "O".repeat(2100));
    let first = format!("'{}'", "N".repeat(2300));
    let last = format!("'{}'", "S".repeat(40));
    let previous = [raw::Projection {
        expression: &old,
        alias: Some("Answer"),
    }];
    let original = raw::source(Case::Ordinary, request(&previous));
    let id = original.native_query_id;
    let mut before = original.expected;
    assert_eq!(memo::members(&before).0.len(), 2);

    for (position, replacement) in [first.as_str(), "99", last.as_str()]
        .into_iter()
        .enumerate()
    {
        let raw_projections = [raw::Projection {
            expression: replacement,
            alias: Some("Answer"),
        }];
        let updated = date(100.25 + position as f64);
        let expected = oracle::after(&before, id, request(&raw_projections), updated);
        let projections = [Projection::Expression {
            expression: replacement,
            alias: Some("Answer"),
        }];
        let definition = Definition::capture(
            "Target",
            spec(&projections),
            updated,
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let plan = image(&before)
            .plan_recoverable_select_query_replacement(definition, &mut budget(), &|| false)
            .unwrap();
        equal_image(plan.before_bytes(), &before);
        equal_image(plan.after_bytes(), &expected);
        assert_eq!(plan.native_query_id(), id);
        let old_owned = memo::members(&before).0;
        let new_owned = memo::members(&expected).0;
        assert!(old_owned.iter().all(|page| new_owned.contains(page)));
        assert!(expected.len() >= before.len());
        if replacement == "99" {
            assert_eq!(expected.len(), before.len(), "inline save retains old EOF");
            assert_eq!(new_owned, old_owned, "inline save retains LVAL ownership");
        }
        let plan = plan
            .requalify_with_budgets(image(&before), &mut budget(), &mut budget(), &|| false)
            .unwrap();
        equal_image(plan.after_bytes(), &expected);
        assert_eq!(expression(&expected, "Target"), replacement);
        before = expected;
    }
}

#[test]
fn unrelated_external_query_keeps_its_exact_rows_and_payload_during_replacement() {
    let target = format!("'{}'", "T".repeat(2100));
    let other = format!("'{}'", "U".repeat(2200));
    let changed = format!("'{}'", "R".repeat(2300));
    let old_projections = [raw::Projection {
        expression: &target,
        alias: Some("Answer"),
    }];
    let initial = raw::source(Case::Ordinary, request(&old_projections));
    let other_projections = [raw::Projection {
        expression: &other,
        alias: Some("OtherAnswer"),
    }];
    let mut following = request(&other_projections);
    following.destination = "Following";
    let before = raw::after(&initial.expected, initial.native_query_id + 1, following);
    let other_before = memo::expressions(&before, initial.native_query_id + 1);
    let raw_projections = [raw::Projection {
        expression: &changed,
        alias: Some("Answer"),
    }];
    let updated = date(101.5);
    let expected = oracle::after(
        &before,
        initial.native_query_id,
        request(&raw_projections),
        updated,
    );
    let projections = [Projection::Expression {
        expression: &changed,
        alias: Some("Answer"),
    }];
    let definition = Definition::capture(
        "Target",
        spec(&projections),
        updated,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let plan = image(&before)
        .plan_recoverable_select_query_replacement(definition, &mut budget(), &|| false)
        .unwrap();
    equal_image(plan.after_bytes(), &expected);
    assert_eq!(plan.native_query_id(), initial.native_query_id);
    let other_after = memo::expressions(&expected, initial.native_query_id + 1);
    assert_eq!(other_before.len(), 1);
    assert_eq!(other_after.len(), 1);
    assert_eq!(other_before[0].references, other_after[0].references);
    assert_eq!(other_before[0].payload, other_after[0].payload);
    assert_eq!(
        &before[other_before[0].descriptor.start..other_before[0].descriptor.end],
        &expected[other_after[0].descriptor.start..other_after[0].descriptor.end]
    );
    assert_eq!(expression(&expected, "Following"), other);
    assert_eq!(expression(&expected, "Target"), changed);
}
