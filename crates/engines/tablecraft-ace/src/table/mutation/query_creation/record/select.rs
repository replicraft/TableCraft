//! Native SELECT role recipe over the shared declared-cell encoder.
use super::super::memo::Memo;
use super::{Cell, ORDER, boundary, encode};
use crate::{
    InspectError, NativeSelectQueryDeclaration, NativeSelectQueryProjection, QueryAttribute,
    QueryCreationError, SelectQueryDistinct, SelectQueryParameterType, TableSchema,
    encode_query_parameter_prompt,
    format::data_type,
    header::check,
    queries::{
        creation::select::definition::prompt_error,
        select_flags::{DISTINCT, DISTINCT_ROW, PERCENT, TOP, VALUE_PARAMETER},
    },
};
use arrayvec::ArrayString;
use std::fmt::Write;
use tablecraft_core::limits::ResourceBudget;

const TOP_TEXT_BYTES: usize = u32::MAX.ilog10() as usize + 1;

pub(in crate::table::mutation::query_creation) fn fragments(
    schema: &TableSchema,
    native_id: i32,
    definition: &NativeSelectQueryDeclaration,
    memo: &mut Memo<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Vec<u8>>, QueryCreationError> {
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
    for (position, parameter) in definition.parameters().iter().enumerate() {
        check(budget, cancelled)?;
        let order = ordinal(position)?;
        let prompt = encode_query_parameter_prompt(parameter.name(), budget, cancelled)
            .map_err(prompt_error)?;
        let (flag, extra) = match parameter.data_type() {
            SelectQueryParameterType::Value => (VALUE_PARAMETER, None),
            SelectQueryParameterType::Boolean => (i16::from(data_type::BOOLEAN), None),
            SelectQueryParameterType::Byte => (i16::from(data_type::BYTE), None),
            SelectQueryParameterType::Int16 => (i16::from(data_type::INT16), None),
            SelectQueryParameterType::Int32 => (i16::from(data_type::INT32), None),
            SelectQueryParameterType::Currency => (i16::from(data_type::CURRENCY), None),
            SelectQueryParameterType::Single => (i16::from(data_type::SINGLE), None),
            SelectQueryParameterType::Double => (i16::from(data_type::DOUBLE), None),
            SelectQueryParameterType::DateTime => (i16::from(data_type::DATE_TIME), None),
            SelectQueryParameterType::Binary => (i16::from(data_type::SHORT_BINARY), None),
            SelectQueryParameterType::Text { length } => (i16::from(data_type::SHORT_TEXT), length),
            SelectQueryParameterType::LongBinary => (i16::from(data_type::OLE), None),
            SelectQueryParameterType::Guid => (i16::from(data_type::GUID), None),
        };
        let extra = extra
            .map(i32::try_from)
            .transpose()
            .map_err(|_| QueryCreationError::Definition)?;
        rows.push(encode(
            schema,
            Some(memo),
            |name| match name {
                "ObjectId" => Cell::Long(native_id),
                "Attribute" => Cell::Byte(QueryAttribute::Parameter.code()),
                "Order" => Cell::Binary(&order),
                "Flag" => Cell::Short(flag),
                "LvExtra" => extra.map_or(Cell::Null, Cell::Long),
                "Name1" => Cell::Text(&prompt),
                _ => Cell::Null,
            },
            budget,
            cancelled,
        )?);
    }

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
    rows.push(encode(
        schema,
        Some(memo),
        |name| match name {
            "ObjectId" => Cell::Long(native_id),
            "Attribute" => Cell::Byte(QueryAttribute::Table.code()),
            "Order" => Cell::Binary(&ORDER),
            "Name1" => Cell::Text(definition.table()),
            "Name2" => definition.source_alias().map_or(Cell::Null, Cell::Text),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )?);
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

fn ordinal(position: usize) -> Result<[u8; size_of::<u32>()], QueryCreationError> {
    u32::try_from(position)
        .ok()
        .and_then(|value| value.checked_add(1))
        .map(u32::to_be_bytes)
        .ok_or(QueryCreationError::Definition)
}
