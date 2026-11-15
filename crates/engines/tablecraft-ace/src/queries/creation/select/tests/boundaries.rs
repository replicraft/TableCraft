//! Repeat creation and source/declaration boundaries without applying bytes.
use super::*;
use crate::InspectError;
use tablecraft_testkit::fixtures::access::saved_queries::creation::local_tables;

#[test]
fn second_creation_keeps_the_first_definition_and_allocates_the_next_real_identity() {
    let projections = [field("Score", None, Some("Value"))];
    let raw_projections = [raw::Projection {
        expression: "[Score]",
        alias: Some("Value"),
    }];
    let expected = request(&raw_projections);
    let source = raw::source(Case::Ordinary, expected);
    let first = check(&source, expected, plain(&projections), &[Some(1)]);
    let mut second_request = expected;
    second_request.destination = "Copied";
    let second_id = source.native_query_id.checked_add(1).unwrap();
    let second_expected = raw::after(first.candidate_bytes(), second_id, second_request);
    let definition = Definition::capture(
        "Copied",
        plain(&projections),
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let second = image(first.candidate_bytes())
        .prepare_select_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(second.native_query_id(), second_id);
    assert_eq!(second.before_bytes(), first.candidate_bytes());
    assert_eq!(second.candidate_bytes(), second_expected);
    let first_read = read_saved_query_definition(
        &mut Cursor::new(second.candidate_bytes()),
        CatalogScope::new(54003),
        "Created",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(first_read.origin().native_id(), source.native_query_id);
    let column = first_read
        .rows()
        .iter()
        .find(|row| row.attribute() == Some(QueryAttribute::Column))
        .unwrap();
    assert_eq!(column.expression(), Some("[Score]"));
    assert_eq!(column.name1(), Some("Value"));
    let collision = Definition::capture(
        "Created",
        plain(&projections),
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(second.candidate_bytes()).prepare_select_query_creation(
            collision,
            &mut budget(),
            &|| false
        ),
        Err(QueryCreationError::Definition)
    ));
}

#[test]
fn foreign_user_data_ownership_refuses_before_any_candidate_is_published() {
    let projections = [Projection::Expression {
        expression: "1 / 0",
        alias: Some("Value"),
    }];
    let raw_projections = [raw::Projection {
        expression: "1 / 0",
        alias: Some("Value"),
    }];
    let expected = request(&raw_projections);
    let source = raw::source(Case::Empty, expected);
    check(&source, expected, plain(&projections), &[None]);
    let foreign = local_tables::foreign_user_data_owner(raw::before(Case::Empty));
    let definition = Definition::capture(
        "Created",
        plain(&projections),
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        image(&foreign).prepare_select_query_creation(definition, &mut budget(), &|| false),
        Err(QueryCreationError::Source | QueryCreationError::Inspect(_))
    ));
    // Immutable capture cannot mutate either the corrupted or positive source.
    assert_eq!(
        foreign,
        local_tables::foreign_user_data_owner(raw::before(Case::Empty))
    );
    assert_eq!(source.before, raw::before(Case::Empty));
}

#[test]
fn malformed_prompt_geometry_and_declaration_resources_remain_typed() {
    let projections = [field("Id", None, None)];
    let duplicate = [
        Parameter {
            name: "Prompt",
            data_type: ParameterType::Int32,
        },
        Parameter {
            name: "prompt",
            data_type: ParameterType::Double,
        },
    ];
    let too_wide = format!("{}!Q", "L".repeat(252));
    let wide_parameters = [Parameter {
        name: &too_wide,
        data_type: ParameterType::Int32,
    }];
    let invalid_text = [Parameter {
        name: "Text",
        data_type: ParameterType::Text { length: Some(0) },
    }];
    for parameters in [&duplicate[..], &wide_parameters, &invalid_text] {
        let mut spec = plain(&projections);
        spec.parameters = parameters;
        assert!(matches!(
            Definition::capture("Created", spec, date(), &mut budget(), &|| false),
            Err(QueryCreationError::Definition)
        ));
    }
    assert!(matches!(
        Definition::capture(
            "Created",
            plain(&projections),
            date(),
            &mut budget(),
            &|| true
        ),
        Err(QueryCreationError::Inspect(InspectError::Cancelled))
    ));
    let mut exhausted = ResourceBudget::new(0, 0, 0);
    assert!(matches!(
        Definition::capture(
            "Created",
            plain(&projections),
            date(),
            &mut exhausted,
            &|| false
        ),
        Err(QueryCreationError::Inspect(InspectError::Limit(_)))
    ));
}
