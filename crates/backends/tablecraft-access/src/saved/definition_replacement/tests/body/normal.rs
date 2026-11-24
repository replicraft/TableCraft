//! Normal factories issue actual TCQR3 plans from independent complete raw images.
use super::super::super::prepare_saved_query_body_replacement;
use super::{Case, Error, body, budget, creation, date, equal_image, image, parsed, raw, sql};
use tablecraft_ace::{NativeQueryBodyReplacementIntent, RecoverableNativeQueryBodyReplacementPlan};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_sql::{ParseLimits, ParsedQuery};

fn prepare(
    before: &[u8],
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    updated: LegacyDateTime,
) -> Result<RecoverableNativeQueryBodyReplacementPlan, Error> {
    prepare_saved_query_body_replacement(
        image(before),
        "Target",
        original,
        proposed,
        updated,
        ParseLimits::default(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
}

#[test]
fn normal_factory_retains_all_four_original_and_proposed_bodies_with_complete_raw_images() {
    for case in [Case::Ordinary, Case::Empty, Case::MissingStorage] {
        for previous in 0..4 {
            for proposed in 0..4 {
                let updated = date(45015.5);
                let source = raw::source(case, body(previous), body(proposed), updated);
                let plan = prepare(
                    &source.before,
                    &parsed(sql(previous)),
                    &parsed(sql(proposed)),
                    updated,
                )
                .unwrap();
                assert_eq!(plan.native_query_id(), source.native_query_id);
                assert_eq!(plan.intent().captured_update(), updated);
                assert_eq!(
                    plan.intent().source_native_id(),
                    (proposed != 0).then_some(7)
                );
                assert_eq!(
                    plan.intent().source_definition_page(),
                    (proposed != 0).then_some(7)
                );
                equal_image(plan.before_bytes(), &source.before);
                equal_image(plan.after_bytes(), &source.expected);
                equal_image(&plan.after_shared_bytes(), &source.expected);

                let encoded = plan.intent().encode(&mut budget(), &|| false).unwrap();
                assert_eq!(&encoded[..8], b"TCQR0003");
                NativeQueryBodyReplacementIntent::decode(&encoded, &mut budget(), &|| false)
                    .unwrap()
                    .verify_before(&source.before, &mut budget(), &|| false)
                    .unwrap();
                let fresh = plan
                    .requalify_with_budgets(
                        image(&source.before),
                        &mut budget(),
                        &mut budget(),
                        &|| false,
                    )
                    .unwrap();
                equal_image(fresh.before_bytes(), &source.before);
                equal_image(fresh.after_bytes(), &source.expected);
            }
        }
    }
}

#[test]
fn normal_constant_factory_uses_genuine_source_free_original_and_retains_absence() {
    let source = creation::source("Target", "Before", 42, date(-2.5));
    let updated = date(45016.25);
    let expected = raw::after(&source.expected, source.native_query_id, body(0), updated);
    let plan = prepare(
        &source.expected,
        &parsed("SELECT 42 AS [Before]"),
        &parsed(sql(0)),
        updated,
    )
    .unwrap();
    assert_eq!(plan.native_query_id(), source.native_query_id);
    assert_eq!(plan.intent().source_native_id(), None);
    assert_eq!(plan.intent().source_definition_page(), None);
    assert!(plan.intent().projected_native_numbers().is_empty());
    equal_image(plan.before_bytes(), &source.expected);
    equal_image(plan.after_bytes(), &expected);
}

#[test]
fn normal_factory_refuses_changed_original_and_unsupported_proposed_body_without_fallback() {
    let source = raw::source(Case::Ordinary, body(3), body(0), date(45017.0));
    assert!(matches!(
        prepare(
            &source.before,
            &parsed(sql(1)),
            &parsed(sql(0)),
            date(45017.0)
        ),
        Err(Error::OriginalChanged)
    ));
    assert!(matches!(
        prepare(
            &source.before,
            &parsed(sql(3)),
            &parsed("INSERT INTO [Items] ([Score]) VALUES (17)"),
            date(45017.0),
        ),
        Err(Error::Unsupported)
    ));
    equal_image(image(&source.before).as_bytes(), &source.before);
}
