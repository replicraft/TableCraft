//! Source grammar, legacy family and resource controls publish no candidate.
mod roles;

use super::{
    Assignment, Definition, Projection, budget, check, date, image, oracle, raw_select, raw_update,
    select_request, select_spec, update_request, update_spec,
};
use crate::{
    InspectError, QueryAttribute, QueryDefinitionReplacementError as Error, QueryReplacementError,
    SelectQueryReplacementDefinition, read_saved_query_definition,
};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, local_tables,
};

#[test]
fn source_observation_refuses_family_disagreement_foreign_storage_and_unknown_target() {
    let literal = [raw_update::Assignment {
        target: "[Score]",
        expression: "77",
    }];
    let source = raw_update::source(Case::Ordinary, update_request(&literal));
    let typed = [Assignment {
        target: "[Score]",
        expression: "77",
    }];
    let row = super::catalog_row(&source.expected, source.native_query_id);
    let mut wrong_family = source.expected.clone();
    wrong_family[row + 28..row + 32].copy_from_slice(&0_u32.to_le_bytes());
    let foreign_storage = local_tables::foreign_user_data_owner(source.expected.clone());
    for before in [&wrong_family, &foreign_storage] {
        assert!(matches!(
            image(before).inspect_query_definition_replacement_source(
                "Target",
                &mut budget(),
                &|| false
            ),
            Err(Error::Source | Error::Inspect(_))
        ));
        let definition = Definition::capture_update(
            "Target",
            update_spec(&typed),
            date(45030.5),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(matches!(
            image(before)
                .prepare_query_definition_replacement(definition, &mut budget(), &|| false),
            Err(Error::Source | Error::Inspect(_))
        ));
        super::equal_image(image(before).as_bytes(), before);
    }
    assert!(
        image(&source.expected)
            .inspect_query_definition_replacement_source("Missing", &mut budget(), &|| false)
            .is_err()
    );
    let definition = Definition::capture_update(
        "Missing",
        update_spec(&typed),
        date(45030.5),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(
        image(&source.expected)
            .prepare_query_definition_replacement(definition, &mut budget(), &|| false)
            .is_err()
    );
    super::equal_image(image(&source.expected).as_bytes(), &source.expected);

    // The new operation cannot widen the legacy SELECT-only source language.
    let projections = [Projection::Expression {
        expression: "[Id]",
        alias: None,
    }];
    let old = SelectQueryReplacementDefinition::capture(
        "Target",
        select_spec(&projections),
        date(45030.5),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(&source.expected).prepare_select_query_replacement(old, &mut budget(), &|| false),
        Err(QueryReplacementError::Source)
    ));
}

#[test]
fn declaration_cancel_budget_and_actual_page_fit_failures_preserve_before() {
    let literal = [raw_update::Assignment {
        target: "[Score]",
        expression: "NULL",
    }];
    let typed = [Assignment {
        target: "[Score]",
        expression: "NULL",
    }];
    let source = raw_update::source(Case::Ordinary, update_request(&literal));
    assert!(matches!(
        Definition::capture_update(
            "Target",
            update_spec(&[]),
            date(1.0),
            &mut budget(),
            &|| false
        ),
        Err(Error::Definition)
    ));
    assert!(matches!(
        Definition::capture_update(
            "Target",
            update_spec(&typed),
            date(1.0),
            &mut budget(),
            &|| true
        ),
        Err(Error::Inspect(InspectError::Cancelled))
    ));
    assert!(matches!(
        Definition::capture_update(
            "Target",
            update_spec(&typed),
            date(1.0),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        ),
        Err(Error::Inspect(_))
    ));
    for cancelled in [false, true] {
        let definition = Definition::capture_update(
            "Target",
            update_spec(&typed),
            date(1.0),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let mut work = if cancelled {
            budget()
        } else {
            ResourceBudget::new(0, 0, 0)
        };
        assert!(matches!(
            image(&source.expected).prepare_query_definition_replacement(
                definition,
                &mut work,
                &|| cancelled
            ),
            Err(Error::Inspect(_))
        ));
        assert!(matches!(
            image(&source.expected).inspect_query_definition_replacement_source(
                "Target",
                &mut work,
                &|| cancelled
            ),
            Err(Error::Inspect(_))
        ));
    }
    let mut unknown = update_spec(&typed);
    unknown.table = "MissingTable";
    let definition =
        Definition::capture_update("Target", unknown, date(1.0), &mut budget(), &|| false).unwrap();
    assert!(matches!(
        image(&source.expected).prepare_query_definition_replacement(
            definition,
            &mut budget(),
            &|| false
        ),
        Err(Error::Inspect(InspectError::UnknownTable))
    ));

    // Individually valid inline roles exceed the represented DATA directory and
    // record space. This is a physical-fit control, not an Access count limit.
    let too_many = [Assignment {
        target: "[Score]",
        expression: "[Score] + 1",
    }; 100];
    let definition = Definition::capture_update(
        "Target",
        update_spec(&too_many),
        date(1.0),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(&source.expected).prepare_query_definition_replacement(
            definition,
            &mut budget(),
            &|| false
        ),
        Err(Error::Source)
    ));
    super::equal_image(image(&source.expected).as_bytes(), &source.expected);
}

#[test]
fn selected_parameter_language_is_checked_without_reinterpreting_unrelated_update_bodies() {
    let literal = [raw_update::Assignment {
        target: "[Score]",
        expression: "77",
    }];
    let typed = [Assignment {
        target: "[Score]",
        expression: "88",
    }];
    for parameter in [
        raw_update::Parameter {
            name: "UnknownType",
            native_type: 99,
            length: None,
        },
        raw_update::Parameter {
            name: "InvalidLongLength",
            native_type: 4,
            length: Some(1),
        },
    ] {
        let parameters = [parameter];
        let mut previous = update_request(&literal);
        previous.parameters = &parameters;
        let selected = raw_update::source(Case::Ordinary, previous);
        assert!(matches!(
            image(&selected.expected).inspect_query_definition_replacement_source(
                "Target",
                &mut budget(),
                &|| false,
            ),
            Err(Error::Source)
        ));
        let definition = Definition::capture_update(
            "Target",
            update_spec(&typed),
            date(45040.5),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(matches!(
            image(&selected.expected).prepare_query_definition_replacement(
                definition,
                &mut budget(),
                &|| false,
            ),
            Err(Error::Source)
        ));
        super::equal_image(image(&selected.expected).as_bytes(), &selected.expected);

        let valid = raw_update::source(Case::Ordinary, update_request(&literal));
        let unrelated = raw_update::Request {
            destination: "UnrelatedUnknownParameter",
            ..previous
        };
        let before = raw_update::after(&valid.expected, valid.native_query_id + 1, unrelated);
        let changed = [raw_update::Assignment {
            target: "[Score]",
            expression: "88",
        }];
        let expected = oracle::after(
            &before,
            valid.native_query_id,
            oracle::Body::Update(update_request(&changed)),
            date(45040.5),
        );
        let definition = Definition::capture_update(
            "Target",
            update_spec(&typed),
            date(45040.5),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let candidate = check(
            &before,
            &expected,
            valid.native_query_id,
            definition,
            date(45040.5),
        );
        let saved = read_saved_query_definition(
            &mut image(candidate.candidate_bytes()).reader(),
            tablecraft_model::CatalogScope::new(62036),
            "UnrelatedUnknownParameter",
            &mut budget(),
            &|| false,
        )
        .unwrap();
        let preserved = saved
            .rows()
            .iter()
            .find(|row| row.attribute() == Some(QueryAttribute::Parameter))
            .unwrap();
        assert_eq!(preserved.flag(), Some(parameter.native_type));
        assert_eq!(preserved.extra(), parameter.length);
    }
}

fn refuse_selected_read_metadata(before: &[u8]) {
    let projections = [Projection::Expression {
        expression: "[Id]",
        alias: Some("After"),
    }];
    assert!(matches!(
        image(before).inspect_select_query_replacement_source("Target", &mut budget(), &|| false),
        Err(QueryReplacementError::Source)
    ));
    let old = SelectQueryReplacementDefinition::capture(
        "Target",
        select_spec(&projections),
        date(45050.5),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(before).prepare_select_query_replacement(old, &mut budget(), &|| false),
        Err(QueryReplacementError::Source)
    ));
    assert!(matches!(
        image(before)
            .inspect_query_definition_replacement_source("Target", &mut budget(), &|| false),
        Err(Error::Source)
    ));
    let definition = Definition::capture_select(
        "Target",
        select_spec(&projections),
        date(45050.5),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(before).prepare_query_definition_replacement(definition, &mut budget(), &|| false),
        Err(Error::Source)
    ));
}

fn accept_read_metadata(before: &[u8], native_id: i32) {
    assert_eq!(
        image(before)
            .inspect_select_query_replacement_source("Target", &mut budget(), &|| false)
            .unwrap(),
        native_id,
    );
    assert_eq!(
        image(before)
            .inspect_query_definition_replacement_source("Target", &mut budget(), &|| false)
            .unwrap(),
        native_id,
    );
    let projections = [Projection::Expression {
        expression: "[Id]",
        alias: Some("After"),
    }];
    let literal = [raw_select::Projection {
        expression: "[Id]",
        alias: Some("After"),
    }];
    let expected = oracle::after(
        before,
        native_id,
        oracle::Body::Select(select_request(&literal)),
        date(45050.5),
    );
    let old = SelectQueryReplacementDefinition::capture(
        "Target",
        select_spec(&projections),
        date(45050.5),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = image(before)
        .prepare_select_query_replacement(old, &mut budget(), &|| false)
        .unwrap();
    super::equal_image(candidate.candidate_bytes(), &expected);
    let definition = Definition::capture_select(
        "Target",
        select_spec(&projections),
        date(45050.5),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    check(before, &expected, native_id, definition, date(45050.5));
}

#[test]
fn both_native_replacement_profiles_reject_unknown_selected_boundary_flags_only() {
    let projection = [raw_select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let source = raw_select::source(Case::Ordinary, select_request(&projection));
    for end in [false, true] {
        let mut selected = source.expected.clone();
        oracle::set_boundary_flag(&mut selected, source.native_query_id, end, 99);
        refuse_selected_read_metadata(&selected);

        let mut known_zero = source.expected.clone();
        oracle::set_boundary_flag(&mut known_zero, source.native_query_id, end, 0);
        accept_read_metadata(&known_zero, source.native_query_id);

        let unrelated_id = source.native_query_id + 1;
        let unrelated = raw_select::Request {
            destination: "Unrelated",
            ..select_request(&projection)
        };
        let mut before = raw_select::after(&source.expected, unrelated_id, unrelated);
        oracle::set_boundary_flag(&mut before, unrelated_id, end, 99);
        accept_read_metadata(&before, source.native_query_id);
    }
}

#[test]
fn both_native_replacement_profiles_validate_selected_parameter_tags_and_extra_cells() {
    let projection = [raw_select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    for (tag, length) in [(99, None), (4, Some(1)), (10, Some(-1))] {
        let parameters = [raw_select::Parameter {
            name: "P",
            native_type: tag,
            length,
        }];
        let request = raw_select::Request {
            parameters: &parameters,
            ..select_request(&projection)
        };
        let selected = raw_select::source(Case::Ordinary, request);
        refuse_selected_read_metadata(&selected.expected);

        let valid = raw_select::source(Case::Ordinary, select_request(&projection));
        let unrelated = raw_select::Request {
            destination: "Unrelated",
            ..request
        };
        let before = raw_select::after(&valid.expected, valid.native_query_id + 1, unrelated);
        accept_read_metadata(&before, valid.native_query_id);
    }
    for (tag, length) in [
        (0, None),
        (1, None),
        (2, None),
        (3, None),
        (4, None),
        (5, None),
        (6, None),
        (7, None),
        (8, None),
        (9, None),
        (10, None),
        (10, Some(0)),
        (10, Some(31)),
        (11, None),
        (15, None),
    ] {
        let parameters = [raw_select::Parameter {
            name: "P",
            native_type: tag,
            length,
        }];
        let request = raw_select::Request {
            parameters: &parameters,
            ..select_request(&projection)
        };
        let selected = raw_select::source(Case::Ordinary, request);
        accept_read_metadata(&selected.expected, selected.native_query_id);
    }
}
