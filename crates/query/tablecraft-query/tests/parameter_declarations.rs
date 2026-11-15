use tablecraft_core::values::Value;
use tablecraft_query::{
    ParameterDeclarationFamily, ParameterType, QueryError, prepare, resolve_parameter_declaration,
    resolve_parameter_type, source::MemorySource,
};
use tablecraft_schema::ScalarType;
use tablecraft_sql::parse_query;

#[test]
fn binary_families_stay_distinct_while_binding_the_same_exact_carrier() {
    let source = MemorySource::default();
    for (family, aliases) in [
        (
            ParameterDeclarationFamily::Binary,
            ["BINARY", "VARBINARY", "BINARY VARYING", "BIT VARYING"],
        ),
        (
            ParameterDeclarationFamily::LongBinary,
            ["IMAGE", "LONGBINARY", "GENERAL", "OLEOBJECT"],
        ),
    ] {
        for alias in aliases {
            let sql = format!("PARAMETERS P {alias}; SELECT P");
            let parsed = parse_query(&sql, Default::default()).unwrap();
            let declaration = &parsed.query().parameters[0].data_type;
            let resolved = resolve_parameter_declaration(declaration).unwrap();
            assert_eq!(resolved.family(), Some(family), "{alias}");
            assert_eq!(
                resolved.parameter_type(),
                resolve_parameter_type(declaration).unwrap()
            );
            let ParameterType::Scalar(descriptor) = resolved.parameter_type() else {
                panic!("Binary scalar declaration");
            };
            assert_eq!(descriptor.scalar_type(), ScalarType::Binary);

            let prepared = prepare(parsed.query(), &source).unwrap();
            let parameters = [("P", Value::Binary(vec![0, 255, 0, 127]))];
            let result = prepared
                .execute(&source, &parameters, Default::default())
                .unwrap();
            assert_eq!(&result.rows()[0][0], &parameters[0].1);
            assert!(
                prepared
                    .execute(
                        &source,
                        &[("P", Value::Text("not binary".into()))],
                        Default::default(),
                    )
                    .is_err()
            );
        }
    }
}

#[test]
fn text_and_decimal_synonyms_preserve_exact_constraints() {
    let source = MemorySource::default();
    for spelling in ["TEXT(7)", "CHAR(7)", "NATIONAL CHARACTER VARYING(7)"] {
        let sql = format!("PARAMETERS P {spelling}; SELECT P");
        let parsed = parse_query(&sql, Default::default()).unwrap();
        let resolved =
            resolve_parameter_declaration(&parsed.query().parameters[0].data_type).unwrap();
        assert_eq!(resolved.family(), Some(ParameterDeclarationFamily::Text));
        let ParameterType::Scalar(descriptor) = resolved.parameter_type() else {
            panic!("Text scalar declaration");
        };
        assert_eq!(descriptor.max_text_characters(), Some(7));
        let prepared = prepare(parsed.query(), &source).unwrap();
        assert!(
            prepared
                .execute(
                    &source,
                    &[("P", Value::Text("12345678".into()))],
                    Default::default(),
                )
                .is_err()
        );
    }

    for spelling in ["DECIMAL(12,4)", "NUMERIC(12,4)", "DEC(12,4)"] {
        let sql = format!("PARAMETERS P {spelling}; SELECT P");
        let parsed = parse_query(&sql, Default::default()).unwrap();
        let resolved =
            resolve_parameter_declaration(&parsed.query().parameters[0].data_type).unwrap();
        assert_eq!(resolved.family(), Some(ParameterDeclarationFamily::Decimal));
        let ParameterType::Scalar(descriptor) = resolved.parameter_type() else {
            panic!("Decimal scalar declaration");
        };
        let constraints = descriptor.decimal_constraints().unwrap();
        assert_eq!(constraints.precision(), 12);
        assert_eq!(constraints.scale(), 4);
    }
}

#[test]
fn carrier_only_aliases_remain_usable_without_asserting_parameter_equivalence() {
    let source = MemorySource::default();
    for (spelling, scalar) in [
        ("LONGTEXT", ScalarType::Text),
        ("MEMO", ScalarType::Text),
        ("LONGCHAR", ScalarType::Text),
        ("NOTE", ScalarType::Text),
        ("NTEXT", ScalarType::Text),
    ] {
        let sql = format!("PARAMETERS P {spelling}; SELECT P");
        let parsed = parse_query(&sql, Default::default()).unwrap();
        let declaration = &parsed.query().parameters[0].data_type;
        let resolved = resolve_parameter_declaration(declaration).unwrap();
        assert_eq!(resolved.family(), None, "{spelling}");
        assert_eq!(
            resolved.parameter_type(),
            resolve_parameter_type(declaration).unwrap()
        );
        let ParameterType::Scalar(descriptor) = resolved.parameter_type() else {
            panic!("legacy scalar declaration");
        };
        assert_eq!(descriptor.scalar_type(), scalar);
        let prepared = prepare(parsed.query(), &source).unwrap();
        let result = prepared
            .execute(&source, &[("P", Value::Null)], Default::default())
            .unwrap();
        assert_eq!(result.rows()[0][0], Value::Null);
    }

    // TIMESTAMP is retained by the existing resolver for constructed models;
    // this does not expand the syntax parser's declaration allowlist.
    let mut timestamp = parse_query("PARAMETERS P DATETIME; SELECT P", Default::default())
        .unwrap()
        .into_query();
    timestamp.parameters[0].data_type.name = "TIMESTAMP".into();
    let resolved = resolve_parameter_declaration(&timestamp.parameters[0].data_type).unwrap();
    assert_eq!(resolved.family(), None);
    let ParameterType::Scalar(descriptor) = resolved.parameter_type() else {
        panic!("legacy Timestamp carrier");
    };
    assert_eq!(descriptor.scalar_type(), ScalarType::DateTime);
    let prepared = prepare(&timestamp, &source).unwrap();
    assert_eq!(
        prepared
            .execute(&source, &[("P", Value::Null)], Default::default())
            .unwrap()
            .rows(),
        &[vec![Value::Null]],
    );

    let parsed = parse_query("PARAMETERS P TEXT; SELECT P", Default::default()).unwrap();
    let resolved = resolve_parameter_declaration(&parsed.query().parameters[0].data_type).unwrap();
    assert_eq!(resolved.family(), Some(ParameterDeclarationFamily::Text));
    let ParameterType::Scalar(descriptor) = resolved.parameter_type() else {
        panic!("unsized Text parameter");
    };
    assert_eq!(descriptor.max_text_characters(), None);
}

#[test]
fn invalid_constraints_remain_closed_in_both_resolver_and_binder() {
    let source = MemorySource::default();
    for (name, arguments) in [
        ("BINARY", vec![16]),
        ("LONGBINARY", vec![16]),
        ("TEXT", vec![0]),
        ("VALUE", vec![1]),
        ("TIMESTAMP", vec![2]),
        ("DECIMAL", vec![1, 2]),
    ] {
        // Constructed models also cross the binder; parser refusal must not
        // substitute for the resolver's own constraint checks.
        let mut query = parse_query("PARAMETERS P VALUE; SELECT P", Default::default())
            .unwrap()
            .into_query();
        query.parameters[0].data_type.name = name.into();
        query.parameters[0].data_type.arguments = arguments;
        let declaration = &query.parameters[0].data_type;
        assert!(matches!(
            resolve_parameter_declaration(declaration),
            Err(QueryError::Unsupported)
        ));
        assert!(matches!(
            resolve_parameter_type(declaration),
            Err(QueryError::Unsupported)
        ));
        assert!(matches!(
            prepare(&query, &source),
            Err(QueryError::Unsupported)
        ));
    }
}
