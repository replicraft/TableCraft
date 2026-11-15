//! Source grammar, legacy family and resource controls publish no candidate.
use super::{
    Assignment, Definition, Projection, budget, check, date, image, oracle, raw_update,
    select_spec, update_request, update_spec,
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
