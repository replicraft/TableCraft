//! Fresh storage, independent requested-row reconstruction and literal complement.
pub(super) mod append;

use super::{
    SourcePolicy,
    memo::proof::{MemoProof, verify_inline},
};

use super::source::{self, Source};
use crate::queries::creation::kind::QueryFamily;
use crate::{
    InspectError, NativeConstantQueryDeclaration, NativeImage, QueryAttribute,
    QueryCreationDefinition, QueryCreationError, TableSchema,
    format::{
        data_append::Page,
        data_type::{LONG_TEXT, SHORT_TEXT},
        layout::RECORD_COUNT_OFFSET,
        page::PAGE_BYTES,
        reader::Reader,
        row::{MASK_BITS, slot_offset},
    },
    header::check,
    read_saved_query_definition,
    table::{record as native_record, record_layout},
};
use crate::{
    NativeLocalSelectProjection, SelectQueryDistinct, SelectQueryParameterType,
    SelectQueryPredicate,
};
use crate::{format::data_type, queries::select_flags};
use arrayvec::ArrayString;
use std::{fmt::Write, io::Cursor, ops::Range};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::{LegacyDateTime, Value},
};

const UPDATE_TYPE_FLAG: i16 = 4;
const DELETE_TYPE_FLAG: i16 = 5;
const DELETE_STAR_FLAG: i16 = 1;
const DELETE_DISTINCT_ROW_FLAG: i16 = 8;
const ORDINARY_UPDATE_FLAGS: i16 = 0;

const INTEGER_TEXT_BYTES: usize = i32::MIN.unsigned_abs().ilog10() as usize + 2;
const ATTRIBUTES: [QueryAttribute; 5] = [
    QueryAttribute::Start,
    QueryAttribute::Type,
    QueryAttribute::Flags,
    QueryAttribute::Column,
    QueryAttribute::End,
];
const ORDER: [u8; size_of::<u32>()] = [0, 0, 0, 1];
const SHORT_TEXT_ESCAPE: [u8; 3] = [0xff, 0xfe, 0];

pub(super) fn verify(
    before: &NativeImage,
    after: &NativeImage,
    original: &Source,
    definition: &QueryCreationDefinition,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    let fresh =
        source::capture_after_for_policy(after, QueryFamily::Select, policy, budget, cancelled)?;
    let old = &original.storage;
    if before.as_bytes().len() != after.as_bytes().len()
        || fresh.cohort != old.cohort
        || fresh.parent != old.parent
        || fresh.catalog_page != old.catalog_page
        || fresh.query_page != old.query_page
        || fresh.catalog.definition_page() != old.catalog.definition_page()
        || fresh.queries.definition_page() != old.queries.definition_page()
        || old.catalog.declared_rows().checked_add(1) != Some(fresh.catalog.declared_rows())
        || old.queries.declared_rows().checked_add(5) != Some(fresh.queries.declared_rows())
    {
        return Err(QueryCreationError::Preservation);
    }

    let old_catalog = capture(
        before,
        old.catalog_page,
        old.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let new_catalog = capture(
        after,
        fresh.catalog_page,
        fresh.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let old_queries = capture(
        before,
        old.query_page,
        old.queries.definition_page(),
        budget,
        cancelled,
    )?;
    let new_queries = capture(
        after,
        fresh.query_page,
        fresh.queries.definition_page(),
        budget,
        cancelled,
    )?;
    budget.charge(
        Resource::Steps,
        (old_catalog.count + old_queries.count) as u64 * 2,
    )?;
    if new_catalog.count != old_catalog.count + 1
        || new_queries.count != old_queries.count + ATTRIBUTES.len()
        || new_catalog.records[..old_catalog.count] != old_catalog.records
        || new_queries.records[..old_queries.count] != old_queries.records
    {
        return Err(QueryCreationError::Preservation);
    }

    verify_record(
        after,
        &fresh.catalog,
        record(
            after,
            fresh.catalog_page,
            &new_catalog.records[old_catalog.count],
        )?,
        Expected::QueryCatalog {
            family: QueryFamily::Select,
            parent: old.parent,
            native_id: original.native_id,
            name: definition.name(),
            captured_at: definition.captured_at(),
        },
        None,
        budget,
        cancelled,
    )?;
    for (ordinal, attribute) in ATTRIBUTES.into_iter().enumerate() {
        verify_record(
            after,
            &fresh.queries,
            record(
                after,
                fresh.query_page,
                &new_queries.records[old_queries.count + ordinal],
            )?,
            Expected::ConstantFragment {
                native_id: original.native_id,
                definition: definition.declaration(),
                attribute,
            },
            None,
            budget,
            cancelled,
        )?;
    }

    let scope = after.catalog().catalog().scope();
    let saved = read_saved_query_definition(
        &mut after.reader(),
        scope,
        definition.name(),
        budget,
        cancelled,
    )?;
    let origin = saved.origin();
    budget.charge(
        Resource::Steps,
        (saved.object().name().as_str().len() + definition.name().len()) as u64,
    )?;
    if saved.object().name().as_str() != definition.name()
        || origin.native_id() != original.native_id
        || origin.parent_id() != old.parent
        || origin.type_code() != 5
        || origin.flags() != 0
        || origin.page() != fresh.catalog_page
        || usize::from(origin.slot()) != old_catalog.count
        || saved.rows().len() != ATTRIBUTES.len()
    {
        return Err(QueryCreationError::Preservation);
    }
    let mut literal = ArrayString::<INTEGER_TEXT_BYTES>::new();
    write!(literal, "{}", definition.value()).map_err(|_| QueryCreationError::Preservation)?;
    for (row, code) in saved.rows().iter().zip(ATTRIBUTES) {
        check(budget, cancelled)?;
        let compared = row.name1().map_or(0, str::len)
            + row.expression().map_or(0, str::len)
            + definition.alias().len()
            + literal.len()
            + ORDER.len();
        budget.charge(Resource::Steps, compared as u64 + 1)?;
        let column = code == QueryAttribute::Column;
        let flag = match code {
            QueryAttribute::Type => Some(1),
            QueryAttribute::Flags => Some(0),
            _ => None,
        };
        if row.native_object_id() != original.native_id
            || row.attribute() != Some(code)
            || row.flag() != flag
            || row.extra().is_some()
            || row.order() != Some(ORDER.as_slice())
            || row.name1() != column.then_some(definition.alias())
            || row.name2().is_some()
            || row.expression() != column.then_some(literal.as_str())
        {
            return Err(QueryCreationError::Preservation);
        }
    }

    let catalog_count = old.catalog.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    let query_count = old.queries.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    for (at, (&left, &right)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate() {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        if left == right {
            continue;
        }
        let count = (catalog_count..catalog_count + size_of::<u32>()).contains(&at)
            || (query_count..query_count + size_of::<u32>()).contains(&at);
        let page_number = at / PAGE_BYTES;
        let offset = at % PAGE_BYTES;
        let append = page_number == old.catalog_page as usize
            && append_scope(offset, &old_catalog, &new_catalog)
            || page_number == old.query_page as usize
                && append_scope(offset, &old_queries, &new_queries);
        if !count && !append {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) enum Expected<'a> {
    QueryCatalog {
        family: QueryFamily,
        parent: i32,
        native_id: i32,
        name: &'a str,
        captured_at: LegacyDateTime,
    },
    QueryStorage {
        parent: i32,
        native_id: i32,
        captured_at: LegacyDateTime,
    },
    SelectBoundary {
        native_id: i32,
        attribute: QueryAttribute,
    },
    UpdateBoundary {
        native_id: i32,
        attribute: QueryAttribute,
    },
    DeleteBoundary {
        native_id: i32,
        attribute: QueryAttribute,
        star: bool,
        distinct_row: bool,
    },
    DeleteTarget {
        native_id: i32,
        expression: &'a str,
        ordinal: u32,
    },
    UpdateAssignment {
        native_id: i32,
        target: &'a str,
        expression: &'a str,
        ordinal: u32,
    },
    SelectFlags {
        native_id: i32,
        predicate: SelectQueryPredicate,
    },
    SelectParameter {
        native_id: i32,
        prompt: &'a str,
        bracketed: bool,
        data_type: SelectQueryParameterType,
        ordinal: u32,
    },
    SelectExpression {
        native_id: i32,
        attribute: QueryAttribute,
        expression: &'a str,
        alias: Option<&'a str>,
        ordinal: u32,
    },
    ConstantFragment {
        native_id: i32,
        definition: &'a NativeConstantQueryDeclaration,
        attribute: QueryAttribute,
    },
    LocalTable {
        native_id: i32,
        table: &'a str,
        alias: Option<&'a str>,
        ordinal: u32,
    },
    LocalJoin {
        native_id: i32,
        left: &'a str,
        right: &'a str,
        expression: &'a str,
        flag: i16,
        ordinal: u32,
    },
    LocalColumn {
        native_id: i32,
        field: &'a NativeLocalSelectProjection,
        ordinal: u32,
    },
}

impl<'a> Expected<'a> {
    fn native_id(self) -> i32 {
        match self {
            Self::QueryCatalog { native_id, .. }
            | Self::QueryStorage { native_id, .. }
            | Self::SelectBoundary { native_id, .. }
            | Self::UpdateBoundary { native_id, .. }
            | Self::DeleteBoundary { native_id, .. }
            | Self::DeleteTarget { native_id, .. }
            | Self::UpdateAssignment { native_id, .. }
            | Self::ConstantFragment { native_id, .. }
            | Self::LocalTable { native_id, .. }
            | Self::LocalJoin { native_id, .. }
            | Self::LocalColumn { native_id, .. }
            | Self::SelectFlags { native_id, .. }
            | Self::SelectParameter { native_id, .. }
            | Self::SelectExpression { native_id, .. } => native_id,
        }
    }

    fn attribute(self) -> Option<QueryAttribute> {
        match self {
            Self::QueryCatalog { .. } | Self::QueryStorage { .. } => None,
            Self::ConstantFragment { attribute, .. }
            | Self::SelectBoundary { attribute, .. }
            | Self::UpdateBoundary { attribute, .. }
            | Self::DeleteBoundary { attribute, .. } => Some(attribute),
            Self::DeleteTarget { .. } => Some(QueryAttribute::Column),
            Self::UpdateAssignment { .. } => Some(QueryAttribute::Column),
            Self::SelectFlags { .. } => Some(QueryAttribute::Flags),
            Self::SelectParameter { .. } => Some(QueryAttribute::Parameter),
            Self::SelectExpression { attribute, .. } => Some(attribute),
            Self::LocalTable { .. } => Some(QueryAttribute::Table),
            Self::LocalJoin { .. } => Some(QueryAttribute::Join),
            Self::LocalColumn { .. } => Some(QueryAttribute::Column),
        }
    }

    fn literal(self) -> Option<i32> {
        match self {
            Self::ConstantFragment { definition, .. } => Some(definition.value()),
            _ => None,
        }
    }

    fn order(self) -> [u8; 4] {
        match self {
            Self::LocalTable { ordinal, .. }
            | Self::LocalJoin { ordinal, .. }
            | Self::DeleteTarget { ordinal, .. }
            | Self::UpdateAssignment { ordinal, .. }
            | Self::LocalColumn { ordinal, .. }
            | Self::SelectParameter { ordinal, .. }
            | Self::SelectExpression { ordinal, .. } => ordinal.to_be_bytes(),
            _ => ORDER,
        }
    }

    fn text<'b>(self, name: &str, literal: &'b str) -> Option<&'b str>
    where
        'a: 'b,
    {
        match (self, name) {
            (Self::QueryCatalog { name, .. }, "Name") => Some(name),
            (Self::QueryStorage { .. }, "Name") => Some("MSysQueries"),
            (
                Self::ConstantFragment {
                    definition,
                    attribute: QueryAttribute::Column,
                    ..
                },
                "Name1",
            ) => Some(definition.alias()),
            (
                Self::ConstantFragment {
                    attribute: QueryAttribute::Column,
                    ..
                },
                "Expression",
            ) => Some(literal),
            (Self::DeleteTarget { expression, .. }, "Expression") => Some(expression),
            (Self::UpdateAssignment { target, .. }, "Name2") => Some(target),
            (Self::UpdateAssignment { expression, .. }, "Expression") => Some(expression),
            (Self::LocalJoin { left, .. }, "Name1") => Some(left),
            (Self::LocalJoin { right, .. }, "Name2") => Some(right),
            (Self::LocalJoin { expression, .. }, "Expression") => Some(expression),
            (Self::LocalTable { table, .. }, "Name1") => Some(table),
            (Self::LocalTable { alias, .. }, "Name2") => alias,
            (Self::LocalColumn { field, .. }, "Name1") => field.alias(),
            (Self::SelectFlags { predicate, .. }, "Name1") => predicate.top.map(|_| literal),
            (Self::SelectExpression { expression, .. }, "Expression") => Some(expression),
            (Self::SelectExpression { alias, .. }, "Name1") => alias,
            _ => None,
        }
    }

    fn required(self, name: &str) -> bool {
        if self.attribute().is_none() {
            return matches!(
                name,
                "Id" | "ParentId" | "Type" | "Flags" | "DateCreate" | "DateUpdate" | "Name"
            );
        }
        if matches!(name, "ObjectId" | "Attribute" | "Order") {
            return true;
        }
        if name == "Flag"
            && matches!(
                self.attribute(),
                Some(QueryAttribute::Type | QueryAttribute::Flags)
            )
        {
            return true;
        }
        match (self, name) {
            (Self::LocalJoin { .. }, "Flag" | "Name1" | "Name2" | "Expression") => true,
            (Self::DeleteTarget { .. }, "Flag" | "Expression") => true,
            (
                Self::DeleteBoundary {
                    attribute: QueryAttribute::Start,
                    ..
                },
                "Flag",
            ) => true,
            (Self::UpdateAssignment { .. }, "Flag" | "Name2" | "Expression") => true,
            (
                Self::UpdateBoundary {
                    attribute: QueryAttribute::Start,
                    ..
                },
                "Flag",
            ) => true,
            (Self::SelectFlags { predicate, .. }, "Name1") => predicate.top.is_some(),
            (Self::SelectParameter { .. }, "Flag" | "Name1") => true,
            (
                Self::SelectParameter {
                    data_type: SelectQueryParameterType::Text { length },
                    ..
                },
                "LvExtra",
            ) => length.is_some(),
            (Self::SelectExpression { .. }, "Expression") => true,
            (Self::SelectExpression { alias, .. }, "Name1") => alias.is_some(),
            (
                Self::ConstantFragment {
                    attribute: QueryAttribute::Column,
                    ..
                },
                "Name1" | "Expression",
            ) => true,
            (Self::LocalTable { .. }, "Name1") | (Self::LocalColumn { .. }, "Expression") => true,
            (Self::LocalTable { alias, .. }, "Name2") => alias.is_some(),
            (Self::LocalColumn { field, .. }, "Name1") => field.alias().is_some(),
            _ => false,
        }
    }

    fn matches(self, name: &str, actual: &Value, literal: &str) -> bool {
        match (name, actual) {
            ("Id", Value::Int32(value)) if self.attribute().is_none() => *value == self.native_id(),
            ("ObjectId", Value::Int32(value)) if self.attribute().is_some() => {
                *value == self.native_id()
            }
            ("ParentId", Value::Int32(value)) => match self {
                Self::QueryCatalog { parent, .. } | Self::QueryStorage { parent, .. } => {
                    *value == parent
                }
                _ => false,
            },
            ("Type", Value::Int16(value)) => match self {
                Self::QueryCatalog { .. } => *value == 5,
                Self::QueryStorage { .. } => *value == 1,
                _ => false,
            },
            ("Flags", Value::Int32(value)) => match self {
                Self::QueryCatalog { family, .. } => *value == i32::from(family.catalog_flags()),
                Self::QueryStorage { .. } => *value == 0x8000_0002_u32 as i32,
                _ => false,
            },
            ("DateCreate" | "DateUpdate", Value::DateTime(value)) => match self {
                Self::QueryCatalog { captured_at, .. } | Self::QueryStorage { captured_at, .. } => {
                    *value == captured_at
                }
                _ => false,
            },
            ("Attribute", Value::Byte(value)) => self
                .attribute()
                .is_some_and(|attribute| *value == attribute.code()),
            ("Flag", Value::Int16(value)) => match self {
                Self::DeleteBoundary {
                    attribute,
                    star,
                    distinct_row,
                    ..
                } => match attribute {
                    QueryAttribute::Type => *value == DELETE_TYPE_FLAG,
                    QueryAttribute::Start => *value == 0,
                    QueryAttribute::Flags => {
                        *value
                            == (if star { DELETE_STAR_FLAG } else { 0 }
                                | if distinct_row {
                                    DELETE_DISTINCT_ROW_FLAG
                                } else {
                                    0
                                })
                    }
                    _ => false,
                },
                Self::LocalJoin { flag, .. } => *value == flag,
                Self::DeleteTarget { .. } => *value == 0,
                Self::UpdateBoundary { attribute, .. } => match attribute {
                    QueryAttribute::Type => *value == UPDATE_TYPE_FLAG,
                    QueryAttribute::Start | QueryAttribute::Flags => {
                        *value == ORDINARY_UPDATE_FLAGS
                    }
                    _ => false,
                },
                Self::UpdateAssignment { .. } => *value == ORDINARY_UPDATE_FLAGS,
                Self::SelectFlags { predicate, .. } => {
                    let distinct = match predicate.distinct {
                        SelectQueryDistinct::All => 0,
                        SelectQueryDistinct::Distinct => select_flags::DISTINCT,
                        SelectQueryDistinct::DistinctRow => select_flags::DISTINCT_ROW,
                    };
                    let top = predicate.top.map_or(0, |top| {
                        if top.percent {
                            select_flags::TOP | select_flags::PERCENT
                        } else {
                            select_flags::TOP
                        }
                    });
                    *value == (distinct | top)
                }
                Self::SelectParameter { data_type, .. } => {
                    *value
                        == match data_type {
                            SelectQueryParameterType::Value => select_flags::VALUE_PARAMETER,
                            SelectQueryParameterType::Boolean => i16::from(data_type::BOOLEAN),
                            SelectQueryParameterType::Byte => i16::from(data_type::BYTE),
                            SelectQueryParameterType::Int16 => i16::from(data_type::INT16),
                            SelectQueryParameterType::Int32 => i16::from(data_type::INT32),
                            SelectQueryParameterType::Currency => i16::from(data_type::CURRENCY),
                            SelectQueryParameterType::Single => i16::from(data_type::SINGLE),
                            SelectQueryParameterType::Double => i16::from(data_type::DOUBLE),
                            SelectQueryParameterType::DateTime => i16::from(data_type::DATE_TIME),
                            SelectQueryParameterType::Binary => i16::from(data_type::SHORT_BINARY),
                            SelectQueryParameterType::Text { .. } => {
                                i16::from(data_type::SHORT_TEXT)
                            }
                            SelectQueryParameterType::LongBinary => i16::from(data_type::OLE),
                            SelectQueryParameterType::Guid => i16::from(data_type::GUID),
                        }
                }
                _ => match self.attribute() {
                    Some(QueryAttribute::Type) => *value == 1,
                    Some(QueryAttribute::Flags) => *value == 0,
                    _ => false,
                },
            },
            ("LvExtra", Value::Int32(value)) => match self {
                Self::SelectParameter {
                    data_type:
                        SelectQueryParameterType::Text {
                            length: Some(length),
                        },
                    ..
                } => i32::try_from(length).ok() == Some(*value),
                _ => false,
            },
            ("Name1", Value::Text(value)) if matches!(self, Self::SelectParameter { .. }) => {
                let Self::SelectParameter {
                    prompt, bracketed, ..
                } = self
                else {
                    return false;
                };
                let parts = if bracketed {
                    ["[", prompt, "]"]
                } else {
                    ["", prompt, ""]
                };
                parts.into_iter().flat_map(str::bytes).eq(value.bytes())
            }
            ("Order", Value::Binary(value)) if self.attribute().is_some() => {
                value.as_slice() == self.order()
            }
            ("Expression", Value::Text(value)) if matches!(self, Self::LocalColumn { .. }) => {
                let Self::LocalColumn { field, .. } = self else {
                    return false;
                };
                let parts = match (field.name(), field.qualifier()) {
                    (Some(name), Some(qualifier)) => ["[", qualifier, "].[", name, "]"],
                    (Some(name), None) => ["[", name, "]", "", ""],
                    (None, Some(qualifier)) => ["[", qualifier, "].*", "", ""],
                    (None, None) => ["*", "", "", "", ""],
                };
                parts.into_iter().flat_map(str::bytes).eq(value.bytes())
            }
            (_, Value::Text(value)) => self
                .text(name, literal)
                .is_some_and(|expected| value == expected),
            (_, Value::Null) => !self.required(name),
            _ => false,
        }
    }
}

pub(super) fn verify_record(
    image: &NativeImage,
    schema: &TableSchema,
    actual: &[u8],
    expected: Expected<'_>,
    mut memo: Option<&mut MemoProof<'_>>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let frame = record_layout::parse(actual, schema, budget)?;
    if frame.count != schema.layout.max_columns
        || frame.offsets.len() != schema.layout.variable_slots + 1
        || frame.offsets.first() != Some(&schema.layout.fixed_end)
        || frame.offsets.last() != Some(&frame.data_end)
    {
        return Err(QueryCreationError::Preservation);
    }
    let mut input = Cursor::new(image.as_bytes());
    let values = {
        let mut reader = Reader {
            source: &mut input,
            header: image.catalog().header(),
            budget,
            cancelled,
            reads: 0,
        };
        native_record::decode(actual, schema, &mut reader)?
    };
    if values.len() != schema.columns().len() {
        return Err(QueryCreationError::Preservation);
    }
    let mut literal = ArrayString::<INTEGER_TEXT_BYTES>::new();
    if let Some(value) = expected.literal() {
        write!(literal, "{value}").map_err(|_| QueryCreationError::Preservation)?;
    }
    if let Expected::SelectFlags { predicate, .. } = expected
        && let Some(top) = predicate.top
    {
        write!(literal, "{}", top.count).map_err(|_| QueryCreationError::Preservation)?;
    }
    for (field, value) in schema.columns().iter().zip(&values) {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, field.name().len() as u64 + 1)?;
        let compared = match value {
            Value::Text(text) => {
                text.len()
                    + expected.text(field.name(), &literal).map_or(0, str::len)
                    + match expected {
                        Expected::LocalColumn { field, .. } => {
                            field.name().map_or(1, str::len)
                                + field.qualifier().map_or(0, str::len)
                                + "[].[]".len()
                        }
                        Expected::SelectParameter { prompt, .. } => prompt.len() + 2,
                        _ => 0,
                    }
            }
            Value::Binary(bytes) => bytes.len() + ORDER.len(),
            _ => 0,
        };
        budget.charge(Resource::Steps, compared as u64 + 1)?;
        if !expected.matches(field.name(), value, &literal) {
            return Err(QueryCreationError::Preservation);
        }
        if field.fixed() && matches!(value, Value::Null) {
            let start = size_of::<u16>() + field.field.offset;
            let end = start
                .checked_add(field.storage_length())
                .ok_or(InspectError::StructureLimit)?;
            budget.charge(Resource::Steps, field.storage_length() as u64)?;
            if actual
                .get(start..end)
                .ok_or(QueryCreationError::Preservation)?
                .iter()
                .any(|byte| *byte != 0)
            {
                return Err(QueryCreationError::Preservation);
            }
        } else if !field.fixed() {
            let start = *frame
                .offsets
                .get(field.field.variable)
                .ok_or(QueryCreationError::Preservation)?;
            let end = *frame
                .offsets
                .get(field.field.variable + 1)
                .ok_or(QueryCreationError::Preservation)?;
            let payload = actual
                .get(start..end)
                .ok_or(QueryCreationError::Preservation)?;
            if matches!(value, Value::Null) && !payload.is_empty() {
                return Err(QueryCreationError::Preservation);
            }
            if field.native_type() == SHORT_TEXT
                && let Value::Text(text) = value
            {
                verify_short_text(payload, text, budget, cancelled)?;
            }
            if field.native_type() == LONG_TEXT && !matches!(value, Value::Null) {
                let Value::Text(text) = value else {
                    return Err(QueryCreationError::Preservation);
                };
                if let Some(memo) = memo.as_deref_mut() {
                    memo.cell(payload, text, budget, cancelled)?;
                } else {
                    verify_inline(payload, text, budget, cancelled)?;
                }
            }
        }
    }
    // Complete declaration spans own every fixed byte; unassigned padding and
    // unused null-mask bits may not hide an extra caller-supplied payload.
    for (offset, byte) in actual
        .iter()
        .enumerate()
        .take(schema.layout.fixed_end)
        .skip(size_of::<u16>())
    {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, schema.columns().len() as u64)?;
        let assigned = schema.columns().iter().any(|field| {
            let start = size_of::<u16>() + field.field.offset;
            field.fixed() && (start..start + field.storage_length()).contains(&offset)
        });
        if !assigned && *byte != 0 {
            return Err(QueryCreationError::Preservation);
        }
    }
    for number in schema.layout.max_columns..(actual.len() - frame.mask_start) * MASK_BITS {
        if actual[frame.mask_start + number / MASK_BITS] & (1 << (number % MASK_BITS)) != 0 {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}

/// Source qualification requires uncompressed Short Text declarations. Check
/// exact preferred bytes independently, including the leading-marker escape.
fn verify_short_text(
    payload: &[u8],
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge(Resource::Steps, text.len() as u64)?;
    let escaped = text.starts_with('\u{feff}');
    let prefix = if escaped { SHORT_TEXT_ESCAPE.len() } else { 0 };
    let length = text
        .encode_utf16()
        .count()
        .checked_mul(size_of::<u16>())
        .and_then(|bytes| bytes.checked_add(prefix))
        .ok_or(InspectError::StructureLimit)?;
    if payload.len() != length || escaped && !payload.starts_with(&SHORT_TEXT_ESCAPE) {
        return Err(QueryCreationError::Preservation);
    }
    let (encoded_units, _) = payload[prefix..].as_chunks::<{ size_of::<u16>() }>();
    for (bytes, unit) in encoded_units.iter().zip(text.encode_utf16()) {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, size_of::<u16>() as u64)?;
        let encoded = unit.to_le_bytes();
        if *bytes != encoded || escaped && encoded[0] == 0 {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}

pub(super) fn capture(
    image: &NativeImage,
    number: u32,
    owner: u32,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Page, QueryCreationError> {
    Page::capture_retained(page(image, number)?, owner, budget, cancelled).map_err(Into::into)
}

fn page(image: &NativeImage, number: u32) -> Result<&[u8], QueryCreationError> {
    let start = usize::try_from(number)
        .ok()
        .and_then(|number| number.checked_mul(PAGE_BYTES))
        .ok_or(InspectError::StructureLimit)?;
    let end = start
        .checked_add(PAGE_BYTES)
        .ok_or(InspectError::StructureLimit)?;
    image
        .as_bytes()
        .get(start..end)
        .ok_or(QueryCreationError::Preservation)
}

pub(super) fn record<'a>(
    image: &'a NativeImage,
    number: u32,
    range: &Range<usize>,
) -> Result<&'a [u8], QueryCreationError> {
    page(image, number)?
        .get(range.start..range.end)
        .ok_or(QueryCreationError::Preservation)
}

pub(super) fn append_scope(offset: usize, before: &Page, after: &Page) -> bool {
    (2..4).contains(&offset)
        || (12..14).contains(&offset)
        || (slot_offset(before.count)..slot_offset(after.count)).contains(&offset)
        || (after.start..before.start).contains(&offset)
}

pub(super) struct StorageRow {
    pub parent: i32,
    pub native_id: i32,
    pub captured_at: LegacyDateTime,
}

pub(super) fn verify_storage_record(
    image: &NativeImage,
    schema: &TableSchema,
    actual: &[u8],
    row: StorageRow,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    verify_record(
        image,
        schema,
        actual,
        Expected::QueryStorage {
            parent: row.parent,
            native_id: row.native_id,
            captured_at: row.captured_at,
        },
        None,
        budget,
        cancelled,
    )
}

pub(in crate::table::mutation::query_creation) fn constant_at<'a>(
    declaration: &'a NativeConstantQueryDeclaration,
    native_id: i32,
    position: usize,
) -> Result<Expected<'a>, QueryCreationError> {
    let attribute = *ATTRIBUTES
        .get(position)
        .ok_or(QueryCreationError::Definition)?;
    Ok(Expected::ConstantFragment {
        native_id,
        definition: declaration,
        attribute,
    })
}
