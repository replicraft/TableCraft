//! Closed correlated reads use the existing joined frame and original target.
use super::*;

#[test]
fn exists_correlation_preserves_joined_occurrences_and_outer_target_absence() {
    for (sql, expected) in [
        (
            "UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET t.Score=c.NewScore WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.Id AND x.NewScore=c.NewScore)",
            vec![(0, Value::Int32(5)), (1, Value::Int32(7))],
        ),
        (
            "UPDATE Items AS t LEFT JOIN Changes AS c ON t.Id=c.Id SET t.Score=88 WHERE NOT EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.Id)",
            vec![(2, Value::Int32(88))],
        ),
        (
            "UPDATE Changes AS c RIGHT JOIN Items AS t ON t.Id=c.Id SET t.Score=88 WHERE NOT EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.Id)",
            vec![(2, Value::Int32(88))],
        ),
        (
            "UPDATE Items AS t INNER JOIN Items AS r ON t.Id=r.Id SET t.Score=r.Score WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.Id)",
            vec![(0, Value::Int32(100)), (1, Value::Int32(200))],
        ),
    ] {
        let (editor, calls) = make_editor(false);
        let plan = run(editor, &changes(), sql, "t").unwrap();
        assert_eq!(plan.matched_rows(), expected.len());
        assert_eq!(plan.into_backend(), vec![("Score".into(), expected)]);
        assert_eq!(calls.get(), 1);
    }
    let (editor, calls) = make_editor(false);
    let source = reads(vec![vec![Value::Int32(9), Value::Int32(1)]]);
    let plan = run(
        editor,
        &source,
        "UPDATE Changes AS c LEFT JOIN Items AS t ON t.Id=c.Id SET t.Score=88 WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=c.Id)",
        "t",
    )
    .unwrap();
    assert_eq!(plan.matched_rows(), 0);
    assert_eq!(plan.into_backend(), vec![("Score".into(), Vec::new())]);
    assert_eq!(calls.get(), 1);
}

#[test]
fn parameterized_in_and_null_not_in_keep_complete_selection_and_empty_finish() {
    let query = parse_query(
        "PARAMETERS threshold LONG; UPDATE Items AS t LEFT JOIN Changes AS c ON t.Id=c.Id SET t.Score=t.Score+threshold WHERE t.Id IN (SELECT x.Id FROM Changes AS x WHERE x.NewScore>threshold)",
        ParseLimits::default(),
    )
    .unwrap();
    let (editor, calls) = make_editor(false);
    let id = editor.snapshot.id();
    let parameters = [("threshold", Value::Int32(6))];
    let plan = plan_joined_batch_update_with_options(
        editor,
        &changes(),
        query.query(),
        &mut budget(),
        &mut budget(),
        JoinedMutationOptions {
            target_snapshot: id,
            target_qualifier: "t",
            mutation: MutationOptions {
                parameters: Some(&parameters),
                ..Default::default()
            },
        },
        &|| false,
    )
    .unwrap();
    assert_eq!(
        plan.into_backend(),
        vec![("Score".into(), vec![(1, Value::Int32(26))])]
    );
    assert_eq!(calls.get(), 1);

    let source = reads(vec![
        vec![Value::Int32(1), Value::Int32(5)],
        vec![Value::Null, Value::Int32(9)],
    ]);
    let (editor, calls) = make_editor(false);
    let plan = run(
        editor,
        &source,
        "UPDATE Items AS t LEFT JOIN Changes AS c ON t.Id=c.Id SET t.Score=88 WHERE t.Id NOT IN (SELECT x.Id FROM Changes AS x)",
        "t",
    )
    .unwrap();
    assert_eq!(plan.matched_rows(), 0);
    assert_eq!(plan.into_backend(), vec![("Score".into(), Vec::new())]);
    assert_eq!(calls.get(), 1);
}

#[test]
fn unsupported_read_shapes_refuse_before_any_source_metadata_or_scan() {
    for suffix in [
        "SET t.Score=(SELECT x.Id FROM Changes AS x)",
        "SET t.Score=1 WHERE t.Id = ANY (SELECT x.Id FROM Changes AS x)",
        "SET t.Score=1 WHERE EXISTS (SELECT TOP 1 x.Id FROM Changes AS x)",
        "SET t.Score=1 WHERE EXISTS (SELECT DISTINCT x.Id FROM Changes AS x)",
        "SET t.Score=1 WHERE EXISTS (SELECT x.Id FROM Changes AS x ORDER BY x.Id)",
        "SET t.Score=1 WHERE EXISTS (SELECT x.Id FROM Changes AS x IN 'unopened.accdb')",
        "SET t.Score=1 WHERE EXISTS (SELECT x.Id FROM (SELECT Id FROM Changes) AS x)",
    ] {
        let (editor, calls) = make_editor(false);
        let source = changes();
        let sql = format!("UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id {suffix}");
        assert!(
            matches!(
                run(editor, &source, &sql, "t"),
                Err(UpdateError::Query(QueryError::Unsupported))
            ),
            "{sql}"
        );
        assert_eq!(source.metadata.get(), 0);
        assert_eq!(source.scans.get(), 0);
        assert_eq!(calls.get(), 0);
    }
}

#[test]
fn late_predicate_failure_and_repeated_targets_never_reach_backend_finish() {
    let (editor, calls) = make_editor(false);
    let result = run(
        editor,
        &changes(),
        "UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET t.Score=88 WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.Id) AND 1/(t.Id-2) <> 0",
        "t",
    );
    assert!(matches!(
        result,
        Err(UpdateError::Query(QueryError::Evaluation(
            tablecraft_expressions::EvalError::DivisionByZero
        )))
    ));
    assert_eq!(calls.get(), 0);

    let (editor, calls) = make_editor(false);
    let source = reads(vec![
        vec![Value::Int32(1), Value::Int32(5)],
        vec![Value::Int32(1), Value::Int32(6)],
    ]);
    assert!(matches!(
        run(
            editor,
            &source,
            "UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET t.Score=c.NewScore WHERE EXISTS (SELECT x.Id FROM Changes AS x WHERE x.Id=t.Id)",
            "t"
        ),
        Err(UpdateError::Query(QueryError::Unsupported))
    ));
    assert_eq!(calls.get(), 0);
}
