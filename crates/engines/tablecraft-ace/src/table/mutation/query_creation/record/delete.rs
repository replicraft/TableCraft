//! DELETE role construction over the existing declared-cell and Memo owners.
use super::super::memo::Memo;
use super::{Cell, ORDER, encode, ordinal};
use crate::{
    InspectError, NativeDeleteQueryDeclaration, QueryAttribute as A, QueryCreationError,
    TableSchema, header::check,
};
use tablecraft_core::limits::ResourceBudget;

const DELETE_TYPE_FLAG: i16 = 5;
const STAR_FLAG: i16 = 1;
const DISTINCT_ROW_FLAG: i16 = 8;

pub(in crate::table::mutation::query_creation) fn fragments(
    schema: &TableSchema,
    native_id: i32,
    definition: &NativeDeleteQueryDeclaration,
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
        A::Start,
        definition,
        budget,
        cancelled,
    )?);
    rows.push(boundary(
        schema,
        native_id,
        A::Type,
        definition,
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
    rows.push(boundary(
        schema,
        native_id,
        A::Flags,
        definition,
        budget,
        cancelled,
    )?);
    rows.push(encode(
        schema,
        Some(memo),
        |name| match name {
            "ObjectId" => Cell::Long(native_id),
            "Attribute" => Cell::Byte(A::Table.code()),
            "Order" => Cell::Binary(&ORDER),
            "Name1" => Cell::Text(definition.table()),
            "Name2" => definition.source_alias().map_or(Cell::Null, Cell::Text),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )?);
    for (position, target) in definition.targets().unwrap_or_default().iter().enumerate() {
        check(budget, cancelled)?;
        let order = ordinal(position)?;
        rows.push(encode(
            schema,
            Some(memo),
            |name| match name {
                "ObjectId" => Cell::Long(native_id),
                "Attribute" => Cell::Byte(A::Column.code()),
                "Order" => Cell::Binary(&order),
                "Flag" => Cell::Short(0),
                "Expression" => Cell::Text(target),
                _ => Cell::Null,
            },
            budget,
            cancelled,
        )?);
    }
    if let Some(selection) = definition.selection() {
        rows.push(encode(
            schema,
            Some(memo),
            |name| match name {
                "ObjectId" => Cell::Long(native_id),
                "Attribute" => Cell::Byte(A::Where.code()),
                "Order" => Cell::Binary(&ORDER),
                "Expression" => Cell::Text(selection),
                _ => Cell::Null,
            },
            budget,
            cancelled,
        )?);
    }
    rows.push(boundary(
        schema,
        native_id,
        A::End,
        definition,
        budget,
        cancelled,
    )?);
    if rows.len() != count {
        return Err(QueryCreationError::Preservation);
    }
    Ok(rows)
}

fn boundary(
    schema: &TableSchema,
    native_id: i32,
    attribute: A,
    definition: &NativeDeleteQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    if !matches!(attribute, A::Start | A::Type | A::Flags | A::End) {
        return Err(QueryCreationError::Definition);
    }
    let flags = if definition.targets().is_none() {
        STAR_FLAG
    } else {
        0
    } | if definition.distinct_row() {
        DISTINCT_ROW_FLAG
    } else {
        0
    };
    encode(
        schema,
        None,
        |name| match (name, attribute) {
            ("ObjectId", _) => Cell::Long(native_id),
            ("Attribute", _) => Cell::Byte(attribute.code()),
            ("Order", _) => Cell::Binary(&ORDER),
            ("Flag", A::Type) => Cell::Short(DELETE_TYPE_FLAG),
            ("Flag", A::Start) => Cell::Short(0),
            ("Flag", A::Flags) => Cell::Short(flags),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )
}
