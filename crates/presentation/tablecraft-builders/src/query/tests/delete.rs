//! Independent DELETE ASTs retain global targets, role meaning and Boolean rows.
use super::{draft, metadata};
use crate::query::{
    DesignColumn, DesignDeleteRole as Role, DesignDeleteTargetMode as Mode, DesignExpression,
    DesignField, DesignJoin, DesignJoinKind, DesignOperation, DesignSort, DesignSource,
    DesignTotal, QueryDesignDraft, QueryDesignError, build, build_ast, import, import_unbound,
    set_delete_role, set_delete_target_mode, set_operation, validate_delete_operand,
    validate_delete_restore, validate_operation,
};
use tablecraft_sql::{
    ParseLimits, parse_query,
    query::{DataType, Delete, Parameter, Query, Statement},
    select::{
        BinaryOperator as Op, Expression as Expr, FieldReference, JoinKind, Name, SelectPredicate,
        Table, TableSource,
    },
};

fn name(text: &str) -> Name {
    Name::from_contents(text, ParseLimits::default()).unwrap()
}

fn field(source: Option<&str>, column: &str) -> Expr {
    Expr::Field(FieldReference {
        qualifier: source.map(name),
        name: name(column),
    })
}

fn binary(operator: Op, left: Expr, right: Expr) -> Expr {
    Expr::Binary {
        operator,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn table(table: &str, alias: Option<&str>) -> TableSource {
    TableSource::Table(Table {
        database: None,
        name: name(table),
        alias: alias.map(name),
    })
}

fn wildcard(source: Option<u64>) -> DesignColumn {
    let mut column = DesignColumn::field(1, "ID".into());
    column.expression = DesignExpression::AllFields(source);
    column
}

fn global() -> QueryDesignDraft {
    let mut draft = QueryDesignDraft {
        operation: DesignOperation::Delete,
        ..QueryDesignDraft::default()
    };
    draft.sources.push(DesignSource {
        id: 1,
        table: "Customers".into(),
        alias: None,
    });
    let mut column = DesignColumn::field(1, "ID".into());
    column.criteria.push("Is Null".into());
    draft.columns.push(column);
    draft
}

fn expected_global() -> Query {
    Query {
        parameters: Vec::new(),
        statement: Statement::Delete(Box::new(Delete {
            distinct_row: false,
            targets: Vec::new(),
            sources: vec![table("Customers", None)],
            selection: Some(Expr::IsNull {
                expression: Box::new(field(Some("Customers"), "ID")),
                negated: false,
            }),
        })),
    }
}

#[test]
fn documented_one_table_criterion_only_design_builds_global_delete_without_synthetic_from() {
    let mut draft = global();
    assert_eq!(draft.delete_target_mode, Mode::Global);
    assert_eq!(draft.columns[0].delete_role, Role::Where);
    draft.columns[0].show = false;
    draft.columns[0].sort = Some(DesignSort::Descending);
    draft.columns[0].alias = Some("Dormant heading".into());
    draft.columns[0].update_to = "NULL".into();
    let expected = expected_global();
    assert_eq!(build_ast(&draft, &metadata()).unwrap(), expected);
    let built = build(&draft, &metadata()).unwrap();
    assert_eq!(built.sql, expected.to_string());
    assert_eq!(built.draft.columns.len(), 1);
    assert_eq!(built.draft, draft);
    for literal in [
        "DELETE FROM [Customers] WHERE [Customers].[ID] IS NULL",
        "DELETE * FROM [Customers] WHERE [Customers].[ID] IS NULL",
    ] {
        assert_eq!(
            *parse_query(literal, ParseLimits::default())
                .unwrap()
                .query(),
            expected
        );
        let imported = import(literal, &metadata()).unwrap();
        assert_eq!(imported.draft.delete_target_mode, Mode::Global);
        assert!(
            imported
                .draft
                .columns
                .iter()
                .all(|column| column.delete_role == Role::Where)
        );
        assert_eq!(build_ast(&imported.draft, &metadata()).unwrap(), expected);
    }
}

fn parameters() -> Vec<Parameter> {
    [("Floor", "LONG"), ("Ceiling", "CURRENCY")]
        .into_iter()
        .map(|(parameter, data_type)| Parameter {
            name: name(parameter),
            data_type: DataType {
                name: data_type.into(),
                arguments: Vec::new(),
            },
        })
        .collect()
}

fn explicit() -> QueryDesignDraft {
    let mut draft = QueryDesignDraft {
        operation: DesignOperation::Delete,
        delete_distinct_row: true,
        parameters: parameters(),
        sources: vec![
            DesignSource {
                id: 1,
                table: "Customers".into(),
                alias: Some("c".into()),
            },
            DesignSource {
                id: 2,
                table: "Orders".into(),
                alias: Some("o".into()),
            },
        ],
        columns: vec![wildcard(Some(2)), wildcard(Some(1))],
        ..QueryDesignDraft::default()
    };
    draft.joins.push(DesignJoin {
        left: DesignField {
            source_id: 1,
            column: "ID".into(),
        },
        right: DesignField {
            source_id: 2,
            column: "ID".into(),
        },
        kind: DesignJoinKind::Inner,
    });
    set_delete_role(&mut draft, 0, Role::From).unwrap();
    set_delete_role(&mut draft, 1, Role::From).unwrap();
    let mut text = DesignColumn::field(1, "Name".into());
    text.criteria = vec!["A".into(), "B".into()];
    let mut amount = DesignColumn::field(1, "Amount".into());
    amount.criteria = vec!["> [Floor]".into(), "< [Ceiling]".into()];
    draft.columns.extend([text, amount]);
    draft
}

fn expected_explicit() -> Query {
    Query {
        parameters: parameters(),
        statement: Statement::Delete(Box::new(Delete {
            distinct_row: true,
            targets: vec![name("o"), name("c")],
            sources: vec![TableSource::Join {
                left: Box::new(table("Customers", Some("c"))),
                kind: JoinKind::Inner,
                right: Box::new(table("Orders", Some("o"))),
                condition: binary(Op::Equal, field(Some("c"), "ID"), field(Some("o"), "ID")),
            }],
            selection: Some(binary(
                Op::Or,
                binary(
                    Op::And,
                    binary(Op::Equal, field(Some("c"), "Name"), Expr::Text("A".into())),
                    binary(
                        Op::Greater,
                        field(Some("c"), "Amount"),
                        field(None, "Floor"),
                    ),
                ),
                binary(
                    Op::And,
                    binary(Op::Equal, field(Some("c"), "Name"), Expr::Text("B".into())),
                    binary(Op::Less, field(Some("c"), "Amount"), field(None, "Ceiling")),
                ),
            )),
        })),
    }
}

#[test]
fn explicit_from_order_aliases_distinctrow_parameters_and_boolean_grid_have_independent_ast() {
    let draft = explicit();
    let expected = expected_explicit();
    assert_eq!(build_ast(&draft, &metadata()).unwrap(), expected);
    let literal = "PARAMETERS [Floor] LONG, [Ceiling] CURRENCY; \
        DELETE DISTINCTROW [o].*, [c].* FROM [Customers] AS [c] \
        INNER JOIN [Orders] AS [o] ON [c].[ID] = [o].[ID] \
        WHERE ([c].[Name] = 'A' AND [c].[Amount] > [Floor]) \
        OR ([c].[Name] = 'B' AND [c].[Amount] < [Ceiling])";
    assert_eq!(
        *parse_query(literal, ParseLimits::default())
            .unwrap()
            .query(),
        expected
    );
    let imported = import(literal, &metadata()).unwrap();
    assert_eq!(imported.draft.operation, DesignOperation::Delete);
    assert_eq!(imported.draft.delete_target_mode, Mode::Explicit);
    assert!(imported.draft.delete_distinct_row);
    assert_eq!(build_ast(&imported.draft, &metadata()).unwrap(), expected);
    assert_eq!(imported.sql, expected.to_string());
    let targets: Vec<_> = imported
        .draft
        .columns
        .iter()
        .filter(|column| column.delete_role == Role::From)
        .map(|column| &column.expression)
        .collect();
    assert_eq!(
        targets,
        [
            &DesignExpression::AllFields(Some(2)),
            &DesignExpression::AllFields(Some(1))
        ]
    );
}

#[test]
fn actual_role_and_mode_setters_are_atomic_and_empty_explicit_never_becomes_global() {
    let mut draft = global();
    let before = draft.clone();
    assert!(set_delete_role(&mut draft, 0, Role::From).is_err());
    assert_eq!(draft, before);
    draft.columns[0].criteria.clear();
    let before = draft.clone();
    assert!(set_delete_role(&mut draft, 0, Role::From).is_err());
    assert_eq!(draft, before);
    draft.columns.push(wildcard(Some(1)));
    draft.columns[1].alias = Some("Dormant wildcard alias".into());
    draft.columns[1].sort = Some(DesignSort::Ascending);
    draft.columns[1].update_to = "NULL".into();
    let mut expected = draft.clone();
    expected.delete_target_mode = Mode::Explicit;
    expected.columns[1].delete_role = Role::From;
    set_delete_role(&mut draft, 1, Role::From).unwrap();
    assert_eq!(draft, expected);
    let before = draft.clone();
    assert!(set_delete_target_mode(&mut draft, Mode::Global).is_err());
    assert_eq!(draft, before);
    draft.columns.push(wildcard(None));
    let before = draft.clone();
    assert!(set_delete_role(&mut draft, 2, Role::From).is_err());
    assert_eq!(draft, before);
    draft.columns[2].expression = DesignExpression::AllFields(Some(1));
    let before = draft.clone();
    assert!(set_delete_role(&mut draft, 2, Role::From).is_err());
    assert_eq!(draft, before);
    draft.columns[2].expression = DesignExpression::AllFields(Some(999));
    let before = draft.clone();
    assert!(set_delete_role(&mut draft, 2, Role::From).is_err());
    assert_eq!(draft, before);
    draft.columns.pop();
    set_delete_role(&mut draft, 1, Role::Where).unwrap();
    assert_eq!(draft.delete_target_mode, Mode::Explicit);
    assert!(matches!(
        build(&draft, &metadata()),
        Err(QueryDesignError::NoDeleteTargets)
    ));
    let mut empty = global();
    let mut expected = empty.clone();
    expected.delete_target_mode = Mode::Explicit;
    set_delete_target_mode(&mut empty, Mode::Explicit).unwrap();
    assert_eq!(empty, expected);
    assert!(matches!(
        build(&empty, &metadata()),
        Err(QueryDesignError::NoDeleteTargets)
    ));
}

#[test]
fn wildcard_from_criteria_and_global_ambiguity_refuse_instead_of_discarding_inputs() {
    let mut draft = global();
    draft.columns.push(wildcard(None));
    set_delete_role(&mut draft, 1, Role::From).unwrap();
    assert_eq!(draft.delete_target_mode, Mode::Global);
    assert_eq!(build_ast(&draft, &metadata()).unwrap(), expected_global());
    draft.columns[1].criteria.push("=1".into());
    assert!(build(&draft, &metadata()).is_err());
    draft.columns[1].criteria.clear();
    draft.sources.push(DesignSource {
        id: 2,
        table: "Orders".into(),
        alias: None,
    });
    assert!(build(&draft, &metadata()).is_err());
    draft.sources.clear();
    assert!(build(&draft, &metadata()).is_err());
}

#[test]
fn delete_operation_qualification_refuses_active_select_only_facts_without_rewriting_them() {
    let original = draft();
    validate_operation(&original, DesignOperation::Delete).unwrap();
    for mutation in 0..6 {
        let mut incompatible = original.clone();
        match mutation {
            0 => incompatible.totals = true,
            1 => incompatible.predicate = SelectPredicate::Distinct,
            2 => incompatible.columns[0].total = DesignTotal::Sum,
            3 => {
                incompatible.columns[1].expression =
                    DesignExpression::Expression("Sum([Amount])".into())
            }
            4 => incompatible.predicate = SelectPredicate::DistinctRow,
            5 => {
                incompatible.predicate = SelectPredicate::Top {
                    count: 3,
                    percent: false,
                }
            }
            _ => unreachable!(),
        }
        assert!(validate_operation(&incompatible, DesignOperation::Delete).is_err());
        assert!(validate_operation(&incompatible, DesignOperation::Update).is_err());
    }
}

#[test]
fn lossy_delete_imports_and_unknown_targets_refuse_without_claiming_native_updateability() {
    for sql in [
        "DELETE [Missing].* FROM [Customers]",
        "DELETE [Customers].*, [Customers].* FROM [Customers]",
        "DELETE FROM [Customers] IN 'foreign.accdb'",
        "DELETE FROM [Customers] WHERE EXISTS (SELECT [ID] FROM [Orders])",
    ] {
        assert!(import_unbound(sql).is_err(), "unbound: {sql}");
        assert!(import(sql, &metadata()).is_err(), "bound: {sql}");
    }
}

#[test]
fn from_operand_admission_returns_only_a_coherent_mode_before_field_owner_publication() {
    let draft = explicit();
    assert!(
        validate_delete_operand(
            &draft,
            0,
            Role::From,
            &DesignExpression::Field(DesignField {
                source_id: 2,
                column: "ID".into()
            }),
        )
        .is_err()
    );
    assert!(
        validate_delete_operand(&draft, 0, Role::From, &DesignExpression::AllFields(None)).is_err()
    );
    assert!(
        validate_delete_operand(&draft, 0, Role::From, &DesignExpression::AllFields(Some(1)))
            .is_err()
    );
    assert!(
        validate_delete_operand(
            &draft,
            0,
            Role::From,
            &DesignExpression::AllFields(Some(999))
        )
        .is_err()
    );
    assert_eq!(
        validate_delete_operand(&draft, 0, Role::From, &DesignExpression::AllFields(Some(2)))
            .unwrap(),
        Mode::Explicit
    );

    let mut single = global();
    single.columns.push(wildcard(None));
    set_delete_role(&mut single, 1, Role::From).unwrap();
    assert_eq!(
        validate_delete_operand(
            &single,
            1,
            Role::From,
            &DesignExpression::AllFields(Some(1))
        )
        .unwrap(),
        Mode::Explicit
    );
    assert_eq!(
        validate_delete_operand(&single, 1, Role::From, &DesignExpression::AllFields(None))
            .unwrap(),
        Mode::Global
    );
}

#[test]
fn cancel_mode_qualification_uses_real_baseline_and_preserves_later_explicit_targets() {
    let baseline = DesignExpression::Field(DesignField {
        source_id: 1,
        column: "ID".into(),
    });
    let mut draft = global();
    draft.columns[0].criteria.clear();
    draft.columns[0].expression = DesignExpression::AllFields(Some(1));
    set_delete_role(&mut draft, 0, Role::From).unwrap();
    assert_eq!(draft.delete_target_mode, Mode::Explicit);
    assert_eq!(
        validate_delete_restore(&draft, 0, Role::Where, &baseline, Mode::Global).unwrap(),
        Mode::Global
    );
    assert_eq!(
        validate_delete_restore(&draft, 0, Role::Where, &baseline, Mode::Explicit).unwrap(),
        Mode::Explicit
    );

    draft.sources.push(DesignSource {
        id: 2,
        table: "Orders".into(),
        alias: None,
    });
    draft.columns.push(wildcard(Some(2)));
    set_delete_role(&mut draft, 1, Role::From).unwrap();
    assert_eq!(
        validate_delete_restore(&draft, 0, Role::Where, &baseline, Mode::Global).unwrap(),
        Mode::Explicit
    );
    assert!(
        validate_delete_restore(
            &draft,
            0,
            Role::From,
            &DesignExpression::AllFields(Some(2)),
            Mode::Explicit
        )
        .is_err()
    );
    assert!(validate_delete_restore(&draft, 0, Role::From, &baseline, Mode::Explicit).is_err());
}

#[test]
fn actual_select_delete_conversion_defaults_wildcard_from_and_scalar_where_atomically() {
    let mut draft = global();
    draft.operation = DesignOperation::Select;
    draft.delete_distinct_row = true;
    draft.columns[0].show = false;
    draft.columns[0].sort = Some(DesignSort::Descending);
    draft.columns[0].alias = Some("Dormant heading".into());
    draft.columns[0].update_to = "NULL".into();
    draft.columns.insert(0, wildcard(Some(1)));
    let mut expected = draft.clone();
    expected.operation = DesignOperation::Delete;
    expected.delete_target_mode = Mode::Explicit;
    expected.columns[0].delete_role = Role::From;
    expected.columns[1].delete_role = Role::Where;
    validate_operation(&draft, DesignOperation::Delete).unwrap();
    set_operation(&mut draft, DesignOperation::Delete).unwrap();
    assert_eq!(draft, expected);
    let mut expected_query = expected_global();
    let Statement::Delete(delete) = &mut expected_query.statement else {
        unreachable!()
    };
    delete.targets.push(name("Customers"));
    delete.distinct_row = true;
    assert_eq!(build_ast(&draft, &metadata()).unwrap(), expected_query);

    let mut scalar = global();
    scalar.operation = DesignOperation::Select;
    set_operation(&mut scalar, DesignOperation::Delete).unwrap();
    assert_eq!(scalar.delete_target_mode, Mode::Global);
    assert_eq!(scalar.columns.len(), 1);
    assert_eq!(scalar.columns[0].delete_role, Role::Where);
    assert_eq!(build_ast(&scalar, &metadata()).unwrap(), expected_global());

    for fault in 0..4 {
        let mut invalid = global();
        invalid.operation = DesignOperation::Select;
        match fault {
            0 => invalid.sources.push(DesignSource {
                id: 2,
                table: "Orders".into(),
                alias: None,
            }),
            1 => {
                let mut target = wildcard(Some(1));
                target.criteria.push("=1".into());
                invalid.columns.push(target);
            }
            2 => invalid.columns.extend([wildcard(Some(1)), wildcard(None)]),
            3 => invalid
                .columns
                .extend([wildcard(Some(1)), wildcard(Some(1))]),
            _ => unreachable!(),
        }
        let expected = invalid.clone();
        assert!(validate_operation(&invalid, DesignOperation::Delete).is_err());
        assert!(set_operation(&mut invalid, DesignOperation::Delete).is_err());
        assert_eq!(invalid, expected);
    }
}
