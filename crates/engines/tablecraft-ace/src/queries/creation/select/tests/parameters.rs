//! Literal native declaration tags and stored prompt geometry.
use super::*;

#[test]
fn ordered_parameter_families_preserve_native_tags_lengths_and_dynamic_value() {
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
        ParameterType::Text { length: Some(17) },
        ParameterType::LongBinary,
        ParameterType::Guid,
    ];
    let names = [
        "Any", "YesNo", "Small", "Short", "Long", "Money", "Float", "Double", "Date", "Bytes",
        "Text", "Blob", "Guid",
    ];
    let parameters: Vec<_> = names
        .iter()
        .zip(kinds)
        .map(|(name, data_type)| Parameter { name, data_type })
        .collect();
    // These are literal native declaration facts, independent of enum encoding.
    let tags = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 15];
    let raw_parameters: Vec<_> = names
        .iter()
        .zip(tags)
        .map(|(name, native_type)| raw::Parameter {
            name,
            native_type,
            length: (native_type == 10).then_some(17),
        })
        .collect();
    let projections = [Projection::Expression {
        expression: "[Any]",
        alias: Some("Value"),
    }];
    let raw_projections = [raw::Projection {
        expression: "[Any]",
        alias: Some("Value"),
    }];
    let mut spec = plain(&projections);
    spec.parameters = &parameters;
    spec.predicate.top = Some(Top {
        count: 100,
        percent: true,
    });
    let mut expected = request(&raw_projections);
    expected.parameters = &raw_parameters;
    expected.flags = 48;
    expected.top = Some("100");
    let source = raw::source(Case::MissingStorage, expected);
    let candidate = check(&source, expected, spec, &[None]);
    let saved = read_saved_query_definition(
        &mut Cursor::new(candidate.candidate_bytes()),
        CatalogScope::new(54002),
        "Created",
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let rows: Vec<_> = saved
        .rows()
        .iter()
        .filter(|row| row.attribute() == Some(QueryAttribute::Parameter))
        .collect();
    assert_eq!(rows.len(), names.len());
    for ((row, name), tag) in rows.into_iter().zip(names).zip(tags) {
        assert_eq!(row.name1(), Some(name));
        assert_eq!(row.flag(), Some(tag));
        assert_eq!(row.extra(), (tag == 10).then_some(17));
        assert_eq!(row.expression(), None);
        assert_eq!(row.name2(), None);
    }
}

#[test]
fn literal_prompt_brackets_and_short_text_width_survive_full_image_creation() {
    let plain_name = "N".repeat(255);
    let logical_control = format!("{}!Q", "L".repeat(251));
    let stored_control = format!("[{logical_control}]");
    assert_eq!(plain_name.encode_utf16().count(), 255);
    assert_eq!(stored_control.encode_utf16().count(), 255);
    let parameters = [
        Parameter {
            name: &plain_name,
            data_type: ParameterType::Int32,
        },
        Parameter {
            name: &logical_control,
            data_type: ParameterType::Text { length: None },
        },
    ];
    let raw_parameters = [
        raw::Parameter {
            name: &plain_name,
            native_type: 4,
            length: None,
        },
        raw::Parameter {
            name: &stored_control,
            native_type: 10,
            length: None,
        },
    ];
    let projections = [Projection::Expression {
        expression: "1",
        alias: Some("\u{feff}Heading"),
    }];
    let raw_projections = [raw::Projection {
        expression: "1",
        alias: Some("\u{feff}Heading"),
    }];
    let mut spec = plain(&projections);
    spec.parameters = &parameters;
    spec.predicate.top = Some(Top {
        count: 0,
        percent: false,
    });
    let mut expected = request(&raw_projections);
    expected.destination = "\u{feff}Created";
    expected.parameters = &raw_parameters;
    expected.flags = 16;
    expected.top = Some("0");
    let source = raw::source(Case::MissingStorage, expected);
    check(&source, expected, spec, &[None]);
}

#[test]
fn full_native_after_accepts_a_255_utf16_unit_765_utf8_byte_literal_prompt() {
    let prompt = "新".repeat(255);
    assert_eq!(prompt.encode_utf16().count(), 255);
    assert_eq!(prompt.len(), 765);
    let projections = [field("Id", None, None)];
    let raw_projections = [raw::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let parameters = [Parameter {
        name: &prompt,
        data_type: ParameterType::Int32,
    }];
    let raw_parameters = [raw::Parameter {
        name: &prompt,
        native_type: 4,
        length: None,
    }];
    let mut expected = request(&raw_projections);
    expected.parameters = &raw_parameters;
    let source = raw::source(Case::Ordinary, expected);
    let mut spec = plain(&projections);
    spec.parameters = &parameters;
    check(&source, expected, spec, &[Some(0)]);
}
