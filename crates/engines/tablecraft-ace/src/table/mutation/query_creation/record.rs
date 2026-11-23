//! Borrowed declared cells below the operation-specific system-row certificate.
pub(super) mod delete;
mod parameters;
pub(super) mod select;
pub(super) mod update;

use super::memo::Memo;

use super::super::{
    record_insertion::{build::assemble_with, fixed},
    record_serialization::{
        copy,
        long_value::{Encoded, StorageChoice},
        storage, utf16,
    },
};
use crate::queries::creation::kind::QueryFamily;
use crate::{
    EditError, InspectError, QueryAttribute, QueryCreationDefinition, QueryCreationError,
    TableSchema,
    format::data_type::{LONG_TEXT, SHORT_BINARY, SHORT_TEXT},
    header::check,
};
use arrayvec::ArrayString;
use std::fmt::Write;
use tablecraft_core::{
    limits::ResourceBudget,
    values::{LegacyDateTime, Value},
};

const INTEGER_TEXT_BYTES: usize = i32::MIN.unsigned_abs().ilog10() as usize + 2;
const SELECT_TYPE: i16 = 1;
const QUERY_OBJECT_TYPE: i16 = 5;
const SYSTEM_TABLE_TYPE: i16 = 1;
const SYSTEM_TABLE_FLAGS: i32 = 0x8000_0002_u32 as i32;
const ORDER: [u8; size_of::<u32>()] = [0, 0, 0, 1];
const ATTRIBUTES: [QueryAttribute; 5] = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Column,
    QueryAttribute::End,
];

#[derive(Clone, Copy)]
enum Cell<'a> {
    Null,
    Byte(u8),
    Short(i16),
    Long(i32),
    Date(LegacyDateTime),
    Text(&'a str),
    Binary(&'a [u8]),
}

impl Cell<'_> {
    fn present(self) -> bool {
        !matches!(self, Self::Null)
    }

    fn scalar(self) -> Result<Value, EditError> {
        Ok(match self {
            Self::Null => Value::Null,
            Self::Byte(value) => Value::Byte(value),
            Self::Short(value) => Value::Int16(value),
            Self::Long(value) => Value::Int32(value),
            Self::Date(value) => Value::DateTime(value),
            Self::Text(_) | Self::Binary(_) => return Err(EditError::Preservation),
        })
    }
}

pub(super) struct CatalogQuery<'a> {
    pub parent: i32,
    pub native_id: i32,
    pub name: &'a str,
    pub captured_at: LegacyDateTime,
    pub family: QueryFamily,
}

pub(super) fn catalog(
    schema: &TableSchema,
    query: CatalogQuery<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    encode(
        schema,
        None,
        |name| match name {
            "Id" => Cell::Long(query.native_id),
            "ParentId" => Cell::Long(query.parent),
            "Type" => Cell::Short(QUERY_OBJECT_TYPE),
            "Flags" => Cell::Long(i32::from(query.family.catalog_flags())),
            "DateCreate" | "DateUpdate" => Cell::Date(query.captured_at),
            "Name" => Cell::Text(query.name),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )
}

/// The new system row is encoded as its actual type and flags, never retagged
/// from a user Query record. Both DATE cells use the caller's captured fact.
pub(super) fn query_storage_catalog(
    schema: &TableSchema,
    parent: i32,
    definition_page: u32,
    captured_at: LegacyDateTime,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    let native_id = i32::try_from(definition_page).map_err(|_| QueryCreationError::Source)?;
    encode(
        schema,
        None,
        |name| match name {
            "Id" => Cell::Long(native_id),
            "ParentId" => Cell::Long(parent),
            "Type" => Cell::Short(SYSTEM_TABLE_TYPE),
            "Flags" => Cell::Long(SYSTEM_TABLE_FLAGS),
            "DateCreate" | "DateUpdate" => Cell::Date(captured_at),
            "Name" => Cell::Text("MSysQueries"),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )
}

pub(super) fn fragments(
    schema: &TableSchema,
    native_id: i32,
    definition: &QueryCreationDefinition,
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

fn encode<'cell>(
    schema: &TableSchema,
    mut memo: Option<&mut Memo<'_>>,
    cell: impl Fn(&str) -> Cell<'cell>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    check(budget, cancelled)?;
    let count = schema.layout.variable_slots;
    budget.charge_allocation(count as u64, size_of::<usize>() as u64)?;
    budget.charge_allocation(count as u64, size_of::<Vec<u8>>() as u64)?;
    let mut variables = Vec::new();
    variables
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    variables.resize(count, usize::MAX);
    let mut payloads = Vec::new();
    payloads
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    for (position, column) in schema.columns().iter().enumerate() {
        check(budget, cancelled)?;
        if !column.fixed() {
            let slot = variables
                .get_mut(column.field.variable)
                .filter(|slot| **slot == usize::MAX)
                .ok_or(QueryCreationError::Source)?;
            *slot = position;
        }
    }
    for &position in &variables {
        let column = schema
            .columns()
            .get(position)
            .ok_or(QueryCreationError::Source)?;
        let payload = match cell(column.name()) {
            Cell::Null => Vec::new(),
            Cell::Binary(bytes) if column.native_type() == SHORT_BINARY => {
                if bytes.len() > column.storage_length() {
                    return Err(QueryCreationError::Definition);
                }
                copy(bytes, budget, cancelled)?
            }
            Cell::Text(text) if column.native_type() == SHORT_TEXT => {
                storage::encode_text_preferred(column, text, budget, cancelled)?
            }
            Cell::Text(text) if column.native_type() == LONG_TEXT => {
                let encoded = Encoded::Present(utf16::encode(text, budget, cancelled)?);
                if encoded.preferred() == StorageChoice::Inline {
                    encoded.descriptor(StorageChoice::Inline, None, budget, cancelled)?
                } else {
                    memo.as_deref_mut()
                        .ok_or(QueryCreationError::Definition)?
                        .store(encoded, budget, cancelled)?
                }
            }
            _ => return Err(QueryCreationError::Definition),
        };
        payloads.push(payload);
    }

    assemble_with(
        schema,
        &variables,
        payloads,
        |_, column, target| {
            let value = cell(column.name());
            if column.fixed() {
                fixed::write(column, &value.scalar()?, target)
            } else {
                Ok(value.present())
            }
        },
        budget,
        cancelled,
    )
    .map_err(Into::into)
}

/// Actual local source and ordered direct-field projection fragments.
pub(super) fn local_fragments(
    schema: &TableSchema,
    native_id: i32,
    definition: &crate::LocalSelectQueryCreationDefinition,
    memo: &mut Memo<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Vec<u8>>, QueryCreationError> {
    let count = definition
        .projections()
        .len()
        .checked_add(5)
        .ok_or(QueryCreationError::Definition)?;
    u32::try_from(count).map_err(|_| QueryCreationError::Definition)?;
    budget.charge_allocation(count as u64, size_of::<Vec<u8>>() as u64)?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    for attribute in [
        QueryAttribute::Start,
        QueryAttribute::Type,
        QueryAttribute::Flags,
    ] {
        rows.push(boundary(schema, native_id, attribute, budget, cancelled)?);
    }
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
    for (position, field) in definition.projections().iter().enumerate() {
        check(budget, cancelled)?;
        let ordinal = u32::try_from(position)
            .ok()
            .and_then(|value| value.checked_add(1))
            .ok_or(QueryCreationError::Definition)?
            .to_be_bytes();
        let expression = field.reference(budget, cancelled)?;
        rows.push(encode(
            schema,
            Some(memo),
            |name| match name {
                "ObjectId" => Cell::Long(native_id),
                "Attribute" => Cell::Byte(QueryAttribute::Column.code()),
                "Order" => Cell::Binary(&ordinal),
                "Expression" => Cell::Text(&expression),
                "Name1" => field.alias().map_or(Cell::Null, Cell::Text),
                _ => Cell::Null,
            },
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
    Ok(rows)
}

fn boundary(
    schema: &TableSchema,
    native_id: i32,
    attribute: QueryAttribute,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, QueryCreationError> {
    if !matches!(
        attribute,
        QueryAttribute::Start | QueryAttribute::Type | QueryAttribute::Flags | QueryAttribute::End
    ) {
        return Err(QueryCreationError::Definition);
    }
    encode(
        schema,
        None,
        |name| match (name, attribute) {
            ("ObjectId", _) => Cell::Long(native_id),
            ("Attribute", _) => Cell::Byte(attribute.code()),
            ("Order", _) => Cell::Binary(&ORDER),
            ("Flag", QueryAttribute::Type) => Cell::Short(SELECT_TYPE),
            ("Flag", QueryAttribute::Flags) => Cell::Short(0),
            _ => Cell::Null,
        },
        budget,
        cancelled,
    )
}

pub(super) fn ordinal(position: usize) -> Result<[u8; size_of::<u32>()], QueryCreationError> {
    u32::try_from(position)
        .ok()
        .and_then(|value| value.checked_add(1))
        .map(u32::to_be_bytes)
        .ok_or(QueryCreationError::Definition)
}
