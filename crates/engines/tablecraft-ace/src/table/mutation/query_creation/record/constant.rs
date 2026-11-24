//! Actual constant SELECT serializer, shared by creation and body replacement.
use super::{Cell, ORDER, encode};
use crate::{
    InspectError, NativeConstantQueryDeclaration, QueryAttribute, QueryCreationError, TableSchema,
    header::check,
};
use arrayvec::ArrayString;
use std::fmt::Write;
use tablecraft_core::limits::ResourceBudget;

const INTEGER_TEXT_BYTES: usize = i32::MIN.unsigned_abs().ilog10() as usize + 2;
const SELECT_TYPE: i16 = 1;
const ATTRIBUTES: [QueryAttribute; 5] = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Column,
    QueryAttribute::End,
];

pub(in crate::table::mutation::query_creation) const FRAGMENT_COUNT: usize = ATTRIBUTES.len();

pub(in crate::table::mutation::query_creation) fn fragments(
    schema: &TableSchema,
    native_id: i32,
    definition: &NativeConstantQueryDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Vec<u8>>, QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge_allocation(ATTRIBUTES.len() as u64, size_of::<Vec<u8>>() as u64)?;
    let mut records = Vec::new();
    records
        .try_reserve_exact(ATTRIBUTES.len())
        .map_err(|_| InspectError::Allocation)?;
    let mut literal = ArrayString::<INTEGER_TEXT_BYTES>::new();
    write!(literal, "{}", definition.value()).map_err(|_| QueryCreationError::Definition)?;

    for attribute in ATTRIBUTES {
        records.push(encode(
            schema,
            None,
            |name| match (name, attribute) {
                ("ObjectId", _) => Cell::Long(native_id),
                ("Attribute", _) => Cell::Byte(attribute.code()),
                ("Order", _) => Cell::Binary(&ORDER),
                ("Flag", QueryAttribute::Type) => Cell::Short(SELECT_TYPE),
                ("Flag", QueryAttribute::Flags) => Cell::Short(0),
                ("Expression", QueryAttribute::Column) => Cell::Text(&literal),
                ("Name1", QueryAttribute::Column) => Cell::Text(definition.alias()),
                _ => Cell::Null,
            },
            budget,
            cancelled,
        )?);
    }
    Ok(records)
}
