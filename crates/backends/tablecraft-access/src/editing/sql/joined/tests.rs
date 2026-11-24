//! Native target selection consumes real cached schemas, never row records.
use super::*;
use crate::NativeSource;
use std::{cell::RefCell, io::Cursor};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::canonical_retained_add_table::joined_update;

fn budget() -> ResourceBudget {
    ResourceBudget::new(16 * 1024 * 1024, 100_000, 1_000_000)
}

fn selected(sql: &str, before: &[u8]) -> Result<(String, String), QueryError> {
    let mut input = Cursor::new(before);
    let native = RefCell::new(budget());
    let source = NativeSource::new_with_shared_budget(
        &mut input,
        CatalogScope::new(78402),
        &native,
        &|| false,
    )
    .unwrap();
    let parsed = parse_query(sql, ParseLimits::default()).unwrap();
    let target =
        resolve_native_joined_update_target(parsed.query(), &source, &mut budget(), &|| false)?;
    Ok((target.table.into(), target.qualifier.into()))
}

#[test]
fn qualified_bare_and_mixed_targets_resolve_actual_native_occurrences() {
    let source = joined_update::distinct_source();
    for sql in [
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET t.Score=c.CopiedScore",
        "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=c.CopiedScore",
        "PARAMETERS Score LONG; UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=c.CopiedScore,t.ID=1",
    ] {
        assert_eq!(
            selected(sql, &source.bytes).unwrap(),
            ("Table1".into(), "t".into())
        );
    }
    assert_eq!(
        selected(
            "UPDATE Table1 AS l INNER JOIN Table1 AS r ON l.ID=r.ID SET r.Score=l.Score",
            &source.bytes,
        )
        .unwrap(),
        ("Table1".into(), "r".into()),
    );
    assert_eq!(
        selected(
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET CopiedScore=1",
            &source.bytes,
        )
        .unwrap(),
        ("Changes".into(), "c".into()),
    );
}

#[test]
fn ambiguous_missing_and_mixed_native_targets_have_no_first_table_or_parameter_fallback() {
    let distinct = joined_update::distinct_source();
    for (sql, expected) in [
        (
            "UPDATE Table1 AS l INNER JOIN Table1 AS r ON l.ID=r.ID SET Score=1",
            QueryError::AmbiguousName,
        ),
        (
            "PARAMETERS Missing LONG; UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Missing=1",
            QueryError::UnknownName,
        ),
        (
            "UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore SET Score=1,CopiedScore=2",
            QueryError::Unsupported,
        ),
        (
            "UPDATE Table1 AS t INNER JOIN Changes AS t ON t.ID=t.CopiedScore SET t.Score=1",
            QueryError::AmbiguousName,
        ),
    ] {
        assert_eq!(
            selected(sql, &distinct.bytes).unwrap_err(),
            expected,
            "{sql}"
        );
    }
    let collision = joined_update::source();
    assert_eq!(
        selected(
            "PARAMETERS Score LONG; UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.ID SET Score=1",
            &collision.bytes,
        ).unwrap_err(),
        QueryError::AmbiguousName,
    );
}

#[test]
fn unsupported_set_and_read_shapes_remain_refused_before_native_editor_capture() {
    let source = joined_update::distinct_source();
    for suffix in [
        "SET Score=(SELECT CopiedScore FROM Changes)",
        "SET Score=1 WHERE EXISTS (SELECT TOP 1 CopiedScore FROM Changes)",
        "SET Score=1 WHERE EXISTS (SELECT CopiedScore FROM Changes IN 'unopened.accdb')",
    ] {
        let sql =
            format!("UPDATE Table1 AS t INNER JOIN Changes AS c ON t.ID=c.CopiedScore {suffix}");
        assert_eq!(
            selected(&sql, &source.bytes).unwrap_err(),
            QueryError::Unsupported
        );
    }
}
