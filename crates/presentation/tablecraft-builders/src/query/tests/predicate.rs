//! Selection properties survive actual SQL import/build with clause ownership.
use super::metadata;
use crate::query::{
    QueryDesignError, build, import, parse_return_values, parse_select_predicate,
    render_select_predicate, return_values, set_unique_records, set_unique_values, unique_records,
    unique_values, with_return_values,
};
use tablecraft_sql::{ParseLimits, parse_query};

#[test]
fn predicates_preserve_parameters_grouping_having_and_order_during_roundtrip() {
    for predicate in [
        "TOP 7",
        "TOP 13 PERCENT",
        "DISTINCT",
        "DISTINCTROW",
        "DISTINCT TOP 7 PERCENT",
        "DISTINCTROW TOP 9",
    ] {
        let sql = format!(
            concat!(
                "PARAMETERS [Minimum] LONG; SELECT {predicate} [Customers].[Name], ",
                "Sum([Customers].[Amount]) AS [Total] FROM [Customers] ",
                "WHERE [Customers].[ID] > [Minimum] GROUP BY [Customers].[Name] ",
                "HAVING Sum([Customers].[Amount]) > 0 ",
                "ORDER BY Sum([Customers].[Amount]) DESC",
            ),
            predicate = predicate,
        );
        let imported = import(&sql, &metadata()).unwrap();
        assert_eq!(
            imported.draft.predicate,
            parse_select_predicate(predicate).unwrap()
        );
        assert_eq!(imported.draft.parameters.len(), 1);
        let built = build(&imported.draft, &metadata()).unwrap();
        assert_eq!(built.sql, imported.sql);
        assert_eq!(
            parse_query(&built.sql, ParseLimits::default())
                .unwrap()
                .query(),
            parse_query(&sql, ParseLimits::default()).unwrap().query()
        );
    }
}

#[test]
fn return_and_mutually_exclusive_properties_preserve_each_others_owned_facts() {
    let sql = "SELECT [Customers].[Name] FROM [Customers] ORDER BY [Customers].[Name]";
    let mut imported = import(sql, &metadata()).unwrap();
    imported.draft.predicate = with_return_values(
        imported.draft.predicate,
        Some(parse_return_values("17%").unwrap()),
    );
    imported.draft.predicate = set_unique_values(imported.draft.predicate, true);
    assert!(unique_values(imported.draft.predicate));
    assert!(!unique_records(imported.draft.predicate));
    assert_eq!(
        render_select_predicate(imported.draft.predicate).unwrap(),
        "DISTINCT TOP 17 PERCENT"
    );
    imported.draft.predicate = set_unique_records(imported.draft.predicate, true);
    assert!(!unique_values(imported.draft.predicate));
    assert!(unique_records(imported.draft.predicate));
    assert_eq!(return_values(imported.draft.predicate), Some((17, true)));
    imported.draft.predicate = set_unique_values(imported.draft.predicate, false);
    assert!(unique_records(imported.draft.predicate));
    let built = build(&imported.draft, &metadata()).unwrap();
    assert_eq!(
        import(&built.sql, &metadata()).unwrap().draft.predicate,
        imported.draft.predicate
    );
    imported.draft.predicate = with_return_values(imported.draft.predicate, None);
    assert_eq!(
        render_select_predicate(imported.draft.predicate).unwrap(),
        "DISTINCTROW"
    );
}

#[test]
fn closed_predicate_transport_rejects_extra_statements_clauses_and_zero() {
    assert_eq!(
        render_select_predicate(parse_select_predicate("").unwrap()).unwrap(),
        ""
    );
    for text in [
        "TOP 0",
        "TOP 0 PERCENT",
        "TOP 101 PERCENT",
        "TOP 1; DELETE FROM Customers",
        "TOP 1 1 --",
        "TOP 1 1 FROM Customers",
        "DISTINCT 1 UNION SELECT",
    ] {
        assert!(parse_select_predicate(text).is_err(), "{text}");
    }
    for text in [
        "",
        "0",
        "0%",
        "101%",
        "-1",
        "5; DELETE FROM Customers",
        "1 1 --",
        "1 1 FROM Customers",
    ] {
        assert!(parse_return_values(text).is_err(), "{text}");
    }
    assert!(matches!(
        parse_select_predicate(&"x".repeat(65 * 1024)),
        Err(QueryDesignError::Limit)
    ));
}
