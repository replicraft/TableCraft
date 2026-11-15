use super::*;

fn budget() -> ResourceBudget {
    ResourceBudget::new(1024 * 1024, 10_000, 1_000_000)
}

#[test]
fn stored_literal_punctuation_never_resolves_runtime_controls() {
    for (stored, logical) in [
        ("Minimum", "Minimum"),
        ("First minimum", "First minimum"),
        ("[Forms!Input]", "Forms!Input"),
        ("Value ! Minimum", "Value ! Minimum"),
        ("Value!!Minimum", "Value!!Minimum"),
        ("Value!Minimum.", "Value!Minimum."),
        ("\u{feff}Résumé 新", "\u{feff}Résumé 新"),
    ] {
        assert_eq!(
            decode_query_parameter_prompt(stored, &mut budget(), &|| false).unwrap(),
            logical
        );
    }
    assert_eq!(
        decode_query_parameter_prompt("Forms!Input", &mut budget(), &|| false),
        Err(QueryParameterPromptError::RuntimeReference)
    );
    for invalid in ["", "[]", "[Incomplete", "Embedded[Name]", "Two\nLines"] {
        assert_eq!(
            decode_query_parameter_prompt(invalid, &mut budget(), &|| false),
            Err(QueryParameterPromptError::Invalid)
        );
    }
}

#[cfg(all(feature = "journal", feature = "ace16-create"))]
#[test]
fn literal_framing_borrows_or_brackets_without_a_guessed_name_limit() {
    for logical in ["Minimum", "Value ! Minimum", "Value!!Minimum"] {
        let stored = encode_query_parameter_prompt(logical, &mut budget(), &|| false).unwrap();
        assert!(matches!(stored, Cow::Borrowed(_)));
        assert_eq!(stored.as_ptr(), logical.as_ptr());
    }
    let stored = encode_query_parameter_prompt("Forms!Input", &mut budget(), &|| false).unwrap();
    assert!(matches!(stored, Cow::Owned(_)));
    assert_eq!(stored, "[Forms!Input]");
    assert_eq!(
        decode_query_parameter_prompt(&stored, &mut budget(), &|| false).unwrap(),
        "Forms!Input"
    );

    let long = "x".repeat(255);
    let stored = encode_query_parameter_prompt(&long, &mut budget(), &|| false).unwrap();
    assert!(matches!(stored, Cow::Borrowed(_)));
    assert_eq!(stored.encode_utf16().count(), 255);
    assert_eq!(
        decode_query_parameter_prompt(&stored, &mut budget(), &|| false).unwrap(),
        long
    );
}

#[test]
fn cancelled_or_unpaid_inspection_returns_no_borrowed_result() {
    assert_eq!(
        decode_query_parameter_prompt("Prompt", &mut budget(), &|| true),
        Err(QueryParameterPromptError::Cancelled)
    );
    assert!(matches!(
        decode_query_parameter_prompt("Prompt", &mut ResourceBudget::new(0, 0, 0), &|| false),
        Err(QueryParameterPromptError::Limit(_))
    ));
}
