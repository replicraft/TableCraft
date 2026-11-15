//! Native UPDATE candidates compared with independently authored complete images.
use crate::{
    NativeImage, NativeQueryStorageChange, NativeUpdateQueryCreationCandidate, QueryAttribute,
    QueryCreationError, SelectQueryParameter as Parameter,
    SelectQueryParameterType as ParameterType, UpdateQueryAssignment as Assignment,
    UpdateQueryCreationDefinition as Definition, UpdateQuerySpec as Spec,
    read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, update as raw,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(61450),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn spec<'a>(assignments: &'a [Assignment<'a>]) -> Spec<'a> {
    Spec {
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
    }
}

fn request<'a>(assignments: &'a [raw::Assignment<'a>]) -> raw::Request<'a> {
    raw::Request {
        destination: "CreatedUpdate",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
        captured_at: date(),
    }
}

fn check(
    source: &raw::Source,
    expected: raw::Request<'_>,
    spec: Spec<'_>,
) -> NativeUpdateQueryCreationCandidate {
    let definition = Definition::capture(
        expected.destination,
        spec,
        expected.captured_at,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = image(&source.before)
        .prepare_update_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(candidate.before_bytes(), source.before);
    assert_eq!(candidate.candidate_bytes(), source.expected);
    assert_eq!(candidate.native_query_id(), source.native_query_id);
    assert_eq!(candidate.source_native_id(), source.source_native_id);
    assert_eq!(
        candidate.source_definition_page(),
        source.source_definition_page
    );

    let saved = read_saved_query_definition(
        &mut Cursor::new(candidate.candidate_bytes()),
        CatalogScope::new(61451),
        expected.destination,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().native_id(), source.native_query_id);
    assert_eq!(saved.origin().type_code(), 5);
    assert_eq!(saved.origin().flags(), 0x30);
    assert_eq!(
        saved.rows().len(),
        5 + expected.parameters.len()
            + expected.assignments.len()
            + usize::from(expected.selection.is_some())
    );
    let start = saved
        .rows()
        .iter()
        .find(|row| row.attribute() == Some(QueryAttribute::Start))
        .unwrap();
    assert_eq!(start.flag(), Some(0));
    let kind = saved
        .rows()
        .iter()
        .find(|row| row.attribute() == Some(QueryAttribute::Type))
        .unwrap();
    assert_eq!(kind.flag(), Some(4));
    for (ordinal, (row, assignment)) in saved
        .rows()
        .iter()
        .filter(|row| row.attribute() == Some(QueryAttribute::Column))
        .zip(expected.assignments)
        .enumerate()
    {
        assert_eq!(row.flag(), Some(0));
        assert_eq!(row.name1(), None);
        assert_eq!(row.name2(), Some(assignment.target));
        assert_eq!(row.expression(), Some(assignment.expression));
        let order = u32::try_from(ordinal + 1).unwrap().to_be_bytes();
        assert_eq!(row.order(), Some(order.as_slice()));
    }
    candidate
}

#[test]
fn complete_update_images_preserve_all_local_source_cohorts_and_storage_initialization() {
    let assignments = [Assignment {
        target: "[Items].[Id]",
        expression: "NULL",
    }];
    let literal = [raw::Assignment {
        target: "[Items].[Id]",
        expression: "NULL",
    }];
    for case in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::GeneratedPrimary,
        Case::RequiredText,
        Case::SpacedField,
        Case::MissingStorage,
    ] {
        let source = raw::source(case, request(&literal));
        let candidate = check(&source, request(&literal), spec(&assignments));
        assert_eq!(
            matches!(
                candidate.storage_change(),
                NativeQueryStorageChange::Initialized { .. }
            ),
            matches!(case, Case::MissingStorage)
        );
    }
}

#[test]
fn ordered_name2_targets_and_unbound_table2_payloads_remain_inert() {
    let assignments = [
        Assignment {
            target: "[src].[odd:name]",
            expression: "'foo'",
        },
        Assignment {
            target: "[src].[Id]",
            expression: "[Table2].[col3]",
        },
        Assignment {
            target: "[Table2].[col1]",
            expression: "[User Name]",
        },
    ];
    let literal = [
        raw::Assignment {
            target: "[src].[odd:name]",
            expression: "'foo'",
        },
        raw::Assignment {
            target: "[src].[Id]",
            expression: "[Table2].[col3]",
        },
        raw::Assignment {
            target: "[Table2].[col1]",
            expression: "[User Name]",
        },
    ];
    let parameters = [
        Parameter {
            name: "User Name",
            data_type: ParameterType::Text { length: None },
        },
        Parameter {
            name: "Forms!pick",
            data_type: ParameterType::Int32,
        },
    ];
    let literal_parameters = [
        raw::Parameter {
            name: "User Name",
            native_type: 10,
            length: None,
        },
        raw::Parameter {
            name: "[Forms!pick]",
            native_type: 4,
            length: None,
        },
    ];
    let mut typed = spec(&assignments);
    typed.source_alias = Some("src");
    typed.parameters = &parameters;
    typed.selection = Some("[Table2].[col1] IS NOT NULL");
    let mut expected = request(&literal);
    expected.source_alias = Some("src");
    expected.parameters = &literal_parameters;
    expected.selection = Some("[Table2].[col1] IS NOT NULL");
    let source = raw::source(Case::Ordinary, expected);
    check(&source, expected, typed);
}

#[test]
fn unicode_prompt_and_long_memo_creation_then_second_update_preserve_full_history() {
    let prompt = "新".repeat(255);
    let long = format!("'{}'", "新".repeat(2200));
    let assignments = [Assignment {
        target: "[Table2].[Score]",
        expression: &long,
    }];
    let literal = [raw::Assignment {
        target: "[Table2].[Score]",
        expression: &long,
    }];
    let parameters = [Parameter {
        name: &prompt,
        data_type: ParameterType::Int32,
    }];
    let literal_parameters = [raw::Parameter {
        name: &prompt,
        native_type: 4,
        length: None,
    }];
    let mut typed = spec(&assignments);
    typed.parameters = &parameters;
    let mut expected = request(&literal);
    expected.parameters = &literal_parameters;
    let source = raw::source(Case::Ordinary, expected);
    let candidate = check(&source, expected, typed);
    assert!(candidate.candidate_bytes().len() > candidate.before_bytes().len());

    let next = raw::Request {
        destination: "SecondUpdate",
        ..expected
    };
    let next_id = source.native_query_id + 1;
    let second_expected = raw::after(candidate.candidate_bytes(), next_id, next);
    let definition =
        Definition::capture(next.destination, typed, date(), &mut budget(), &|| false).unwrap();
    let second = image(candidate.candidate_bytes())
        .prepare_update_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(second.native_query_id(), next_id);
    assert_eq!(second.candidate_bytes(), second_expected);
}

#[test]
fn metadata_and_resource_refusals_never_publish_a_candidate() {
    let assignments = [Assignment {
        target: "[Id]",
        expression: "77",
    }];
    assert!(matches!(
        Definition::capture("CreatedUpdate", spec(&[]), date(), &mut budget(), &|| false),
        Err(QueryCreationError::Definition)
    ));
    assert!(
        Definition::capture(
            "CreatedUpdate",
            spec(&assignments),
            date(),
            &mut budget(),
            &|| true
        )
        .is_err()
    );
    assert!(
        Definition::capture(
            "CreatedUpdate",
            spec(&assignments),
            date(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        )
        .is_err()
    );
    let before = raw::before(Case::Ordinary);
    let mut foreign = spec(&assignments);
    foreign.table = "MissingTable";
    let definition =
        Definition::capture("CreatedUpdate", foreign, date(), &mut budget(), &|| false).unwrap();
    assert!(
        image(&before)
            .prepare_update_query_creation(definition, &mut budget(), &|| false)
            .is_err()
    );
    assert_eq!(image(&before).as_bytes(), before);
}
