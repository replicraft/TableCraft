use crate::select::SelectPredicate;
use crate::{ParseErrorKind, ParseLimits, parse_select_predicate_strict};

#[test]
fn complete_predicate_grammar_matches_normal_select_without_accepting_a_body() {
    for (text, expected) in [
        ("", SelectPredicate::All),
        ("ALL", SelectPredicate::All),
        ("DISTINCT -- comment", SelectPredicate::Distinct),
        (
            "DISTINCTROW TOP 25 PERCENT",
            SelectPredicate::DistinctRowTop {
                count: 25,
                percent: true,
            },
        ),
        (
            "TOP 0",
            SelectPredicate::Top {
                count: 0,
                percent: false,
            },
        ),
    ] {
        assert_eq!(
            parse_select_predicate_strict(text, ParseLimits::default()).unwrap(),
            expected
        );
    }
    for text in [
        "TOP 1 1 --",
        "TOP 1 1 /* suffix */",
        "TOP 1;",
        "SELECT TOP 1",
        "DISTINCT FROM Items",
        "TOP 1 UNION SELECT 1",
    ] {
        assert_eq!(
            parse_select_predicate_strict(text, ParseLimits::default())
                .unwrap_err()
                .kind,
            ParseErrorKind::Syntax,
            "{text}"
        );
    }
}

#[test]
fn predicate_limits_remain_the_sql_owners_typed_limit() {
    let limits = ParseLimits {
        max_tokens: 2,
        ..ParseLimits::default()
    };
    assert_eq!(
        parse_select_predicate_strict("DISTINCT TOP 1", limits)
            .unwrap_err()
            .kind,
        ParseErrorKind::Limit
    );
}
