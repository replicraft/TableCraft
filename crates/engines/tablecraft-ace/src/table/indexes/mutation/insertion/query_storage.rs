//! Exact system-key maintenance; source programs and complete-image proof are separate.
use super::{IndexInsertion, InsertRow, NumericKey, preparation};
use crate::{
    EditError, IndexCheck, IndexCheckStatus, InspectError, NativeImage, NativeIndex,
    NativeTableStorage, TableCheck, TableSchema, WriteBlocker,
    format::page::PAGE_BYTES,
    header::check,
    table::indexes::{
        check::check_table_retained,
        encoded_tuple::{self, EncodedTupleProfile},
        header::IndexHeader,
        mutation::{profile::SingleProfile, retained::Preserved},
        page::LEAF,
        profile::Coverage,
    },
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::ScalarType;

const INDEX_FLAGS: u8 = 0x81;
const SECONDARY: u8 = 0;
const PRIMARY: u8 = 1;
const NUMERIC_ENTRY_BYTES: usize = size_of::<u8>() + size_of::<i32>() + 2 * size_of::<u32>();
const SYSTEM_OBJECT_FLAGS: u32 = 0x8000_0002;
const TABLE_TYPE: i16 = 1;

#[derive(Clone, Copy)]
pub(in crate::table) enum Role {
    Catalog,
    Queries,
}

impl Role {
    fn name(self) -> &'static str {
        match self {
            Self::Catalog => "MSysObjects",
            Self::Queries => "MSysQueries",
        }
    }

    fn count(self) -> usize {
        match self {
            Self::Catalog => 2,
            Self::Queries => 1,
        }
    }
}

/// This keeps the actual image borrowed for every later key preparation. No
/// caller can assemble checked table facts or substitute another source image.
pub(in crate::table) struct Storage<'image> {
    image: &'image NativeImage,
    checked: TableCheck,
    role: Role,
}

impl<'image> Storage<'image> {
    pub(in crate::table) fn capture(
        image: &'image NativeImage,
        role: Role,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, EditError> {
        check(budget, cancelled)?;
        image.require_retained_capture()?;
        let checked = check_table_retained(
            &mut image.reader(),
            image.catalog().catalog().scope(),
            role.name(),
            budget,
            cancelled,
        )?;
        let schema = checked.schema();
        budget
            .charge(Resource::Steps, image.catalog().origins().len() as u64)
            .map_err(InspectError::from)?;
        let origin = image
            .catalog()
            .origins()
            .iter()
            .find(|origin| origin.object_id() == schema.object_id())
            .ok_or(EditError::Preservation)?;
        if !origin.is_system()
            || origin.type_code() != TABLE_TYPE
            || origin.table_storage() != Some(NativeTableStorage::Local)
            || origin.flags() & !SYSTEM_OBJECT_FLAGS != 0
            || schema.layout.physical_indexes != role.count()
            || schema.layout.logical_indexes != role.count()
            || checked.indexes().len() != role.count()
        {
            return Err(refused());
        }
        let mut numeric = false;
        let mut variable = false;
        for entry in checked.indexes() {
            check(budget, cancelled)?;
            let index = entry.index();
            if entry.status() != IndexCheckStatus::Checked || index.flags() != INDEX_FLAGS {
                return Err(refused());
            }
            let shape = shape(role, index)?;
            match shape {
                Shape::Id if !numeric => numeric = true,
                Shape::Tuple if !variable => variable = true,
                _ => return Err(refused()),
            }
            let start = (index.root_page() as usize)
                .checked_mul(PAGE_BYTES)
                .ok_or(InspectError::StructureLimit)?;
            let end = start
                .checked_add(PAGE_BYTES)
                .ok_or(InspectError::StructureLimit)?;
            let page = image
                .as_bytes()
                .get(start..end)
                .ok_or(InspectError::Truncated)?;
            let header = IndexHeader::read(page)?;
            if header.kind != LEAF
                || header.owner.get() != schema.definition_page()
                || header.previous.get() != 0
                || header.next.get() != 0
                || header.tail.get() != 0
                || !header.qualified_for_update(0)
            {
                return Err(refused());
            }
        }
        if !variable || (matches!(role, Role::Catalog) && !numeric) {
            return Err(refused());
        }
        Ok(Self {
            image,
            checked,
            role,
        })
    }

    pub(in crate::table) fn image(&self) -> &'image NativeImage {
        self.image
    }

    pub(in crate::table) fn indexes(&self) -> &[IndexCheck] {
        self.checked.indexes()
    }

    pub(in crate::table) fn schema(&self) -> &TableSchema {
        self.checked.schema()
    }

    pub(in crate::table) fn prepare(
        &self,
        rows: &[InsertRow<'_>],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<IndexInsertion>, EditError> {
        check(budget, cancelled)?;
        budget
            .charge_allocation(
                self.checked.indexes().len() as u64,
                size_of::<IndexInsertion>() as u64,
            )
            .map_err(InspectError::from)?;
        let mut result = Vec::new();
        result
            .try_reserve_exact(self.checked.indexes().len())
            .map_err(|_| InspectError::Allocation)?;
        for entry in self.checked.indexes() {
            check(budget, cancelled)?;
            let index = entry.index();
            // The certificate owns this primary tuple. The old action selector
            // intentionally accepts only single-column primaries and is unchanged.
            let insertion = match shape(self.role, index)? {
                Shape::Id => {
                    let profile = SingleProfile {
                        column: 0,
                        kind: NumericKey::new(ScalarType::Int32)?,
                        descending: false,
                    };
                    preparation::prepare_retained_manual::<_, NUMERIC_ENTRY_BYTES>(
                        self.image,
                        &self.checked,
                        index,
                        profile,
                        rows,
                        budget,
                        cancelled,
                    )?
                    .finish_fitting::<NUMERIC_ENTRY_BYTES>(budget, cancelled)?
                }
                Shape::Tuple => {
                    let profile = Preserved(EncodedTupleProfile::new(
                        index,
                        self.schema(),
                        Coverage::CompleteTable,
                    )?);
                    preparation::prepare_retained_manual::<_, { encoded_tuple::MAX_ENTRY_BYTES }>(
                        self.image,
                        &self.checked,
                        index,
                        profile,
                        rows,
                        budget,
                        cancelled,
                    )?
                    .finish_fitting::<{ encoded_tuple::MAX_ENTRY_BYTES }>(budget, cancelled)?
                }
            };
            result.push(insertion);
        }
        Ok(result)
    }
}

#[derive(Clone, Copy)]
enum Shape {
    Id,
    Tuple,
}

fn shape(role: Role, index: &NativeIndex) -> Result<Shape, EditError> {
    let numbers: &[usize] = match (role, index.native_type(), index.columns()) {
        (Role::Catalog, PRIMARY, [_]) => &[0],
        (Role::Catalog, SECONDARY, [_, _]) => &[1, 2],
        (Role::Queries, PRIMARY, [_, _, _]) => &[0, 1, 2],
        _ => return Err(refused()),
    };
    if !index
        .columns()
        .iter()
        .zip(numbers)
        .all(|(column, number)| column.number() == *number && !column.descending())
    {
        return Err(refused());
    }
    Ok(if numbers.len() == 1 {
        Shape::Id
    } else {
        Shape::Tuple
    })
}

fn refused() -> EditError {
    EditError::Unsupported(WriteBlocker::IndexedColumn)
}
