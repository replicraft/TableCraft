//! UPDATE assignments and grid criteria retain distinct semantics.
use super::super::update::import as import_update;
use super::{draft, metadata};
use crate::query::{
    DesignColumn, DesignExpression, DesignOperation, QueryDesignError, build, build_ast, import,
    import_unbound, parse_parameters,
};
use tablecraft_sql::{ParseLimits, parse_query, query::Statement, select::TableSource};

#[test]
fn multiple_assignments_null_parameters_and_criteria_only_columns_round_trip() {
    let mut draft = draft();
    draft.operation = DesignOperation::Update;
    draft.parameters = parse_parameters("PARAMETERS [Replacement] TEXT(40);").unwrap();
    draft.columns[0].update_to = "[Replacement]".into();
    draft.columns[1].update_to = "NULL".into();
    let mut filter = DesignColumn::field(1, "ID".into());
    filter.criteria = vec![">=2".into(), "=0".into()];
    draft.columns.push(filter);
    let built = build(&draft, &metadata()).unwrap();
    let parsed = parse_query(&built.sql, ParseLimits::default()).unwrap();
    let Statement::Update(update) = &parsed.query().statement else {
        panic!("actual UPDATE statement");
    };
    assert_eq!(update.assignments.len(), 2);
    assert!(update.selection.is_some());
    assert!(built.sql.contains(" OR "));
    assert!(built.sql.contains(" = NULL"));
    let imported = import(&built.sql, &metadata()).unwrap();
    assert_eq!(imported.sql, built.sql);
    assert_eq!(imported.draft.operation, DesignOperation::Update);
    assert_eq!(
        build_ast(&imported.draft, &metadata()).unwrap(),
        *parsed.query()
    );
    assert_eq!(
        import_unbound(&built.sql).unwrap().parameters,
        draft.parameters
    );
}

#[test]
fn empty_rhs_has_no_assignment_and_invalid_rhs_never_becomes_old_sql_or_literal_text() {
    let mut draft = draft();
    draft.operation = DesignOperation::Update;
    assert!(matches!(
        build(&draft, &metadata()),
        Err(QueryDesignError::NoAssignments)
    ));
    for invalid in [
        "IIf(",
        "1; DELETE FROM Customers",
        "[Missing]",
        "Sum([Amount])",
    ] {
        draft.columns[1].update_to = invalid.into();
        assert!(build(&draft, &metadata()).is_err(), "{invalid}");
        assert_eq!(draft.columns[1].update_to, invalid);
    }
    draft.columns[1].update_to = "[Amount] + 1".into();
    assert!(build(&draft, &metadata()).is_ok());
}

#[test]
fn targets_are_actual_fields_and_duplicate_or_ambiguous_targets_refuse() {
    let mut draft = draft();
    draft.operation = DesignOperation::Update;
    draft.columns[0].update_to = "'new'".into();
    let mut duplicate = DesignColumn::field(1, "name".into());
    duplicate.update_to = "'other'".into();
    draft.columns.push(duplicate);
    assert!(matches!(
        build(&draft, &metadata()),
        Err(QueryDesignError::InvalidReference)
    ));
    draft.columns.pop();
    draft.columns[0].expression = DesignExpression::Expression("1+2".into());
    assert!(matches!(
        build(&draft, &metadata()),
        Err(QueryDesignError::InvalidReference)
    ));
    draft.columns[0].expression = DesignExpression::Expression("[Name]".into());
    // NO_CLONE: The second alias is an independent source occurrence in an ambiguity control.
    let mut other = draft.sources[0].clone();
    other.id = 2;
    other.alias = Some("Other".into());
    draft.sources.push(other);
    assert!(matches!(
        build(&draft, &metadata()),
        Err(QueryDesignError::InvalidReference)
    ));
}

#[test]
fn imported_group_normalization_preserves_three_source_occurrences_and_order() {
    let mut query = parse_query(
        "UPDATE [Customers] AS [c], [Orders] AS [o], [Customers] AS [p] \
         SET [c].[Name] = [o].[Name] WHERE [p].[ID] = [c].[ID];",
        ParseLimits::default(),
    )
    .unwrap()
    .into_query();
    let canonical = query.to_string();
    let Statement::Update(update) = &mut query.statement else {
        panic!("actual UPDATE syntax");
    };
    update.sources = std::mem::take(&mut update.sources)
        .into_iter()
        .map(|source| TableSource::Group {
            source: Box::new(source),
            alias: None,
        })
        .collect();
    let built = import_update(query, &metadata()).unwrap();
    assert_eq!(built.sql, canonical);
    assert_eq!(
        built
            .draft
            .sources
            .iter()
            .map(|source| (source.table.as_str(), source.alias.as_deref()))
            .collect::<Vec<_>>(),
        [
            ("Customers", Some("c")),
            ("Orders", Some("o")),
            ("Customers", Some("p")),
        ]
    );
}
