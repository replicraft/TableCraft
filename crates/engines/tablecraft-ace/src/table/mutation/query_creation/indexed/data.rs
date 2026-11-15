//! Source-bound placement of the first DATA page for existing query storage.
use super::super::{append, source::template};
use crate::{
    CreateDatabaseError, NativeImage, QueryCreationError,
    creation::record::DataPage,
    format::{
        allocation::{MapCell, MapRole, RepresentedMap},
        bytes::u32_at,
        layout::TABLE_FREE_MAP_OFFSET,
        reader::Reader,
    },
    header::check,
    table::table_append::allocation::Allocation,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(super) struct Placement<'image> {
    query_page: u32,
    definition_page: u32,
    after_pages: u32,
    allocation: Allocation<'image>,
    maps: Option<[MapCell; 2]>,
}

impl<'image> Placement<'image> {
    pub(super) fn capture(
        storage: &template::Storage<'image>,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, QueryCreationError> {
        let image = storage.image();
        let before_pages = image.catalog().header().page_count();
        let (query_page, after_pages, maps) = match storage.query_page() {
            Some(page) => (page, before_pages, None),
            None => {
                let after_pages = before_pages
                    .checked_add(1)
                    .ok_or(QueryCreationError::Source)?;
                let maps = cells(image, storage, before_pages, budget, cancelled)?;
                (before_pages, after_pages, Some(maps))
            }
        };
        let allocation = storage.plan_allocation(after_pages, budget, cancelled)?;
        Ok(Self {
            query_page,
            definition_page: storage.queries().schema().definition_page(),
            after_pages,
            allocation,
            maps,
        })
    }

    pub(super) fn query_page(&self) -> u32 {
        self.query_page
    }

    pub(super) fn after_pages(&self) -> u32 {
        self.after_pages
    }

    pub(super) fn prepare(
        &self,
        bytes: &mut [u8],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), QueryCreationError> {
        self.allocation
            .apply(bytes, budget, cancelled)
            .map_err(template::allocation_error)?;
        if let Some(maps) = &self.maps {
            for cell in maps {
                check(budget, cancelled)?;
                budget.charge(Resource::Steps, 1)?;
                let byte = bytes
                    .get_mut(cell.offset)
                    .ok_or(QueryCreationError::Preservation)?;
                if *byte != cell.before {
                    return Err(QueryCreationError::Preservation);
                }
                *byte |= cell.mask;
            }
            DataPage::new(
                append::page_mut(bytes, self.query_page)?,
                self.definition_page as usize,
            )
            .and_then(DataPage::finish)
            .map_err(|error| match error {
                CreateDatabaseError::Inspect(error) => QueryCreationError::Inspect(error),
                _ => QueryCreationError::Source,
            })?;
        }
        Ok(())
    }
}

fn cells(
    image: &NativeImage,
    storage: &template::Storage<'_>,
    page: u32,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<[MapCell; 2], QueryCreationError> {
    let schema = storage.queries().schema();
    let definition = append::page(image.as_bytes(), schema.definition_page())?;
    let free = u32_at(definition, TABLE_FREE_MAP_OFFSET)?;
    if free == schema.layout.usage {
        return Err(QueryCreationError::Source);
    }
    let mut input = image.reader();
    let mut reader = Reader {
        source: &mut input,
        header: image.catalog().header(),
        budget,
        cancelled,
        reads: 0,
    };
    let owned = RepresentedMap::read(&mut reader, schema.layout.usage, MapRole::Owned)?;
    let candidate = RepresentedMap::read(&mut reader, free, MapRole::TableFreeSpace)?;
    let owned = owned.future_cell(&mut reader, page)?;
    let candidate = candidate.future_cell(&mut reader, page)?;
    if owned.before & owned.mask != 0
        || candidate.before & candidate.mask != 0
        || owned.offset == candidate.offset
    {
        return Err(QueryCreationError::Source);
    }
    Ok([owned, candidate])
}
