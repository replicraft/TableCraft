//! Primary-backed UPDATE roles over the same declared-cell and Memo owners.
use super::super::memo::Memo;
use super::{Cell, ORDER, encode, ordinal};
use crate::{
    InspectError, NativeUpdateQueryDeclaration, QueryAttribute as A, QueryCreationError,
    TableSchema, header::check,
};
use tablecraft_core::limits::ResourceBudget;

const UPDATE_TYPE_FLAG: i16 = 4;
const ORDINARY_UPDATE_FLAGS: i16 = 0;

pub(in crate::table::mutation::query_creation) fn fragments(
    schema: &TableSchema,
    native_id: i32,
    definition: &NativeUpdateQueryDeclaration,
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
    rows.push(boundary(schema, native_id, A::Start, budget, cancelled)?);
    rows.push(boundary(schema, native_id, A::Type, budget, cancelled)?);
    super::parameters::append(
        schema,
        native_id,
        definition.parameters(),
        memo,
        &mut rows,
        budget,
        cancelled,
    )?;
    rows.push(boundary(schema, native_id, A::Flags, budget, cancelled)?);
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
    for (position, assignment) in definition.assignments().iter().enumerate() {
        check(budget, cancelled)?;
        let order = ordinal(position)?;
        rows.push(encode(
            schema,
            Some(memo),
            |name| match name {
                "ObjectId" => Cell::Long(native_id),
                "Attribute" => Cell::Byte(A::Column.code()),
                "Order" => Cell::Binary(&order),
                "Flag" => Cell::Short(ORDINARY_UPDATE_FLAGS),
                "Name2" => Cell::Text(assignment.target()),
                "Expression" => Cell::Text(assignment.expression()),
                _ => Cell::Null,
            },
            budget,
            cancelled,
        )?);
    }
    if let Some(expression) = definition.selection() {
        rows.push(encode(
            schema,
            Some(memo),
            |name| match name {
                "ObjectId" => Cell::Long(native_id),
                "Attribute" => Cell::Byte(A::Where.code()),
                "Order" => Cell::Binary(&ORDER),
                "Expression" => Cell::Text(expression),
                _ => Cell::Null,
            },
            budget,
            cancelled,
        )?);
    }
    rows.push(boundary(schema, native_id, A::End, budget, cancelled)?);
    Ok(rows)
}

fn boundary(
    schema: &TableSchema,
    native_id: i32,
    attribute: A,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    if !matches!(attribute, A::Start | A::Type | A::Flags | A::End) {
        return Err(QueryCreationError::Definition);
    }
    encode(
        schema,
        None,
        |name| match (name, attribute) {
            ("ObjectId", _) => Cell::Long(native_id),
            ("Attribute", _) => Cell::Byte(attribute.code()),
            ("Order", _) => Cell::Binary(&ORDER),
            ("Flag", A::Type) => Cell::Short(UPDATE_TYPE_FLAG),
            ("Flag", A::Start | A::Flags) => Cell::Short(ORDINARY_UPDATE_FLAGS),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )
}
