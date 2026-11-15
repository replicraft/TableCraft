pub(in crate::table) mod counters;
pub use counters::IndexHistoricalCounter;
pub(super) use counters::read_counter;

use super::super::schema::TableSchema;
use super::{IndexColumn, NativeIndex};
use crate::{
    InspectError,
    format::{
        bytes::{u16_at, u32_at},
        definition,
        layout::{INDEX_KEY_COLUMNS, Layout},
        reader::Reader,
        text,
    },
};
use arrayvec::ArrayVec;
use tablecraft_schema::SchemaName;

// Jet 4 / initial ACE definition facts: pinned references in docs/access/indexes/NATIVE_INDEXES.md.
pub(in crate::table) const PHYSICAL_BYTES: usize = 52;
pub(in crate::table) const LOGICAL_BYTES: usize = 28;
pub(in crate::table) const KEY_START: usize = 4;
pub(in crate::table) const KEY_BYTES: usize = 3;
pub(in crate::table) const UNUSED_COLUMN: u16 = u16::MAX;
pub(in crate::table) const ASCENDING: u8 = 1;
pub(in crate::table) const USAGE_OFFSET: usize = 34;
pub(in crate::table) const ROOT_OFFSET: usize = 38;
pub(in crate::table) const FLAGS_OFFSET: usize = 46;
pub(in crate::table) const NUMBER_OFFSET: usize = 4;
pub(in crate::table) const DATA_NUMBER_OFFSET: usize = 8;
pub(in crate::table) const TYPE_OFFSET: usize = 23;

pub(in crate::table) struct Definitions {
    pub indexes: Vec<NativeIndex>,
    pub tail: usize,
}

pub(super) fn read<R: crate::NativeReadSource>(
    reader: &mut Reader<'_, R>,
    schema: &TableSchema,
) -> Result<Vec<NativeIndex>, InspectError> {
    Ok(read_with_tail(reader, schema)?.indexes)
}

pub(in crate::table) fn read_with_tail<R: crate::NativeReadSource>(
    reader: &mut Reader<'_, R>,
    schema: &TableSchema,
) -> Result<Definitions, InspectError> {
    let page = definition::read(reader, schema.definition)?;
    let layout = &schema.layout;
    let logical_start = layout.index_start + layout.physical_indexes * PHYSICAL_BYTES;
    let names_start = logical_start + layout.logical_indexes * LOGICAL_BYTES;
    if names_start > page.len() {
        return Err(InspectError::Unsupported);
    }
    reader.budget.charge_allocation(
        layout.logical_indexes as u64,
        size_of::<NativeIndex>() as u64,
    )?;
    let mut indexes: Vec<NativeIndex> = Vec::new();
    indexes
        .try_reserve_exact(layout.logical_indexes)
        .map_err(|_| InspectError::Allocation)?;
    let mut position = names_start;
    for i in 0..layout.logical_indexes {
        reader.tick()?;
        let logical =
            &page[logical_start + i * LOGICAL_BYTES..logical_start + (i + 1) * LOGICAL_BYTES];
        let name = read_name(reader, &page, &mut position)?;
        let number = u32_at(logical, NUMBER_OFFSET)?;
        let data_number = u32_at(logical, DATA_NUMBER_OFFSET)?;
        if indexes
            .iter()
            .any(|x| x.number == number || x.name.as_str().eq_ignore_ascii_case(name.as_str()))
            || data_number as usize >= layout.physical_indexes
        {
            return Err(InspectError::Malformed);
        }
        let start = layout.index_start + data_number as usize * PHYSICAL_BYTES;
        let physical = &page[start..start + PHYSICAL_BYTES];
        // Inline key storage is already included in the NativeIndex vector's
        // allocation charge above. Each physical definition has ten key slots.
        let mut columns = ArrayVec::<IndexColumn, INDEX_KEY_COLUMNS>::new();
        let mut unused = false;
        for key in 0..INDEX_KEY_COLUMNS {
            let at = KEY_START + key * KEY_BYTES;
            let column = u16_at(physical, at)?;
            if column == UNUSED_COLUMN {
                unused = true;
                continue;
            }
            let number = usize::from(column);
            if unused || physical[at + size_of::<u16>()] & !ASCENDING != 0 {
                return Err(InspectError::Unsupported);
            }
            if !schema.columns.iter().any(|c| c.field.number == number)
                || columns.iter().any(|c: &IndexColumn| c.number == number)
            {
                return Err(InspectError::Malformed);
            }
            columns
                .try_push(IndexColumn {
                    number,
                    descending: physical[at + size_of::<u16>()] & ASCENDING == 0,
                })
                .map_err(|_| InspectError::Unsupported)?;
        }
        if columns.is_empty() {
            return Err(InspectError::Unsupported);
        }
        let root = u32_at(physical, ROOT_OFFSET)?;
        if root == 0 || root >= reader.header.page_count() {
            return Err(InspectError::Malformed);
        }
        indexes.push(NativeIndex {
            name,
            number,
            data_number,
            root,
            usage: u32_at(physical, USAGE_OFFSET)?,
            kind: logical[TYPE_OFFSET],
            flags: physical[FLAGS_OFFSET],
            backing_primary: false,
            columns,
            reference: super::reference::read(logical, logical[TYPE_OFFSET])?,
            foreign_checked: false,
        });
    }
    // Primary semantics belong to the backing data even if another logical
    // index sharing it omits UNIQUE/REQUIRED in the physical flags.
    let mut primary_data = None;
    for index in &indexes {
        reader.tick()?;
        if index.kind == super::constraints::PRIMARY_INDEX
            && primary_data.replace(index.data_number).is_some()
        {
            return Err(InspectError::Malformed);
        }
    }
    for index in &mut indexes {
        reader.tick()?;
        index.backing_primary = primary_data == Some(index.data_number);
    }
    Ok(Definitions {
        indexes,
        tail: position,
    })
}

/// Read authoritative owned-map references in physical data-number order.
/// This does not qualify key semantics or require a logical alias; callers may
/// use it only for source ownership exclusion, never to invent maintenance.
pub(in crate::table) fn physical_owned_maps<R: crate::NativeReadSource>(
    reader: &mut Reader<'_, R>,
    definition: u32,
    layout: &Layout,
) -> Result<Vec<u32>, InspectError> {
    if layout.physical_indexes == 0 {
        return Ok(Vec::new());
    }

    let bytes = definition::read(reader, definition)?;
    let width = layout
        .physical_indexes
        .checked_mul(PHYSICAL_BYTES)
        .ok_or(InspectError::StructureLimit)?;
    let end = layout
        .index_start
        .checked_add(width)
        .ok_or(InspectError::StructureLimit)?;
    let records = bytes
        .get(layout.index_start..end)
        .ok_or(InspectError::Truncated)?;

    reader
        .budget
        .charge_allocation(layout.physical_indexes as u64, size_of::<u32>() as u64)?;
    let mut maps = Vec::new();
    maps.try_reserve_exact(layout.physical_indexes)
        .map_err(|_| InspectError::Allocation)?;

    for record in records.as_chunks::<PHYSICAL_BYTES>().0 {
        reader.tick()?;
        maps.push(u32_at(record, USAGE_OFFSET)?);
    }

    Ok(maps)
}

/// Physical storage metadata for retained definitions with no live catalog object.
/// This does not fabricate object identity or qualify any index for modification.
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub(in crate::table) struct PhysicalStorage {
    pub maps: Vec<u32>,
    pub roots: Vec<u32>,
    pub tail: usize,
}

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub(in crate::table) fn physical_storage<R: crate::NativeReadSource>(
    reader: &mut Reader<'_, R>,
    definition: u32,
    layout: &Layout,
) -> Result<PhysicalStorage, InspectError> {
    let maps = physical_owned_maps(reader, definition, layout)?;
    let bytes = definition::read(reader, definition)?;
    let logical_start = layout
        .index_start
        .checked_add(
            layout
                .physical_indexes
                .checked_mul(PHYSICAL_BYTES)
                .ok_or(InspectError::StructureLimit)?,
        )
        .ok_or(InspectError::StructureLimit)?;
    let mut position = logical_start
        .checked_add(
            layout
                .logical_indexes
                .checked_mul(LOGICAL_BYTES)
                .ok_or(InspectError::StructureLimit)?,
        )
        .ok_or(InspectError::StructureLimit)?;
    if position > bytes.len() {
        return Err(InspectError::Truncated);
    }
    for _ in 0..layout.logical_indexes {
        reader.tick()?;
        read_name(reader, &bytes, &mut position)?;
    }
    reader
        .budget
        .charge_allocation(layout.physical_indexes as u64, size_of::<u32>() as u64)?;
    let mut roots = Vec::new();
    roots
        .try_reserve_exact(layout.physical_indexes)
        .map_err(|_| InspectError::Allocation)?;
    for physical in 0..layout.physical_indexes {
        reader.tick()?;
        let at = layout.index_start + physical * PHYSICAL_BYTES;
        let root = u32_at(&bytes, at + ROOT_OFFSET)?;
        if root == 0 || root >= reader.header.page_count() {
            return Err(InspectError::Malformed);
        }
        roots.push(root);
    }
    Ok(PhysicalStorage {
        maps,
        roots,
        tail: position,
    })
}

fn read_name<R: crate::NativeReadSource>(
    reader: &mut Reader<'_, R>,
    bytes: &[u8],
    position: &mut usize,
) -> Result<SchemaName, InspectError> {
    let length = usize::from(u16_at(bytes, *position)?);
    *position = position
        .checked_add(size_of::<u16>())
        .ok_or(InspectError::StructureLimit)?;
    let end = position
        .checked_add(length)
        .ok_or(InspectError::StructureLimit)?;
    let encoded = bytes.get(*position..end).ok_or(InspectError::Truncated)?;
    *position = end;
    Ok(SchemaName::new(text::decode(
        encoded,
        false,
        reader.budget,
    )?)?)
}
