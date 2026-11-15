//! Complete readonly attachment/resource index proof, never a scalar write profile.
use super::{
    Int64IndexSelection, NativeIndex,
    encoded_tuple::{EncodedTupleProfile, MAX_ENTRY_BYTES},
    key::{KeyProfile, KeyWork, SingleKey},
    profile::{Coverage, KeyType},
    walk::Walker,
};
use crate::{
    InspectError, NativeImage, NativeRowReference, TableSchema, TableSnapshotLimits,
    format::{allocation, reader::Reader},
    header::check,
    inspect_table_indexes,
    table::{complex, complex::attachments::protection::Protection, page, snapshot},
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};
use tablecraft_schema::{Column, ScalarType};

/// This real source reader resolves the mapping and carriers itself. No caller
/// supplies keys, forged projected fields, table checks or index authority.
pub(in crate::table) fn resource_attachments(
    image: &NativeImage,
    table: &str,
    column: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Protection, InspectError> {
    let scope = image.catalog().catalog().scope();
    let links = Protection::capture(image, table, column, budget, cancelled)?;
    let parent = links.schema().owner();
    let complex_position = parent
        .columns()
        .iter()
        .position(|field| field.number() == links.column().number())
        .ok_or(InspectError::Malformed)?;
    if links.schema().columns().len() != 1
        || !complex::supported_key(&parent.columns()[complex_position])
    {
        return Err(InspectError::Unsupported);
    }
    budget.charge_allocation(parent.columns().len() as u64, size_of::<Column>() as u64)?;
    let mut columns = Vec::new();
    columns
        .try_reserve_exact(parent.columns().len())
        .map_err(|_| InspectError::Allocation)?;
    for (position, field) in parent.columns().iter().enumerate() {
        check(budget, cancelled)?;
        let kind = if position == complex_position {
            // Only this already-resolved complex parent-key owner selects its
            // actual stored Int32 key carrier. No ordinary scalar metadata changes.
            ScalarType::Int32
        } else {
            field.scalar_type().ok_or(InspectError::Unsupported)?
        };
        columns.push(snapshot::projected_column(field, kind, budget)?);
    }
    let parent_rows = page::read_records_batched(
        &mut image.reader(),
        parent,
        &columns,
        None,
        TableSnapshotLimits::default(),
        budget,
        cancelled,
    )?;
    if parent_rows.len() != links.parents().len() {
        return Err(InspectError::Malformed);
    }
    for ((reference, values), linked) in parent_rows.iter().zip(links.parents()) {
        check(budget, cancelled)?;
        let actual = match values.get(complex_position) {
            Some(Value::Null) => None,
            Some(Value::Int32(value)) => Some(*value),
            _ => return Err(InspectError::Malformed),
        };
        if *reference != linked.row_reference() || actual != linked.key() {
            return Err(InspectError::Malformed);
        }
    }
    let parent_indexes =
        inspect_table_indexes(&mut image.reader(), scope, table, budget, cancelled)?;
    if !parent_indexes.schema().same_definition(parent) {
        return Err(InspectError::Malformed);
    }
    physical_coverage(parent, parent_indexes.indexes(), budget, cancelled)?;
    for index in parent_indexes.indexes() {
        check(budget, cancelled)?;
        Coverage::CompleteTable.qualify(index)?;
        let [key] = index.columns() else {
            return Err(InspectError::Unsupported);
        };
        let position = parent
            .columns()
            .iter()
            .position(|field| field.number() == key.number())
            .ok_or(InspectError::Malformed)?;
        let kind = if position == complex_position {
            KeyType::Int32
        } else {
            KeyType::from_column(&parent.columns()[position])?
        };
        let profile = SingleKey {
            column: position,
            key_type: kind,
            descending: key.descending(),
            selection: Int64IndexSelection::All,
        };
        membership(
            image,
            parent,
            index,
            &parent_rows,
            profile,
            budget,
            cancelled,
        )?;
    }

    // The actual owner selected the union of index members +FK/id only. Its
    // independent ROW directory remains aligned with this explicit projection;
    // no FileData/Memo payload or fabricated filler value is materialized.
    let flat = links.column().flat_table();
    let children = links.children();
    physical_coverage(flat, links.indexes(), budget, cancelled)?;
    for index in links.indexes() {
        check(budget, cancelled)?;
        Coverage::CompleteTable.qualify(index)?;
        if let [key] = index.columns() {
            let position = flat
                .columns()
                .iter()
                .position(|field| field.number() == key.number())
                .ok_or(InspectError::Malformed)?;
            if links.kind(position)? != ScalarType::Int32 {
                return Err(InspectError::Unsupported);
            }
            budget.charge(Resource::Steps, links.positions().len() as u64)?;
            let projected = links
                .positions()
                .iter()
                .position(|&native| native == position)
                .ok_or(InspectError::Malformed)?;
            let profile = SingleKey {
                column: projected,
                key_type: KeyType::Int32,
                descending: key.descending(),
                selection: Int64IndexSelection::All,
            };
            membership(image, flat, index, children, profile, budget, cancelled)?;
        } else {
            let profile = EncodedTupleProfile::for_attachment(index, &links, budget, cancelled)?;
            membership(image, flat, index, children, profile, budget, cancelled)?;
        }
    }
    Ok(links)
}

// Index inspection validates each alias target but intentionally permits native
// physical storage without an alias. This complete protection profile cannot
// prove that storage's key/constraint language, so it must remain refused.
fn physical_coverage(
    schema: &TableSchema,
    indexes: &[NativeIndex],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), InspectError> {
    for physical in 0..schema.layout.physical_indexes {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, indexes.len() as u64)?;
        if !indexes
            .iter()
            .any(|index| index.data_number() as usize == physical)
        {
            return Err(InspectError::Unsupported);
        }
    }
    Ok(())
}

fn membership<P: KeyProfile>(
    image: &NativeImage,
    schema: &TableSchema,
    index: &NativeIndex,
    rows: &[(NativeRowReference, Vec<Value>)],
    profile: P,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), InspectError> {
    if rows.len() != schema.declared_rows() as usize {
        return Err(InspectError::Malformed);
    }
    for pair in rows.windows(2) {
        check(budget, cancelled)?;
        if pair[0].0 >= pair[1].0 {
            return Err(InspectError::Malformed);
        }
    }
    let mut input = image.reader();
    let mut reader = Reader {
        source: &mut input,
        header: image.catalog().header(),
        budget,
        cancelled,
        reads: 0,
    };
    let owned = allocation::pages(&mut reader, index.usage)?;
    for pair in owned.windows(2) {
        reader.tick()?;
        if pair[0] >= pair[1] {
            return Err(InspectError::Malformed);
        }
    }
    let mut walker = Walker::<_, _, MAX_ENTRY_BYTES> {
        reader: &mut reader,
        owner: schema.definition_page(),
        owned: &owned,
        profile: &profile,
        visited: Vec::new(),
        entries: Vec::new(),
        maximum_rows: rows.len(),
        previous_leaf: 0,
        next_leaf: 0,
        gap: false,
    };
    walker.visit(index.root)?;
    let entries = walker.finish_complete()?;
    if entries.len() != rows.len() {
        return Err(InspectError::Malformed);
    }
    let constraints = index.constraints().ok_or(InspectError::Unsupported)?;
    let mut previous = None;
    for entry in entries {
        reader.tick()?;
        let levels = rows.len().checked_ilog2().unwrap_or(0) as usize + 1;
        reader.work(levels)?;
        let position = rows
            .binary_search_by_key(&NativeRowReference::from_packed(entry.row), |row| row.0)
            .map_err(|_| InspectError::Malformed)?;
        let key = profile.row_key(
            &rows[position].1,
            &mut KeyWork {
                budget: reader.budget,
                cancelled,
            },
        )?;
        reader.work(profile.max_key_bytes())?;
        if key != entry.key {
            return Err(InspectError::Malformed);
        }
        let (all_null, any_null) = profile.constraint_nulls(&key)?;
        if constraints.unique() && !profile.unique_key_is_exact(&key) {
            return Err(InspectError::Unsupported);
        }
        // The constraint owner may compare this complete key with the prior
        // key independently of the stored-vs-record comparison above.
        reader.work(profile.max_key_bytes())?;
        constraints.check_tuple(&mut previous, (!all_null).then_some(key), any_null)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
