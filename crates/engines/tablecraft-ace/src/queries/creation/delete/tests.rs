//! Native DELETE declaration candidates checked against independent complete images.
use crate::{
    DeleteQueryCreationDefinition as Definition, DeleteQuerySpec as Spec,
    DeleteQueryTargets as Targets, NativeDeleteQueryCreationCandidate, NativeImage,
    NativeQueryStorageChange, QueryAttribute, QueryCreationError,
    SelectQueryParameter as Parameter, SelectQueryParameterType as ParameterType,
    read_saved_query_definition,
};
use std::io::Cursor;
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    delete as raw, local_select::Case, select, update,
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
        CatalogScope::new(62450),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn spec<'a>(targets: Targets<'a>) -> Spec<'a> {
    Spec {
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets,
        distinct_row: false,
        selection: None,
    }
}

fn request<'a>(targets: Option<&'a [&'a str]>) -> raw::Request<'a> {
    raw::Request {
        destination: "CreatedDelete",
        table: "Items",
        source_alias: None,
        parameters: &[],
        targets,
        distinct_row: false,
        selection: None,
        captured_at: date(),
    }
}

fn check(
    source: &raw::Source,
    expected: raw::Request<'_>,
    typed: Spec<'_>,
) -> NativeDeleteQueryCreationCandidate {
    let definition = Definition::capture(
        expected.destination,
        typed,
        expected.captured_at,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let candidate = image(&source.before)
        .prepare_delete_query_creation(definition, &mut budget(), &|| false)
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
        CatalogScope::new(62451),
        expected.destination,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(saved.origin().native_id(), source.native_query_id);
    assert_eq!(saved.origin().type_code(), 5);
    assert_eq!(saved.origin().flags(), 0x20);
    assert_eq!(
        saved.rows().len(),
        5 + expected.parameters.len()
            + expected.targets.map_or(0, <[_]>::len)
            + usize::from(expected.selection.is_some())
    );
    let kind = saved
        .rows()
        .iter()
        .find(|row| row.attribute() == Some(QueryAttribute::Type))
        .unwrap();
    assert_eq!(kind.flag(), Some(5));
    let flags = saved
        .rows()
        .iter()
        .find(|row| row.attribute() == Some(QueryAttribute::Flags))
        .unwrap();
    assert_eq!(
        flags.flag(),
        Some(i16::from(expected.targets.is_none()) | if expected.distinct_row { 8 } else { 0 })
    );
    let columns: Vec<_> = saved
        .rows()
        .iter()
        .filter(|row| row.attribute() == Some(QueryAttribute::Column))
        .collect();
    assert_eq!(columns.len(), expected.targets.map_or(0, <[_]>::len));
    for (ordinal, (row, target)) in columns
        .into_iter()
        .zip(expected.targets.unwrap_or(&[]))
        .enumerate()
    {
        assert_eq!(row.expression(), Some(*target));
        assert_eq!(row.name1(), None);
        assert_eq!(row.name2(), None);
        assert_eq!(row.flag(), Some(0));
        assert_eq!(row.extra(), None);
        let order = u32::try_from(ordinal + 1).unwrap().to_be_bytes();
        assert_eq!(row.order(), Some(order.as_slice()));
    }
    candidate
}

#[test]
fn complete_delete_images_preserve_real_source_cohorts_and_missing_storage_initialization() {
    for case in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::GeneratedPrimary,
        Case::RequiredText,
        Case::SpacedField,
        Case::MissingStorage,
    ] {
        for targets in [None, Some(&["[Items].*"][..])] {
            let expected = request(targets);
            let source = raw::source(case, expected);
            let candidate = check(
                &source,
                expected,
                spec(targets.map_or(Targets::All, Targets::Expressions)),
            );
            assert_eq!(
                matches!(
                    candidate.storage_change(),
                    NativeQueryStorageChange::Initialized { .. }
                ),
                matches!(case, Case::MissingStorage)
            );
        }
    }
}

#[test]
fn ordered_field_list_alias_distinctrow_and_unbound_where_remain_inert_metadata() {
    let targets = ["[src].[Id]", "[Table2].[col1]", "[src].[odd:name]"];
    let mut expected = request(Some(&targets));
    expected.source_alias = Some("src");
    expected.distinct_row = true;
    expected.selection = Some("NeverRunMe([Table2].[col1]) > 0");
    let mut typed = spec(Targets::Expressions(&targets));
    typed.source_alias = expected.source_alias;
    typed.distinct_row = true;
    typed.selection = expected.selection;
    let source = raw::source(Case::SpacedField, expected);
    let candidate = check(&source, expected, typed);
    assert_eq!(candidate.definition().table(), "Items");
    assert_eq!(candidate.definition().source_alias(), Some("src"));
    assert!(candidate.definition().distinct_row());
    assert_eq!(candidate.definition().targets().unwrap(), targets);
}

#[test]
fn every_native_parameter_family_has_independent_literal_cells_and_order() {
    let kinds = [
        ParameterType::Value,
        ParameterType::Boolean,
        ParameterType::Byte,
        ParameterType::Int16,
        ParameterType::Int32,
        ParameterType::Currency,
        ParameterType::Single,
        ParameterType::Double,
        ParameterType::DateTime,
        ParameterType::Binary,
        ParameterType::Text { length: Some(31) },
        ParameterType::LongBinary,
        ParameterType::Guid,
    ];
    let names: Vec<_> = (0..13).map(|index| format!("Prompt{index}")).collect();
    let typed_parameters: Vec<_> = names
        .iter()
        .zip(kinds)
        .map(|(name, data_type)| Parameter { name, data_type })
        .collect();
    let native_tags = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 15];
    let raw_parameters: Vec<_> = names
        .iter()
        .zip(native_tags)
        .map(|(name, native_type)| select::Parameter {
            name,
            native_type,
            length: (native_type == 10).then_some(31),
        })
        .collect();
    let mut expected = request(None);
    expected.parameters = &raw_parameters;
    expected.selection = Some("[Prompt4] = [Items].[Id]");
    let mut typed = spec(Targets::All);
    typed.parameters = &typed_parameters;
    typed.selection = expected.selection;
    let source = raw::source(Case::Ordinary, expected);
    check(&source, expected, typed);
}

#[test]
fn cumulative_long_memo_delete_preserves_select_update_and_previous_delete_definitions() {
    let assignments = [update::Assignment {
        target: "[Id]",
        expression: "77",
    }];
    let prior = update::source(
        Case::Ordinary,
        update::Request {
            destination: "ExistingUpdate",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: &assignments,
            selection: None,
            captured_at: date(),
        },
    );
    let text = format!("NeverRunMe('{}')", "long 新".repeat(300));
    let targets = ["[Items].*", "[Table2].[col1]"];
    let mut expected = request(Some(&targets));
    expected.selection = Some(&text);
    let mut typed = spec(Targets::Expressions(&targets));
    typed.selection = Some(&text);
    let expected_id = prior.native_query_id + 1;
    let after = raw::after(&prior.expected, expected_id, expected);
    let definition =
        Definition::capture(expected.destination, typed, date(), &mut budget(), &|| {
            false
        })
        .unwrap();
    let first = image(&prior.expected)
        .prepare_delete_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(first.native_query_id(), expected_id);
    assert_eq!(first.candidate_bytes(), after);
    assert!(after.len() > prior.expected.len());
    let next = raw::Request {
        destination: "SecondDelete",
        ..expected
    };
    let next_expected = raw::after(&after, expected_id + 1, next);
    let definition =
        Definition::capture(next.destination, typed, date(), &mut budget(), &|| false).unwrap();
    let second = image(&after)
        .prepare_delete_query_creation(definition, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(second.native_query_id(), expected_id + 1);
    assert_eq!(second.candidate_bytes(), next_expected);
}

#[test]
fn invalid_declarations_source_geometry_and_caller_limits_never_publish_candidates() {
    for targets in [Targets::Expressions(&[]), Targets::Expressions(&[""])] {
        assert!(matches!(
            Definition::capture(
                "CreatedDelete",
                spec(targets),
                date(),
                &mut budget(),
                &|| false
            ),
            Err(QueryCreationError::Definition)
        ));
    }
    assert!(
        Definition::capture(
            "CreatedDelete",
            spec(Targets::All),
            date(),
            &mut budget(),
            &|| true
        )
        .is_err()
    );
    assert!(
        Definition::capture(
            "CreatedDelete",
            spec(Targets::All),
            date(),
            &mut ResourceBudget::new(0, 0, 0),
            &|| false
        )
        .is_err()
    );
    let before = raw::before(Case::Ordinary);
    let mut missing = spec(Targets::All);
    missing.table = "MissingTable";
    let definition =
        Definition::capture("CreatedDelete", missing, date(), &mut budget(), &|| false).unwrap();
    assert!(
        image(&before)
            .prepare_delete_query_creation(definition, &mut budget(), &|| false)
            .is_err()
    );
    for cancelled in [false, true] {
        let definition = Definition::capture(
            "CreatedDelete",
            spec(Targets::All),
            date(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(
            image(&before)
                .prepare_delete_query_creation(
                    definition,
                    &mut ResourceBudget::new(0, 0, 0),
                    &|| cancelled
                )
                .is_err()
        );
    }
    let mut broken = before;
    broken[8 * 4096] = 0;
    let definition = Definition::capture(
        "CreatedDelete",
        spec(Targets::All),
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(
        image(&broken)
            .prepare_delete_query_creation(definition, &mut budget(), &|| false)
            .is_err()
    );
}
