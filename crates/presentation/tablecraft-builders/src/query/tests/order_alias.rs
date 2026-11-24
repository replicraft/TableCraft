//! Bare ORDER output names retain their own namespace and written expression.
use super::metadata;
use crate::query::{
    DesignExpression, DesignSort, DesignTotal, QueryDesignDraft, QueryDesignError, build_ast,
    import,
};
use tablecraft_sql::{
    ParseLimits, parse_query,
    query::{Query, ReadBody, Statement},
    select::Expression,
};

fn imported(sql: &str) -> QueryDesignDraft {
    let authored = parse_query(sql, ParseLimits::default())
        .unwrap()
        .into_query();
    let built = import(sql, &metadata()).unwrap();
    let query = build_ast(&built.draft, &metadata()).unwrap();
    // The builder keeps source operands as Expression projections; publication
    // reparses bare fields into the parser's Field projection representation.
    // The expected model comes from the independent authored SQL, never from
    // the producer's output alone.
    let published = parse_query(&query.to_string(), ParseLimits::default())
        .unwrap()
        .into_query();
    assert_eq!(published, authored);
    built.draft
}

fn select(query: &Query) -> &tablecraft_sql::select::Select {
    let Statement::Read(read) = &query.statement else {
        panic!("authored SELECT");
    };
    let ReadBody::Select(select) = &read.body else {
        panic!("one SELECT body");
    };
    select
}

fn assert_bare_order(query: &Query, name: &str) {
    let Statement::Read(read) = &query.statement else {
        panic!("one read query");
    };
    assert_eq!(read.order_by.len(), 1);
    let Expression::Field(field) = &read.order_by[0].expression else {
        panic!("the output key must remain a field token, never an expanded expression");
    };
    assert!(field.qualifier.is_none());
    assert_eq!(field.name.as_str(), name);
}

#[test]
fn explicit_output_alias_precedes_same_named_physical_input_and_declared_parameter() {
    let draft = imported(
        "PARAMETERS [Name] LONG; SELECT [Customers].[ID] AS [Name] FROM [Customers] ORDER BY [Name] DESC",
    );
    assert_eq!(draft.columns.len(), 2);
    assert!(draft.columns[0].show);
    assert_eq!(draft.columns[0].alias.as_deref(), Some("Name"));
    assert!(!draft.columns[1].show);
    assert_eq!(draft.columns[1].sort, Some(DesignSort::Descending));
    let query = build_ast(&draft, &metadata()).unwrap();
    assert_bare_order(&query, "Name");
    assert_eq!(select(&query).projection.len(), 1);
    assert_eq!(query.parameters.len(), 1);

    // Without an emitted matching output, the existing physical/parameter
    // namespace remains available; it does not become an implicit output alias.
    for sql in [
        "SELECT [Customers].[ID] FROM [Customers] ORDER BY [Name]",
        "PARAMETERS [Prompt] LONG; SELECT [Customers].[ID] FROM [Customers] ORDER BY [Prompt]",
    ] {
        imported(sql);
    }
    assert!(matches!(
        import(
            "SELECT [Customers].[ID] FROM [Customers] ORDER BY [Prompt]",
            &metadata(),
        ),
        Err(QueryDesignError::InvalidReference)
    ));
}

#[test]
fn complete_output_namespace_rejects_duplicate_alias_and_wildcard_collisions() {
    for sql in [
        "SELECT [Customers].[ID] AS [Repeated], [Customers].[Name] AS [repeated] FROM [Customers] ORDER BY [Repeated]",
        "SELECT [Customers].*, [Customers].[ID] AS [Name] FROM [Customers] ORDER BY [Name]",
        "SELECT * FROM [Customers], [Orders] ORDER BY [Name]",
    ] {
        assert!(
            matches!(
                import(sql, &metadata()),
                Err(QueryDesignError::InvalidReference)
            ),
            "{sql}"
        );
    }
    for sql in [
        "SELECT [Customers].* FROM [Customers] ORDER BY [Name]",
        "SELECT [Customers].*, 1 + 2 FROM [Customers] ORDER BY [Expr4]",
        "SELECT 1 + 2 FROM [Customers] ORDER BY [Expr1]",
    ] {
        imported(sql);
    }
}

#[test]
fn only_hidden_sort_only_bare_keys_receive_the_output_namespace() {
    let draft = imported("SELECT [Customers].[ID] AS [Chosen] FROM [Customers] ORDER BY [Chosen]");
    let index = draft
        .columns
        .iter()
        .position(|column| !column.show)
        .unwrap();
    assert_eq!(draft.columns[index].total, DesignTotal::GroupBy);

    let mut visible = draft.clone();
    visible.columns[index].show = true;
    assert!(matches!(
        build_ast(&visible, &metadata()),
        Err(QueryDesignError::InvalidReference)
    ));

    let mut filtered = draft.clone();
    filtered.columns[index].criteria = vec!["> 0".into()];
    assert!(matches!(
        build_ast(&filtered, &metadata()),
        Err(QueryDesignError::InvalidReference)
    ));

    let mut composed = draft.clone();
    composed.columns[index].expression = DesignExpression::Expression("[Chosen] + 1".into());
    assert!(matches!(
        build_ast(&composed, &metadata()),
        Err(QueryDesignError::InvalidReference)
    ));

    let mut unsorted = draft;
    unsorted.columns[index].sort = None;
    assert!(matches!(
        build_ast(&unsorted, &metadata()),
        Err(QueryDesignError::InvalidReference)
    ));
}

#[test]
fn aggregate_and_volatile_outputs_keep_one_projection_and_the_original_order_token() {
    for (sql, name, aggregate) in [
        (
            "SELECT Sum([Customers].[Amount]) AS [Total] FROM [Customers] ORDER BY [Total] DESC",
            "Total",
            true,
        ),
        (
            "SELECT Rnd() AS [Noise] FROM [Customers] ORDER BY [nOiSe]",
            "nOiSe",
            false,
        ),
    ] {
        let draft = imported(sql);
        assert_eq!(draft.totals, aggregate);
        let hidden = draft.columns.iter().find(|column| !column.show).unwrap();
        assert_eq!(
            hidden.total,
            if aggregate {
                DesignTotal::Expression
            } else {
                DesignTotal::GroupBy
            }
        );
        let query = build_ast(&draft, &metadata()).unwrap();
        assert_bare_order(&query, name);
        let selected = select(&query);
        assert_eq!(selected.projection.len(), 1);
        assert!(selected.group_by.is_empty());
        assert!(selected.having.is_none());
        assert!(selected.selection.is_none());
    }
}
