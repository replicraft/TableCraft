//! Select only actual indexed/reference members for readonly storage protection.
use super::super::{
    ComplexColumnSchema, ComplexParentLink, ComplexTableSchema, inspect_complex_schema,
    links::{membership::Membership, read_parents},
};
use super::schema::{self, Columns};
use crate::{
    InspectError, NativeImage, NativeRowReference, TableSnapshotLimits,
    format::data_type,
    header::check,
    inspect_table_indexes,
    table::{
        indexes::{IndexInspection, NativeIndex},
        page,
    },
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};
use tablecraft_schema::ScalarType;

/// This distinct private view never claims to contain the full child payload.
/// All members and positions originate in the actual resolved family owner.
pub(in crate::table) struct Protection {
    schema: ComplexTableSchema,
    column: usize,
    qualified: Columns,
    membership: Membership,
    indexes: IndexInspection,
    positions: Vec<usize>,
    children: Vec<(NativeRowReference, Vec<Value>)>,
}

impl Protection {
    pub(in crate::table) fn capture(
        image: &NativeImage,
        table: &str,
        column: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Self, InspectError> {
        let scope = image.catalog().catalog().scope();
        let schema = inspect_complex_schema(&mut image.reader(), scope, table, budget, cancelled)?;
        let field = schema
            .owner()
            .columns()
            .iter()
            .position(|field| field.name().eq_ignore_ascii_case(column))
            .ok_or(InspectError::UnknownColumn)?;
        let (position, parents) = read_parents(
            &mut image.reader(),
            &schema,
            field,
            TableSnapshotLimits::default(),
            budget,
            cancelled,
        )?;
        let declaration = &schema.columns()[position];
        let flat = declaration.flat_table();
        let qualified = schema::qualify(declaration, flat, budget, cancelled)?;
        let indexes =
            inspect_table_indexes(&mut image.reader(), scope, flat.name(), budget, cancelled)?;
        if !indexes.schema().same_definition(flat) {
            return Err(InspectError::Malformed);
        }
        // Reject unimplemented key families before any selected member value is
        // fetched. In particular an indexed Binary/Memo is not a payload excuse.
        let mut keys = 0_usize;
        for index in indexes.indexes() {
            check(budget, cancelled)?;
            let constraints = index.constraints().ok_or(InspectError::Unsupported)?;
            if constraints.ignore_nulls() {
                return Err(InspectError::Unsupported);
            }
            for key in index.columns() {
                check(budget, cancelled)?;
                budget.charge(Resource::Steps, flat.columns().len() as u64)?;
                let native = flat
                    .columns()
                    .iter()
                    .position(|field| field.number() == key.number())
                    .ok_or(InspectError::Malformed)?;
                let kind = qualified.kind(native)?;
                let supported = kind == ScalarType::Int32
                    || index.columns().len() > 1
                        && kind == ScalarType::Text
                        && flat.columns()[native].native_type() == data_type::SHORT_TEXT;
                if !supported {
                    return Err(InspectError::Unsupported);
                }
                keys = keys.checked_add(1).ok_or(InspectError::StructureLimit)?;
            }
        }
        budget.charge_allocation(flat.columns().len() as u64, size_of::<&str>() as u64)?;
        let mut names = Vec::new();
        names
            .try_reserve_exact(flat.columns().len())
            .map_err(|_| InspectError::Allocation)?;
        for field in flat.columns() {
            check(budget, cancelled)?;
            budget.charge(Resource::Steps, keys as u64)?;
            let reference = field.number() == declaration.foreign_key_number()
                || field.number() == declaration.identity_number();
            let indexed = indexes.indexes().iter().any(|index| {
                index
                    .columns()
                    .iter()
                    .any(|key| key.number() == field.number())
            });
            if reference || indexed {
                names.push(field.name());
            }
        }
        let (positions, columns) =
            schema::projection(declaration, flat, Some(&names), budget, cancelled)?;
        drop(names);
        let children = page::read_records_batched(
            &mut image.reader(),
            flat,
            &columns,
            Some(&positions),
            TableSnapshotLimits::default(),
            budget,
            cancelled,
        )?;
        budget.charge(Resource::Steps, 2 * positions.len() as u64)?;
        let projected = |number| {
            positions
                .iter()
                .position(|&native| flat.columns()[native].number() == number)
                .ok_or(InspectError::Malformed)
        };
        let foreign_key = projected(declaration.foreign_key_number())?;
        let identity = projected(declaration.identity_number())?;
        let membership = parents.link_rows(
            children.iter().map(|(_, row)| row.as_slice()),
            foreign_key,
            identity,
            budget,
            cancelled,
        )?;
        Ok(Self {
            schema,
            column: position,
            qualified,
            membership,
            indexes,
            positions,
            children,
        })
    }

    pub(in crate::table) fn schema(&self) -> &ComplexTableSchema {
        &self.schema
    }

    pub(in crate::table) fn column(&self) -> &ComplexColumnSchema {
        &self.schema.columns()[self.column]
    }

    pub(in crate::table) fn parents(&self) -> &[ComplexParentLink] {
        self.membership.parents()
    }

    pub(in crate::table) fn indexes(&self) -> &[NativeIndex] {
        self.indexes.indexes()
    }

    pub(in crate::table) fn positions(&self) -> &[usize] {
        &self.positions
    }

    pub(in crate::table) fn kind(
        &self,
        native_position: usize,
    ) -> Result<ScalarType, InspectError> {
        self.qualified.kind(native_position)
    }

    pub(in crate::table) fn children(&self) -> &[(NativeRowReference, Vec<Value>)] {
        &self.children
    }
}
