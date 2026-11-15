//! Actual existing Type-5/local-SELECT target and fixed catalog modification span.
use super::super::{local_source, source::CheckedStorage};
use crate::{
    NativeImage, QueryAttribute, QueryCreationError, TableSchema,
    format::{
        data_type::DATE_TIME_BYTES,
        row::{COLUMN_COUNT_BYTES, MASK_BITS},
    },
    header::check,
    queries::select_flags::{DISTINCT, DISTINCT_ROW, PERCENT, TOP},
    read_saved_query_definition,
    table::record_layout,
};
use std::ops::Range;
use tablecraft_core::limits::{Resource, ResourceBudget};

const FRAGMENT_ROLE_SLOTS: usize = QueryAttribute::OrderBy.code() as usize + 1;
const QUERY_TYPE: i16 = 5;
const SELECT_TYPE: i16 = 1;
const STAR: i16 = 1;
const SUPPORTED_FLAGS: i16 = STAR | DISTINCT | DISTINCT_ROW | TOP | PERCENT;

pub(super) struct Target {
    pub native_id: i32,
    pub catalog_slot: usize,
    pub fragments: usize,
}

pub(super) fn capture(
    image: &NativeImage,
    storage: &CheckedStorage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Target, QueryCreationError> {
    let saved = read_saved_query_definition(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        name,
        budget,
        cancelled,
    )?;
    let origin = saved.origin();
    budget.charge(
        Resource::Steps,
        saved.object().name().as_str().len().max(name.len()) as u64,
    )?;
    if origin.type_code() != QUERY_TYPE
        || origin.flags() != 0
        || origin.is_system()
        || origin.parent_id() != storage.parent
        || origin.page() != storage.catalog_page
    {
        return Err(QueryCreationError::Source);
    }
    let mut kinds = [0_usize; FRAGMENT_ROLE_SLOTS];
    let mut start = 0;
    let mut end = 0;
    let mut table = None;
    let mut columns = 0;
    for row in saved.rows() {
        check(budget, cancelled)?;
        match row.attribute() {
            Some(QueryAttribute::Start) => start += 1,
            Some(QueryAttribute::End) => end += 1,
            Some(
                attribute @ (QueryAttribute::Type
                | QueryAttribute::Parameter
                | QueryAttribute::Flags
                | QueryAttribute::Table
                | QueryAttribute::Column
                | QueryAttribute::Where
                | QueryAttribute::GroupBy
                | QueryAttribute::Having
                | QueryAttribute::OrderBy),
            ) => {
                kinds[usize::from(attribute.code())] += 1;
                match attribute {
                    QueryAttribute::Type if row.flag() != Some(SELECT_TYPE) => {
                        return Err(QueryCreationError::Source);
                    }
                    QueryAttribute::Flags
                        if row.flag().is_none_or(|flags| flags & !SUPPORTED_FLAGS != 0) =>
                    {
                        return Err(QueryCreationError::Source);
                    }
                    QueryAttribute::Table => {
                        if row.expression().is_some()
                            || row.flag().is_some()
                            || row.extra().is_some()
                        {
                            return Err(QueryCreationError::Source);
                        }
                        table = row.name1();
                    }
                    QueryAttribute::Column => columns += 1,
                    _ => {}
                }
            }
            _ => return Err(QueryCreationError::Source),
        }
    }
    if start != 1
        || end != 1
        || kinds[usize::from(QueryAttribute::Type.code())] != 1
        || kinds[usize::from(QueryAttribute::Flags.code())] != 1
        || kinds[usize::from(QueryAttribute::Table.code())] != 1
        || columns == 0
        || kinds[usize::from(QueryAttribute::Where.code())] > 1
        || kinds[usize::from(QueryAttribute::Having.code())] > 1
    {
        return Err(QueryCreationError::Source);
    }
    // Old expression leaves are inert too. Observe the real one-table source;
    // do not infer field binding or reject unrelated preserved source columns.
    drop(local_source::capture(
        image,
        table.ok_or(QueryCreationError::Source)?,
        local_source::ProjectionPolicy::StoredMetadata,
        std::iter::empty(),
        budget,
        cancelled,
    )?);
    Ok(Target {
        native_id: origin.native_id(),
        catalog_slot: usize::from(origin.slot()),
        fragments: saved.rows().len(),
    })
}

pub(super) fn object_id(schema: &TableSchema, row: &[u8]) -> Result<i32, QueryCreationError> {
    let field = schema
        .columns()
        .iter()
        .find(|column| column.name() == "ObjectId")
        .ok_or(QueryCreationError::Source)?;
    let start = COLUMN_COUNT_BYTES + field.field.offset;
    let bytes = row
        .get(start..start + size_of::<i32>())
        .ok_or(QueryCreationError::Source)?;
    Ok(i32::from_le_bytes(
        bytes.try_into().map_err(|_| QueryCreationError::Source)?,
    ))
}

pub(super) fn update_span(
    schema: &TableSchema,
    row: &[u8],
    budget: &mut ResourceBudget,
) -> Result<(Range<usize>, usize, u8), QueryCreationError> {
    let frame = record_layout::parse(row, schema, budget)?;
    let field = schema
        .columns()
        .iter()
        .find(|column| column.name() == "DateUpdate")
        .ok_or(QueryCreationError::Source)?;
    let start = COLUMN_COUNT_BYTES + field.field.offset;
    let end = start
        .checked_add(DATE_TIME_BYTES)
        .ok_or(QueryCreationError::Source)?;
    let mask = frame.mask_start + field.number() / MASK_BITS;
    if end > frame.data_end || row.get(mask).is_none() {
        return Err(QueryCreationError::Source);
    }
    Ok((start..end, mask, 1 << (field.number() % MASK_BITS)))
}
