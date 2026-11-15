//! Sealed existing indexed-system source; no retry of the creator certificate.
mod catalog;
mod objects;
mod permissions;
mod protected;
mod settings;

use super::{allocator, schema};
use crate::{
    FileFormat, InspectError, NativeImage, QueryCreationError, compare_general_text,
    format::{allocation, bytes::u32_at, layout::INDEX_COUNT_OFFSET, reader::Reader},
    header::check,
    inspect_table_schema,
    table::{
        indexes::mutation::insertion::query_storage::{Role, Storage as IndexStorage},
        mutation::{catalog_property::ledger, lval_ownership::Inventory, query_creation::append},
        table_append::{
            allocation::{Allocation, AllocationError},
            storage,
        },
    },
};
use std::cmp::Ordering;
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_model::ObjectKind;

pub(in crate::table::mutation::query_creation) struct Storage<'image> {
    image: &'image NativeImage,
    catalog: IndexStorage<'image>,
    queries: IndexStorage<'image>,
    physical: storage::Storage<'image>,
    parent: i32,
    catalog_page: u32,
    query_page: Option<u32>,
}

pub(in crate::table::mutation::query_creation) struct Source<'image> {
    storage: Storage<'image>,
    native_id: i32,
}

/// Metadata chooses this distinct source family before consuming qualification.
/// Failure after true is terminal; this is never a failed creator-source retry.
pub(in crate::table::mutation::query_creation) fn selected(
    image: &NativeImage,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, QueryCreationError> {
    check(budget, cancelled)?;
    match index_count(image, "MSysObjects", budget, cancelled)? {
        0 => Ok(false),
        2 => {
            if super::missing_queries(image, budget, cancelled)?
                || index_count(image, "MSysQueries", budget, cancelled)? != 1
            {
                return Err(QueryCreationError::Source);
            }
            Ok(true)
        }
        _ => Err(QueryCreationError::Source),
    }
}

fn index_count(
    image: &NativeImage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<u32, QueryCreationError> {
    check(budget, cancelled)?;
    let object = image
        .catalog()
        .catalog()
        .lookup(name, Some(ObjectKind::Table), None)
        .map_err(InspectError::from)?
        .ok_or(QueryCreationError::Source)?;
    budget.charge(Resource::Steps, image.catalog().origins().len() as u64)?;
    let origin = image
        .catalog()
        .origins()
        .iter()
        .find(|origin| origin.object_id() == object.id())
        .ok_or(QueryCreationError::Source)?;
    let definition = u32::try_from(origin.native_id()).map_err(|_| QueryCreationError::Source)?;
    let page = append::page(image.as_bytes(), definition)?;
    budget.charge(Resource::Steps, size_of::<u32>() as u64)?;
    u32_at(page, INDEX_COUNT_OFFSET).map_err(Into::into)
}

pub(in crate::table::mutation::query_creation) fn capture<'image>(
    image: &'image NativeImage,
    destination: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Source<'image>, QueryCreationError> {
    let storage = capture_after(image, budget, cancelled)?;
    let order = storage
        .catalog()
        .schema()
        .columns()
        .iter()
        .find(|column| column.name() == "Name")
        .and_then(|column| column.text_sort_order())
        .ok_or(QueryCreationError::Source)?;
    for (object, origin) in image
        .catalog()
        .catalog()
        .objects()
        .iter()
        .zip(image.catalog().origins())
    {
        check(budget, cancelled)?;
        if origin.parent_id() == storage.parent
            && compare_general_text(
                order,
                destination,
                object.name().as_str(),
                budget,
                cancelled,
            )? == Ordering::Equal
        {
            return Err(QueryCreationError::Definition);
        }
    }
    let native_id = allocator::next(allocator::greatest(image, budget, cancelled)?)?;
    Ok(Source { storage, native_id })
}

pub(in crate::table::mutation::query_creation) fn capture_after<'image>(
    image: &'image NativeImage,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Storage<'image>, QueryCreationError> {
    check(budget, cancelled)?;
    image.require_retained_capture()?;
    let header = image.catalog().header();
    if header.format() != FileFormat::Ace2016 || header.subversion() != 0 || header.encoded_pages()
    {
        return Err(QueryCreationError::Source);
    }
    let objects = objects::Objects::capture(image, budget, cancelled)?;
    let catalog = IndexStorage::capture(image, Role::Catalog, budget, cancelled)?;
    let queries = IndexStorage::capture(image, Role::Queries, budget, cancelled)?;
    let parent = objects.parent();
    schema::validate_indexed(image, &catalog, parent, budget, cancelled)?;
    schema::validate_indexed(image, &queries, parent, budget, cancelled)?;
    catalog::qualify(&objects, catalog.schema(), budget, cancelled)?;
    permissions::qualify(&objects, budget, cancelled)?;
    let relationships = inspect_table_schema(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        "MSysRelationships",
        budget,
        cancelled,
    )?;
    if relationships.declared_rows() != 0 {
        return Err(QueryCreationError::Source);
    }
    let mut relationship_input = image.reader();
    let mut relationship_reader = Reader {
        source: &mut relationship_input,
        header,
        budget,
        cancelled,
        reads: 0,
    };
    if !allocation::pages(&mut relationship_reader, relationships.layout.usage)?.is_empty() {
        return Err(QueryCreationError::Source);
    }
    super::fragments::qualify(image, queries.schema(), budget, cancelled)?;
    drop(
        ledger::capture_retained(image.as_bytes(), image.catalog(), budget, cancelled)
            .map_err(super::edit_error)?,
    );
    let physical = storage::capture_physical(image, catalog.schema(), budget, cancelled)
        .map_err(super::edit_error)?;
    protected::qualify(&objects, budget, cancelled)?;
    let catalog_page = super::direct_page(image, catalog.schema(), budget, cancelled)?;
    if physical.catalog.as_slice() != [catalog_page] {
        return Err(QueryCreationError::Source);
    }
    let mut input = image.reader();
    let mut reader = Reader {
        source: &mut input,
        header,
        budget,
        cancelled,
        reads: 0,
    };
    let data = allocation::pages(&mut reader, queries.schema().layout.usage)?;
    let query_page = match data.as_slice() {
        [] if queries.schema().declared_rows() == 0 => None,
        [_] => Some(super::direct_page(
            image,
            queries.schema(),
            reader.budget,
            cancelled,
        )?),
        _ => return Err(QueryCreationError::Source),
    };
    let inventory =
        Inventory::capture_retained(image, reader.budget, cancelled).map_err(super::edit_error)?;
    inventory
        .require_no_long_value_data_overlap(&physical.catalog, reader.budget, cancelled)
        .map_err(super::edit_error)?;
    if let Some(page) = query_page {
        inventory
            .require_no_long_value_data_overlap(&[page], reader.budget, cancelled)
            .map_err(super::edit_error)?;
    }
    Ok(Storage {
        image,
        catalog,
        queries,
        physical,
        parent,
        catalog_page,
        query_page,
    })
}

impl<'image> Source<'image> {
    pub(in crate::table::mutation::query_creation) fn storage(&self) -> &Storage<'image> {
        &self.storage
    }
    pub(in crate::table::mutation::query_creation) fn native_id(&self) -> i32 {
        self.native_id
    }
}

impl<'image> Storage<'image> {
    pub(in crate::table::mutation::query_creation) fn image(&self) -> &'image NativeImage {
        self.image
    }
    pub(in crate::table::mutation::query_creation) fn catalog(&self) -> &IndexStorage<'image> {
        &self.catalog
    }
    pub(in crate::table::mutation::query_creation) fn queries(&self) -> &IndexStorage<'image> {
        &self.queries
    }
    pub(in crate::table::mutation::query_creation) fn parent(&self) -> i32 {
        self.parent
    }
    pub(in crate::table::mutation::query_creation) fn catalog_page(&self) -> u32 {
        self.catalog_page
    }
    pub(in crate::table::mutation::query_creation) fn query_page(&self) -> Option<u32> {
        self.query_page
    }
    pub(in crate::table::mutation::query_creation) fn plan_allocation(
        &self,
        after_pages: u32,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Allocation<'image>, QueryCreationError> {
        self.physical
            .plan_allocation(after_pages, budget, cancelled)
            .map_err(allocation_error)
    }
}

pub(in crate::table::mutation::query_creation) fn allocation_error(
    error: AllocationError,
) -> QueryCreationError {
    match error {
        AllocationError::Inspect(error) => QueryCreationError::Inspect(error),
        _ => QueryCreationError::Source,
    }
}
