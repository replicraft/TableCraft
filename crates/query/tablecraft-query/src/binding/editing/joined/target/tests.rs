//! Target resolution uses all occurrence schemas and never scans records.
use super::*;
use std::cell::Cell;
use tablecraft_core::values::Value;
use tablecraft_schema::{Column, ScalarType};
use tablecraft_sql::{ParseLimits, parse_query};

struct Metadata {
    left: Vec<Column>,
    right: Vec<Column>,
    calls: Cell<usize>,
}

impl Source for Metadata {
    fn columns(&self, table: &str) -> Result<&[Column], QueryError> {
        self.calls.set(self.calls.get() + 1);
        match table {
            "Items" => Ok(&self.left),
            "Changes" => Ok(&self.right),
            _ => Err(QueryError::UnknownName),
        }
    }

    fn scan(
        &self,
        _: &str,
        _: &mut dyn FnMut(&[Value]) -> Result<(), QueryError>,
    ) -> Result<(), QueryError> {
        panic!("choosing a target must not scan any user rows")
    }
}

fn metadata(collision: bool) -> Metadata {
    fn column(name: &str) -> Column {
        Column::new(name.into(), ScalarType::Int32, true).unwrap()
    }
    Metadata {
        left: vec![column("Id"), column("Score"), column("Other")],
        right: vec![
            column("Id"),
            column(if collision { "Score" } else { "NewScore" }),
        ],
        calls: Cell::new(0),
    }
}

fn budget() -> ResourceBudget {
    ResourceBudget::new(16 * 1024 * 1024, 100_000, 1_000_000)
}

#[test]
fn bare_and_mixed_set_fields_select_the_actual_one_occurrence_without_rows() {
    let source = metadata(false);
    for (set, table, qualifier) in [
        ("Score=c.NewScore", "Items", "t"),
        ("Score=c.NewScore,t.Other=3", "Items", "t"),
        ("NewScore=t.Score", "Changes", "c"),
    ] {
        let sql = format!("UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET {set}");
        let parsed = parse_query(&sql, ParseLimits::default()).unwrap();
        let target =
            resolve_joined_update_target(parsed.query(), &source, &mut budget(), &|| false)
                .unwrap();
        assert_eq!((target.table, target.qualifier), (table, qualifier));
    }
    assert!(source.calls.get() >= 6);
    let parsed = parse_query(
        "UPDATE Items AS l INNER JOIN Items AS r ON l.Id=r.Id SET r.Score=l.Score,r.Other=3",
        ParseLimits::default(),
    )
    .unwrap();
    let target =
        resolve_joined_update_target(parsed.query(), &source, &mut budget(), &|| false).unwrap();
    assert_eq!((target.table, target.qualifier), ("Items", "r"));
}

#[test]
fn field_ambiguity_unknown_fields_and_multiple_targets_never_become_parameters() {
    for (sql, collision, expected) in [
        (
            "PARAMETERS Score LONG; UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET Score=1",
            true,
            QueryError::AmbiguousName,
        ),
        (
            "PARAMETERS Missing LONG; UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET Missing=1",
            false,
            QueryError::UnknownName,
        ),
        (
            "UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET Id=1",
            false,
            QueryError::AmbiguousName,
        ),
        (
            "UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET Score=1,c.NewScore=2",
            false,
            QueryError::Unsupported,
        ),
        (
            "UPDATE Items AS l INNER JOIN Items AS r ON l.Id=r.Id SET Score=1",
            false,
            QueryError::AmbiguousName,
        ),
    ] {
        let source = metadata(collision);
        let parsed = parse_query(sql, ParseLimits::default()).unwrap();
        let error = resolve_joined_update_target(parsed.query(), &source, &mut budget(), &|| false)
            .err()
            .expect("SET targets require one unambiguous real field occurrence");
        assert_eq!(error, expected, "{sql}");
    }
    let source = metadata(false);
    let parsed = parse_query(
        "PARAMETERS Score LONG; UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET Score=1",
        ParseLimits::default(),
    )
    .unwrap();
    let target =
        resolve_joined_update_target(parsed.query(), &source, &mut budget(), &|| false).unwrap();
    assert_eq!((target.table, target.qualifier), ("Items", "t"));
}

#[test]
fn syntax_cancellation_and_limits_refuse_before_source_metadata() {
    for sql in [
        "UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET Score=(SELECT Id FROM Changes)",
        "UPDATE Items AS t INNER JOIN [unopened-token].Changes AS c ON t.Id=c.Id SET Score=1",
    ] {
        let source = metadata(false);
        let parsed = parse_query(sql, ParseLimits::default()).unwrap();
        assert!(matches!(
            resolve_joined_update_target(parsed.query(), &source, &mut budget(), &|| false),
            Err(QueryError::Unsupported)
        ));
        assert_eq!(source.calls.get(), 0);
    }
    let source = metadata(false);
    let parsed = parse_query(
        "UPDATE Items AS t INNER JOIN Changes AS c ON t.Id=c.Id SET Score=1",
        ParseLimits::default(),
    )
    .unwrap();
    assert!(matches!(
        resolve_joined_update_target(parsed.query(), &source, &mut budget(), &|| true),
        Err(QueryError::Cancelled)
    ));
    assert!(matches!(
        resolve_joined_update_target(
            parsed.query(),
            &source,
            &mut ResourceBudget::new(0, 0, 0),
            &|| false,
        ),
        Err(QueryError::Limit(_))
    ));
    assert_eq!(source.calls.get(), 0);
}
