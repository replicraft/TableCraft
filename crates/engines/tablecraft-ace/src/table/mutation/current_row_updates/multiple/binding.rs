//! Bind every original cell before grouping by physical logical-root identity.
use super::Kind;
use crate::{
    EditError, FittedColumnUpdates, InspectError, NativeImage, TableSchema, WriteBlocker,
    header::check,
    table::mutation::{
        current_row_updates::{Selected, retained_column_shape},
        historical_fixed::source::Source,
        normal_fitted::{self, binding as values},
        rows::RowAssignment,
    },
};
use std::ops::Range;
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};

pub(super) struct Assignment<'a> {
    pub selected: Selected,
    pub value: &'a Value,
    expected: &'a Value,
    pub kind: Kind,
}

pub(super) struct Row {
    pub ordinal: usize,
    pub assignments: Range<usize>,
    pub changed: bool,
}

impl RowAssignment for Row {
    fn row(&self) -> usize {
        self.ordinal
    }
}

pub(super) struct Bound<'a> {
    pub assignments: Vec<Assignment<'a>>,
    pub rows: Vec<Row>,
}

pub(super) fn kind(
    schema: &TableSchema,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Kind, EditError> {
    let mut selected = None;
    for column in schema.columns() {
        check(budget, cancelled)?;
        super::super::fixed_records::name_work(column.name(), name, budget)?;
        if column.name().eq_ignore_ascii_case(name) && selected.replace(column).is_some() {
            return Err(EditError::Preservation);
        }
    }
    let field = selected.ok_or(EditError::Unsupported(WriteBlocker::Column))?;
    Kind::from_native_type(field.native_type()).ok_or(EditError::Unsupported(WriteBlocker::Column))
}

pub(super) fn capture<'a>(
    image: &NativeImage,
    source: &Source<'_>,
    groups: &'a [FittedColumnUpdates<'a>],
    kinds: &[Kind],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Bound<'a>, EditError> {
    if groups.len() < 2 || kinds.len() != groups.len() {
        return Err(EditError::Unsupported(WriteBlocker::Column));
    }
    let schema = source.facts().table.schema();
    let mut total = 0_usize;
    for group in groups {
        check(budget, cancelled)?;
        total = total
            .checked_add(group.len())
            .ok_or(InspectError::StructureLimit)?;
    }
    let mut positions = vector(groups.len(), budget)?;
    let mut assignments = vector(total, budget)?;
    let mut qualify_all_records = false;
    for (group, expected_kind) in groups.iter().zip(kinds) {
        check(budget, cancelled)?;
        let FittedColumnUpdates::Fixed { column, updates } = group else {
            return Err(EditError::Unsupported(WriteBlocker::Column));
        };
        let kind = kind(schema, column, budget, cancelled)?;
        if kind != *expected_kind {
            return Err(EditError::Unsupported(WriteBlocker::Column));
        }
        let family = super::family(kind);
        let position = retained_column_shape(source, group, family, budget, cancelled)?;
        budget
            .charge(Resource::Steps, positions.len() as u64)
            .map_err(InspectError::from)?;
        if positions.contains(&position) {
            return Err(EditError::Conflict);
        }
        positions.push(position);
        for index in source.facts().indexes.indexes() {
            for key in index.columns() {
                check(budget, cancelled)?;
                if key.number() == schema.columns()[position].number() {
                    return Err(EditError::Unsupported(WriteBlocker::IndexedColumn));
                }
            }
        }
        qualify_all_records |= updates.is_empty();
        for index in 0..updates.len() {
            check(budget, cancelled)?;
            let update = &updates[index];
            if !kind.accepts(update.expected()) || !kind.accepts(update.value()) {
                return Err(EditError::Unsupported(WriteBlocker::Column));
            }
            assignments.push(Assignment {
                selected: Selected {
                    ordinal: update.row(),
                    column: position,
                    changed: false,
                },
                expected: update.expected(),
                value: update.value(),
                kind,
            });
        }
    }
    // Every selected fixed declaration was qualified above. All nine kinds
    // share the same current-record frame checks; one representative validates
    // that geometry per row instead of reparsing once for every empty group.
    if qualify_all_records {
        let position = positions[0];
        let family = super::family(kinds[0]);
        for record in &source.facts().records {
            check(budget, cancelled)?;
            family.qualify_record(schema, position, &record.data, budget, cancelled)?;
        }
    }
    let levels = total.checked_ilog2().unwrap_or(0) as u64 + 1;
    budget
        .charge(
            Resource::Steps,
            (total as u64)
                .checked_mul(levels)
                .ok_or(InspectError::StructureLimit)?,
        )
        .map_err(InspectError::from)?;
    assignments.sort_unstable_by_key(|assignment| {
        (assignment.selected.ordinal, assignment.selected.column)
    });
    check(budget, cancelled)?;
    let mut rows: Vec<Row> = vector(assignments.len(), budget)?;
    for (index, assignment) in assignments.iter().enumerate() {
        check(budget, cancelled)?;
        if let Some(row) = rows.last_mut()
            && row.ordinal == assignment.selected.ordinal
        {
            row.assignments.end = index + 1;
            row.changed |= assignment.selected.changed;
        } else {
            rows.push(Row {
                ordinal: assignment.selected.ordinal,
                assignments: index..index + 1,
                changed: assignment.selected.changed,
            });
        }
    }
    for row in &mut rows {
        check(budget, cancelled)?;
        let selected = &mut assignments[row.assignments.start..row.assignments.end];
        let mut columns = vector(selected.len(), budget)?;
        for assignment in selected.iter() {
            check(budget, cancelled)?;
            columns.push(assignment.selected.column);
        }
        let original = normal_fitted::original_values(
            image,
            source.facts(),
            row.ordinal,
            &columns,
            budget,
            cancelled,
        )?;
        if original.len() != selected.len() {
            return Err(EditError::Preservation);
        }
        let record = source
            .facts()
            .records
            .get(row.ordinal)
            .ok_or(EditError::Conflict)?;
        for (assignment, original) in selected.iter_mut().zip(&original) {
            check(budget, cancelled)?;
            if !values::equal(original, assignment.expected, budget, cancelled)? {
                return Err(EditError::Conflict);
            }
            assignment.selected.changed =
                !values::equal(original, assignment.value, budget, cancelled)?;
            row.changed |= assignment.selected.changed;
        }
        if !qualify_all_records {
            let first = selected.first().ok_or(EditError::Preservation)?;
            super::family(first.kind).qualify_record(
                schema,
                first.selected.column,
                &record.data,
                budget,
                cancelled,
            )?;
        }
    }
    Ok(Bound { assignments, rows })
}

fn vector<T>(count: usize, budget: &mut ResourceBudget) -> Result<Vec<T>, EditError> {
    budget
        .charge_allocation(count as u64, size_of::<T>() as u64)
        .map_err(InspectError::from)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    Ok(result)
}
