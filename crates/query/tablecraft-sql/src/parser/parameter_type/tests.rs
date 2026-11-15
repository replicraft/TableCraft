use crate::{ParseLimits, parse_parameter_type_strict};

#[test]
fn parameter_cell_uses_actual_alias_arguments_and_refuses_statement_suffixes() {
    for (input, name, arguments) in [
        ("INTEGER", "INTEGER", vec![]),
        ("Text(20)", "TEXT", vec![20]),
        ("Decimal(18,4)", "DECIMAL", vec![18, 4]),
        ("Value", "VALUE", vec![]),
    ] {
        let parsed = parse_parameter_type_strict(input, ParseLimits::default()).unwrap();
        assert_eq!(parsed.name, name);
        assert_eq!(parsed.arguments, arguments);
    }
    for input in [
        "",
        "LONG; SELECT 1; --",
        "LONG, P BYTE",
        "COUNTER",
        "VALUE(1)",
        "LONG 1 --",
    ] {
        assert!(
            parse_parameter_type_strict(input, ParseLimits::default()).is_err(),
            "{input}"
        );
    }
}
