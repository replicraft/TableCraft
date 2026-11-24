//! Constant creation on the separately qualified indexed default ACCDB source.
mod data;
mod proof;

use super::{Built, append, record, source::template};
use crate::{
    InspectError, NativeImage, NativeImageSource, NativeQueryStorageChange,
    QueryCreationDefinition, QueryCreationError, TableSchema,
    format::{page::PAGE_BYTES, reader::Reader, row::reference},
    header::check,
    table::{
        indexes::{
            definition,
            mutation::insertion::{InsertRow, query_storage::Storage as IndexStorage},
        },
        record as native_record,
    },
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};

pub(super) fn build(
    image: &NativeImage,
    definition: &QueryCreationDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Built, QueryCreationError> {
    check(budget, cancelled)?;
    let source = template::capture(image, definition.name(), budget, cancelled)?;
    let storage = source.storage();
    let catalog = record::catalog(
        storage.catalog().schema(),
        record::CatalogQuery {
            parent: storage.parent(),
            native_id: source.native_id(),
            name: definition.name(),
            captured_at: definition.captured_at(),
            family: crate::queries::creation::kind::QueryFamily::Select,
        },
        budget,
        cancelled,
    )?;
    let fragments = record::constant::fragments(
        storage.queries().schema(),
        source.native_id(),
        definition.declaration(),
        budget,
        cancelled,
    )?;
    let placement = data::Placement::capture(storage, budget, cancelled)?;
    let length = usize::try_from(placement.after_pages())
        .ok()
        .and_then(|pages| pages.checked_mul(PAGE_BYTES))
        .ok_or(InspectError::StructureLimit)?;
    budget.charge_allocation(length as u64, 1)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| InspectError::Allocation)?;
    for chunk in image.as_bytes().chunks(PAGE_BYTES) {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, chunk.len() as u64)?;
        bytes.extend_from_slice(chunk);
    }
    budget.charge(Resource::Steps, (length - bytes.len()) as u64)?;
    bytes.resize(length, 0);
    placement.prepare(&mut bytes, budget, cancelled)?;
    let old_catalog = super::proof::capture(
        image,
        storage.catalog_page(),
        storage.catalog().schema().definition_page(),
        budget,
        cancelled,
    )?;
    let old_queries = storage
        .query_page()
        .map(|page| {
            super::proof::capture(
                image,
                page,
                storage.queries().schema().definition_page(),
                budget,
                cancelled,
            )
        })
        .transpose()?;
    append::append(
        &mut bytes,
        storage.catalog().schema(),
        storage.catalog_page(),
        std::iter::once(catalog.as_slice()),
        budget,
        cancelled,
    )?;
    append::append(
        &mut bytes,
        storage.queries().schema(),
        placement.query_page(),
        fragments.iter().map(Vec::as_slice),
        budget,
        cancelled,
    )?;

    // Native record decoding creates the independent stored-row value owner
    // consumed by the existing key service; it does not copy declaration text
    // into synthetic scalar placeholders or infer keys from requested SQL.
    let catalog_values = values(
        image,
        storage.catalog().schema(),
        &catalog,
        budget,
        cancelled,
    )?;
    let catalog_slot = u8::try_from(old_catalog.count).map_err(|_| QueryCreationError::Source)?;
    let catalog_rows = [InsertRow {
        reference: reference(storage.catalog_page(), catalog_slot),
        values: &catalog_values,
    }];
    apply_indexes(
        storage.catalog(),
        &catalog_rows,
        &mut bytes,
        budget,
        cancelled,
    )?;
    budget.charge_allocation(fragments.len() as u64, size_of::<Vec<Value>>() as u64)?;
    let mut fragment_values = Vec::new();
    fragment_values
        .try_reserve_exact(fragments.len())
        .map_err(|_| InspectError::Allocation)?;
    for row in &fragments {
        fragment_values.push(values(
            image,
            storage.queries().schema(),
            row,
            budget,
            cancelled,
        )?);
    }
    budget.charge_allocation(
        fragment_values.len() as u64,
        size_of::<InsertRow<'_>>() as u64,
    )?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(fragment_values.len())
        .map_err(|_| InspectError::Allocation)?;
    let first_slot = old_queries.as_ref().map_or(0, |page| page.count);
    for (ordinal, values) in fragment_values.iter().enumerate() {
        check(budget, cancelled)?;
        let slot = first_slot
            .checked_add(ordinal)
            .and_then(|slot| u8::try_from(slot).ok())
            .ok_or(QueryCreationError::Source)?;
        rows.push(InsertRow {
            reference: reference(placement.query_page(), slot),
            values,
        });
    }
    apply_indexes(storage.queries(), &rows, &mut bytes, budget, cancelled)?;
    drop(rows);
    drop(fragment_values);
    drop(catalog_values);
    drop(fragments);
    drop(catalog);
    let after = NativeImage::capture_shared_retained(
        NativeImageSource::from_vec(bytes, budget, cancelled)?,
        image.catalog().catalog().scope(),
        budget,
        cancelled,
    )?;
    proof::verify(image, &after, definition, budget, cancelled)?;
    Ok(Built {
        after,
        native_id: source.native_id(),
        storage_change: NativeQueryStorageChange::Existing,
    })
}

fn values(
    image: &NativeImage,
    schema: &TableSchema,
    row: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<Value>, QueryCreationError> {
    let mut input = image.reader();
    let mut reader = Reader {
        source: &mut input,
        header: image.catalog().header(),
        budget,
        cancelled,
        reads: 0,
    };
    native_record::decode(row, schema, &mut reader).map_err(Into::into)
}

fn apply_indexes(
    storage: &IndexStorage<'_>,
    rows: &[InsertRow<'_>],
    bytes: &mut [u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let plans = storage
        .prepare(rows, budget, cancelled)
        .map_err(super::source::edit_error)?;
    let image = storage.image();
    let mut input = image.reader();
    let mut reader = Reader {
        source: &mut input,
        header: image.catalog().header(),
        budget,
        cancelled,
        reads: 0,
    };
    for plan in plans {
        reader.tick()?;
        let physical = plan.physical();
        let distinct_added = plan.distinct_added();
        for patch in plan.patches {
            reader.tick()?;
            reader.work(patch.before.len().max(patch.after.len()))?;
            let end = patch
                .offset
                .checked_add(patch.before.len())
                .ok_or(QueryCreationError::Preservation)?;
            let target = bytes
                .get_mut(patch.offset..end)
                .ok_or(QueryCreationError::Preservation)?;
            if target != patch.before.as_slice() || target.len() != patch.after.len() {
                return Err(QueryCreationError::Preservation);
            }
            target.copy_from_slice(&patch.after);
        }
        let counter = definition::counters::read_counter(&mut reader, storage.schema(), physical)?;
        let added = u32::try_from(distinct_added).map_err(|_| QueryCreationError::Source)?;
        let value = counter
            .value()
            .checked_add(added)
            .ok_or(QueryCreationError::Source)?;
        let range = counter.byte_range();
        reader.work(range.len())?;
        bytes
            .get_mut(range)
            .ok_or(QueryCreationError::Preservation)?
            .copy_from_slice(&value.to_le_bytes());
    }
    Ok(())
}
