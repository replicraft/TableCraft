//! Selected local Table/Join metadata is checked without binding inert SQL.
use super::super::super::local_source;
use crate::{
    NativeImage, QueryAttribute, QueryCreationError, RelationalSelectJoinKind,
    SavedQueryDefinition, SavedQueryRow, header::check, queries::creation::declaration::vector,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

struct Group {
    parent: Option<usize>,
    kind: Option<RelationalSelectJoinKind>,
}

pub(super) fn join_row(row: &SavedQueryRow) -> Result<(), QueryCreationError> {
    if row
        .flag()
        .and_then(RelationalSelectJoinKind::from_native_flag)
        .is_none()
        || row.extra().is_some()
        || row.name1().is_none_or(str::is_empty)
        || row.name2().is_none_or(str::is_empty)
        || row.expression().is_none_or(str::is_empty)
    {
        return Err(QueryCreationError::Source);
    }
    Ok(())
}

pub(super) fn qualify(
    image: &NativeImage,
    saved: &SavedQueryDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let mut tables = vector(saved.rows().len(), budget, cancelled)?;
    let mut joins = vector(saved.rows().len(), budget, cancelled)?;
    let mut complete = true;
    for row in saved.rows() {
        check(budget, cancelled)?;
        complete &= row.order().is_some();
        match row.attribute() {
            Some(QueryAttribute::Table) => tables.push(row),
            Some(QueryAttribute::Join) => joins.push(row),
            _ => {}
        }
    }
    // Match the existing native read owner: one absent key retains physical
    // order for every role; complete keys order each role stably by raw bytes.
    if complete {
        order(&mut tables, budget, cancelled)?;
        order(&mut joins, budget, cancelled)?;
    }
    let mut qualified: Vec<&str> = vector(tables.len(), budget, cancelled)?;
    for (position, table) in tables.iter().enumerate() {
        check(budget, cancelled)?;
        let label = label(table)?;
        for earlier in &tables[..position] {
            compare_work(label, self::label(earlier)?, budget, cancelled)?;
            if NameComparison::AsciiInsensitive.equals(label, self::label(earlier)?) {
                return Err(QueryCreationError::Source);
            }
        }
        let name = table.name1().ok_or(QueryCreationError::Source)?;
        let mut observed = false;
        for earlier in &qualified {
            compare_work(name, earlier, budget, cancelled)?;
            observed |= NameComparison::AsciiInsensitive.equals(name, earlier);
        }
        if !observed {
            drop(local_source::inspect(image, name, budget, cancelled)?);
            qualified.push(name);
        }
    }

    let capacity = tables
        .len()
        .checked_add(joins.len())
        .ok_or(QueryCreationError::Source)?;
    let mut groups: Vec<Group> = vector(capacity, budget, cancelled)?;
    for _ in &tables {
        check(budget, cancelled)?;
        groups.push(Group {
            parent: None,
            kind: None,
        });
    }
    for join in joins {
        check(budget, cancelled)?;
        let left = endpoint(join.name1(), &tables, budget, cancelled)?;
        let right = endpoint(join.name2(), &tables, budget, cancelled)?;
        if left == right {
            return Err(QueryCreationError::Source);
        }
        let kind = join
            .flag()
            .and_then(RelationalSelectJoinKind::from_native_flag)
            .ok_or(QueryCreationError::Source)?;
        let left_root = root(left, &groups, budget, cancelled)?;
        let right_root = root(right, &groups, budget, cancelled)?;
        if left_root == right_root {
            // Native compound conditions attach to a matching-kind common
            // ancestor. Validate that such a real join exists; SQL parsing and
            // exact original model agreement remain the adapter's owner.
            let mut ancestor = Some(left);
            let mut matched = false;
            while let Some(current) = ancestor {
                check(budget, cancelled)?;
                if groups[current].kind == Some(kind)
                    && contains(current, right, &groups, budget, cancelled)?
                {
                    matched = true;
                }
                ancestor = groups[current].parent;
            }
            if !matched {
                return Err(QueryCreationError::Source);
            }
        } else {
            let merged = groups.len();
            groups[left_root].parent = Some(merged);
            groups[right_root].parent = Some(merged);
            groups.push(Group {
                parent: None,
                kind: Some(kind),
            });
        }
    }
    Ok(())
}

fn label(row: &SavedQueryRow) -> Result<&str, QueryCreationError> {
    row.name2()
        .or(row.name1())
        .ok_or(QueryCreationError::Source)
}

fn endpoint(
    name: Option<&str>,
    tables: &[&SavedQueryRow],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<usize, QueryCreationError> {
    let name = name.ok_or(QueryCreationError::Source)?;
    for (position, table) in tables.iter().enumerate() {
        let label = label(table)?;
        compare_work(name, label, budget, cancelled)?;
        if NameComparison::AsciiInsensitive.equals(name, label) {
            return Ok(position);
        }
    }
    Err(QueryCreationError::Source)
}

fn root(
    mut node: usize,
    groups: &[Group],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<usize, QueryCreationError> {
    while let Some(parent) = groups[node].parent {
        check(budget, cancelled)?;
        node = parent;
    }
    Ok(node)
}

fn contains(
    ancestor: usize,
    mut node: usize,
    groups: &[Group],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, QueryCreationError> {
    loop {
        check(budget, cancelled)?;
        if node == ancestor {
            return Ok(true);
        }
        let Some(parent) = groups[node].parent else {
            return Ok(false);
        };
        node = parent;
    }
}

fn order(
    rows: &mut [&SavedQueryRow],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    // Stable insertion keeps every comparison cancellable and fallible. Native
    // source/query row counts remain bounded by the explicit caller work pool.
    for position in 1..rows.len() {
        let current = rows[position];
        let mut at = position;
        while at != 0 {
            check(budget, cancelled)?;
            let left = rows[at - 1].order().ok_or(QueryCreationError::Source)?;
            let right = current.order().ok_or(QueryCreationError::Source)?;
            budget.charge(Resource::Steps, left.len().min(right.len()) as u64 + 1)?;
            if left <= right {
                break;
            }
            rows[at] = rows[at - 1];
            at -= 1;
        }
        rows[at] = current;
    }
    Ok(())
}

fn compare_work(
    left: &str,
    right: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge(Resource::Steps, left.len().max(right.len()) as u64)?;
    Ok(())
}
