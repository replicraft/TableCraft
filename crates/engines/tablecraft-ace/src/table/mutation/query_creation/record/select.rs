//! Native SELECT role recipe over the shared declared-cell encoder.
use super::super::memo::Memo;
use super::{Cell, ORDER, boundary, encode, ordinal};
use crate::{
    InspectError, NativeRelationalSelectNode, NativeSelectQueryProjection, QueryAttribute,
    QueryCreationError, SelectQueryDistinct, TableSchema,
    header::check,
    queries::{
        select::view::{Relations, SelectView},
        select_flags::{DISTINCT, DISTINCT_ROW, PERCENT, TOP},
    },
};
use arrayvec::ArrayString;
use std::fmt::Write;
use tablecraft_core::limits::ResourceBudget;

const TOP_TEXT_BYTES: usize = u32::MAX.ilog10() as usize + 1;

pub(in crate::table::mutation::query_creation) fn fragments<'a>(
    schema: &TableSchema,
    native_id: i32,
    definition: impl Into<SelectView<'a>>,
    memo: &mut Memo<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Vec<u8>>, QueryCreationError> {
    let definition = definition.into();
    let count = definition
        .fragment_count()
        .ok_or(QueryCreationError::Definition)?;
    budget.charge_allocation(count as u64, size_of::<Vec<u8>>() as u64)?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    rows.push(boundary(
        schema,
        native_id,
        QueryAttribute::Start,
        budget,
        cancelled,
    )?);
    rows.push(boundary(
        schema,
        native_id,
        QueryAttribute::Type,
        budget,
        cancelled,
    )?);
    super::parameters::append(
        schema,
        native_id,
        definition.parameters(),
        memo,
        &mut rows,
        budget,
        cancelled,
    )?;

    let predicate = definition.predicate();
    let mut flags = match predicate.distinct {
        SelectQueryDistinct::All => 0,
        SelectQueryDistinct::Distinct => DISTINCT,
        SelectQueryDistinct::DistinctRow => DISTINCT_ROW,
    };
    let mut top = ArrayString::<TOP_TEXT_BYTES>::new();
    if let Some(selected) = predicate.top {
        flags |= TOP;
        if selected.percent {
            flags |= PERCENT;
        }
        write!(top, "{}", selected.count).map_err(|_| QueryCreationError::Definition)?;
    }
    rows.push(encode(
        schema,
        Some(memo),
        |name| match name {
            "ObjectId" => Cell::Long(native_id),
            "Attribute" => Cell::Byte(QueryAttribute::Flags.code()),
            "Order" => Cell::Binary(&ORDER),
            "Flag" => Cell::Short(flags),
            "Name1" if predicate.top.is_some() => Cell::Text(&top),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )?);
    append_relations(
        schema,
        native_id,
        definition.relations,
        memo,
        &mut rows,
        budget,
        cancelled,
    )?;
    for (position, projection) in definition.projections().iter().enumerate() {
        check(budget, cancelled)?;
        let order = ordinal(position)?;
        match projection {
            NativeSelectQueryProjection::Source(field) => {
                let expression = field.reference(budget, cancelled)?;
                rows.push(expression_row(
                    schema,
                    native_id,
                    ExpressionRow {
                        attribute: QueryAttribute::Column,
                        order: &order,
                        expression: &expression,
                        name: field.alias(),
                    },
                    memo,
                    budget,
                    cancelled,
                )?);
            }
            NativeSelectQueryProjection::Expression { expression, alias } => {
                rows.push(expression_row(
                    schema,
                    native_id,
                    ExpressionRow {
                        attribute: QueryAttribute::Column,
                        order: &order,
                        expression,
                        name: alias.as_deref(),
                    },
                    memo,
                    budget,
                    cancelled,
                )?);
            }
        }
    }

    if let Some(expression) = definition.selection() {
        rows.push(expression_row(
            schema,
            native_id,
            ExpressionRow {
                attribute: QueryAttribute::Where,
                order: &ORDER,
                expression,
                name: None,
            },
            memo,
            budget,
            cancelled,
        )?);
    }

    for (position, expression) in definition.group_by().iter().enumerate() {
        let order = ordinal(position)?;
        rows.push(expression_row(
            schema,
            native_id,
            ExpressionRow {
                attribute: QueryAttribute::GroupBy,
                order: &order,
                expression,
                name: None,
            },
            memo,
            budget,
            cancelled,
        )?);
    }

    if let Some(expression) = definition.having() {
        rows.push(expression_row(
            schema,
            native_id,
            ExpressionRow {
                attribute: QueryAttribute::Having,
                order: &ORDER,
                expression,
                name: None,
            },
            memo,
            budget,
            cancelled,
        )?);
    }

    for (position, sort) in definition.order_by().iter().enumerate() {
        let order = ordinal(position)?;
        rows.push(expression_row(
            schema,
            native_id,
            ExpressionRow {
                attribute: QueryAttribute::OrderBy,
                order: &order,
                expression: sort.expression(),
                name: sort.descending().then_some("D"),
            },
            memo,
            budget,
            cancelled,
        )?);
    }
    rows.push(boundary(
        schema,
        native_id,
        QueryAttribute::End,
        budget,
        cancelled,
    )?);
    if rows.len() != count {
        return Err(QueryCreationError::Preservation);
    }

    Ok(rows)
}

struct ExpressionRow<'a> {
    attribute: QueryAttribute,
    order: &'a [u8; size_of::<u32>()],
    expression: &'a str,
    name: Option<&'a str>,
}

fn expression_row(
    schema: &TableSchema,
    native_id: i32,
    row: ExpressionRow<'_>,
    memo: &mut Memo<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    encode(
        schema,
        Some(memo),
        |name| match name {
            "ObjectId" => Cell::Long(native_id),
            "Attribute" => Cell::Byte(row.attribute.code()),
            "Order" => Cell::Binary(row.order),
            "Expression" => Cell::Text(row.expression),
            "Name1" => row.name.map_or(Cell::Null, Cell::Text),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "The existing row owner keeps schema, source roles and cumulative pools explicit."
)]
fn append_relations(
    schema: &TableSchema,
    native_id: i32,
    relations: Relations<'_>,
    memo: &mut Memo<'_>,
    rows: &mut Vec<Vec<u8>>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    match relations {
        Relations::Single { table, alias } => {
            rows.push(table_row(
                schema, native_id, table, alias, &ORDER, memo, budget, cancelled,
            )?);
        }
        Relations::Forest { sources, nodes, .. } => {
            for (position, source) in sources.iter().enumerate() {
                check(budget, cancelled)?;
                let order = ordinal(position)?;
                rows.push(table_row(
                    schema,
                    native_id,
                    source.table(),
                    source.alias(),
                    &order,
                    memo,
                    budget,
                    cancelled,
                )?);
            }
            let mut position = 0;
            for node in nodes {
                check(budget, cancelled)?;
                let NativeRelationalSelectNode::Join {
                    left_endpoint_occurrence,
                    right_endpoint_occurrence,
                    kind,
                    condition,
                    ..
                } = node
                else {
                    continue;
                };
                let left = sources
                    .get(*left_endpoint_occurrence as usize)
                    .ok_or(QueryCreationError::Definition)?;
                let right = sources
                    .get(*right_endpoint_occurrence as usize)
                    .ok_or(QueryCreationError::Definition)?;
                let order = ordinal(position)?;
                position += 1;
                rows.push(encode(
                    schema,
                    Some(memo),
                    |name| match name {
                        "ObjectId" => Cell::Long(native_id),
                        "Attribute" => Cell::Byte(QueryAttribute::Join.code()),
                        "Order" => Cell::Binary(&order),
                        "Flag" => Cell::Short(kind.native_flag()),
                        "Name1" => Cell::Text(left.label()),
                        "Name2" => Cell::Text(right.label()),
                        "Expression" => Cell::Text(condition),
                        _ => Cell::Null,
                    },
                    budget,
                    cancelled,
                )?);
            }
        }
    }
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "Typed native cell encoding keeps each table-role fact explicit."
)]
fn table_row(
    schema: &TableSchema,
    native_id: i32,
    table: &str,
    alias: Option<&str>,
    order: &[u8; 4],
    memo: &mut Memo<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    encode(
        schema,
        Some(memo),
        |name| match name {
            "ObjectId" => Cell::Long(native_id),
            "Attribute" => Cell::Byte(QueryAttribute::Table.code()),
            "Order" => Cell::Binary(order),
            "Name1" => Cell::Text(table),
            "Name2" => alias.map_or(Cell::Null, Cell::Text),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )
}
