//! Real cumulative Memo history and unrelated QueryDefs survive each replacement.
use super::{
    Assignment, Definition, Parameter, ParameterType, Projection, budget, check, date, image,
    oracle, raw_select, raw_update, select_request, select_spec, update_request, update_spec,
};
use crate::{QueryAttribute, read_saved_query_definition};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{local_select::Case, memo};

#[test]
fn long_update_to_long_update_inline_then_read_preserves_old_memo_and_following_query() {
    let original = format!("'{}'", "新".repeat(2200));
    let changed = format!("'{}'", "替".repeat(2400));
    let other = format!("'{}'", "他".repeat(2100));
    let assignments = [raw_update::Assignment {
        target: "[Table2].[col1]",
        expression: &original,
    }];
    let initial = raw_update::source(Case::Ordinary, update_request(&assignments));
    let other_columns = [raw_select::Projection {
        expression: &other,
        alias: Some("OtherPayload"),
    }];
    let following = raw_select::Request {
        destination: "Following",
        ..select_request(&other_columns)
    };
    let id = initial.native_query_id;
    let mut before = raw_select::after(&initial.expected, id + 1, following);
    let unrelated = memo::expressions(&before, id + 1);
    assert_eq!(unrelated.len(), 1);
    assert!(unrelated[0].references.len() >= 2);
    let prompt = "新".repeat(255);
    let parameters = [Parameter {
        name: &prompt,
        data_type: ParameterType::Int32,
    }];
    let literal_parameters = [raw_update::Parameter {
        name: &prompt,
        native_type: 4,
        length: None,
    }];

    for (index, expression) in [changed.as_str(), "77"].into_iter().enumerate() {
        let literal = [raw_update::Assignment {
            target: "[Table2].[col1]",
            expression,
        }];
        let typed = [Assignment {
            target: "[Table2].[col1]",
            expression,
        }];
        let mut raw = update_request(&literal);
        raw.parameters = &literal_parameters;
        let mut spec = update_spec(&typed);
        spec.parameters = &parameters;
        let updated = date(45010.25 + index as f64);
        let expected = oracle::after(&before, id, oracle::Body::Update(raw), updated);
        let definition =
            Definition::capture_update("Target", spec, updated, &mut budget(), &|| false).unwrap();
        let candidate = check(&before, &expected, id, definition, updated);
        let owned_before = memo::members(&before).0;
        let owned_after = memo::members(candidate.candidate_bytes()).0;
        assert!(owned_before.iter().all(|page| owned_after.contains(page)));
        assert!(candidate.candidate_bytes().len() >= before.len());
        if expression == "77" {
            assert_eq!(candidate.candidate_bytes().len(), before.len());
            assert_eq!(owned_after, owned_before);
        }
        let observed = memo::expressions(candidate.candidate_bytes(), id + 1);
        assert_eq!(observed.len(), 1);
        assert_eq!(observed[0].references, unrelated[0].references);
        assert_eq!(observed[0].payload, unrelated[0].payload);
        // Repacking may move the unrelated row between iterations. Bind its
        // descriptor to this actual BEFORE, while the initial payload/references
        // above remain independent invariants across the whole sequence.
        let preceding = memo::expressions(&before, id + 1);
        assert_eq!(preceding.len(), 1);
        let before_descriptor = preceding[0].descriptor.clone();
        let after_descriptor = observed[0].descriptor.clone();
        assert_eq!(
            &candidate.candidate_bytes()[after_descriptor],
            &before[before_descriptor]
        );
        for reference in &unrelated[0].references {
            let page = (*reference as usize >> 8) * 4096;
            assert_eq!(
                &candidate.candidate_bytes()[page..page + 4096],
                &before[page..page + 4096]
            );
        }
        let saved = read_saved_query_definition(
            &mut image(candidate.candidate_bytes()).reader(),
            CatalogScope::new(62034),
            "Target",
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let parameter = saved
            .rows()
            .iter()
            .find(|row| row.attribute() == Some(QueryAttribute::Parameter))
            .unwrap();
        assert_eq!(parameter.name1(), Some(prompt.as_str()));
        assert_eq!(parameter.flag(), Some(4));
        before = expected;
    }

    let literal = [raw_select::Projection {
        expression: "[Id]",
        alias: Some("Kept"),
    }];
    let projections = [Projection::Expression {
        expression: "[Id]",
        alias: Some("Kept"),
    }];
    let updated = date(45012.5);
    let expected = oracle::after(
        &before,
        id,
        oracle::Body::Select(select_request(&literal)),
        updated,
    );
    let definition = Definition::capture_select(
        "Target",
        select_spec(&projections),
        updated,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = check(&before, &expected, id, definition, updated);
    assert_eq!(candidate.candidate_bytes().len(), before.len());
    assert_eq!(
        memo::members(candidate.candidate_bytes()).0,
        memo::members(&before).0
    );
    let saved = read_saved_query_definition(
        &mut image(candidate.candidate_bytes()).reader(),
        CatalogScope::new(62035),
        "Target",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(
        saved
            .rows()
            .iter()
            .all(|row| row.attribute() != Some(QueryAttribute::Parameter))
    );
}

#[test]
fn identical_update_and_date_are_exact_noop_and_new_date_changes_only_timestamp() {
    let literal = [raw_update::Assignment {
        target: "[Score]",
        expression: "NULL",
    }];
    let typed = [Assignment {
        target: "[Score]",
        expression: "NULL",
    }];
    let original = raw_update::source(Case::Nullable, update_request(&literal));
    for updated in [date(-2.5), date(45020.125)] {
        let expected = oracle::after(
            &original.expected,
            original.native_query_id,
            oracle::Body::Update(update_request(&literal)),
            updated,
        );
        let definition = Definition::capture_update(
            "Target",
            update_spec(&typed),
            updated,
            &mut budget(),
            &|| false,
        )
        .unwrap();
        check(
            &original.expected,
            &expected,
            original.native_query_id,
            definition,
            updated,
        );
        let row = super::catalog_row(&original.expected, original.native_query_id);
        for (offset, (&old, &new)) in original.expected.iter().zip(&expected).enumerate() {
            if !(row + 20..row + 28).contains(&offset) {
                assert_eq!(old, new, "protected byte {offset}");
            }
        }
        if updated == date(-2.5) {
            super::equal_image(&expected, &original.expected);
        }
    }
}
