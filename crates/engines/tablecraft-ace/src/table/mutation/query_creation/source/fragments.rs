//! Every live fragment resolves to a genuine current native query identity.
use super::{Cohort, preservation};
use crate::{
    NativeImage, QueryAttribute, QueryCreationError, TableSchema, TableSnapshot, header::check,
    read_table,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};

const QUERY_OBJECT_TYPE: i16 = 5;

/// The actual paid native snapshot, shared by ownership and source-policy checks.
pub(super) struct Captured {
    snapshot: TableSnapshot,
    object: usize,
    attribute: usize,
}

pub(super) fn qualify(
    image: &NativeImage,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    drop(capture(image, schema, budget, cancelled)?);
    Ok(())
}

pub(super) fn qualify_preserved(
    image: &NativeImage,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    capture(image, schema, budget, cancelled)?.require_known(image, budget, cancelled)
}

pub(super) fn capture(
    image: &NativeImage,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Captured, QueryCreationError> {
    let snapshot = read_table(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        schema.name(),
        budget,
        cancelled,
    )?;
    if u32::try_from(snapshot.rows().len()).ok() != Some(schema.declared_rows()) {
        return Err(QueryCreationError::Source);
    }
    budget.charge(Resource::Steps, (schema.columns().len() * 2) as u64)?;
    let position = |name| {
        schema
            .columns()
            .iter()
            .position(|column| column.name() == name)
            .ok_or(QueryCreationError::Source)
    };
    let object = position("ObjectId")?;
    let attribute = position("Attribute")?;
    for row in snapshot.rows() {
        check(budget, cancelled)?;
        let Some(Value::Int32(id)) = row.get(object) else {
            return Err(QueryCreationError::Source);
        };
        budget.charge(Resource::Steps, image.catalog().origins().len() as u64)?;
        if !image
            .catalog()
            .origins()
            .iter()
            .any(|origin| origin.native_id() == *id && origin.type_code() == QUERY_OBJECT_TYPE)
        {
            return Err(QueryCreationError::Source);
        }
        let Some(Value::Byte(code)) = row.get(attribute) else {
            return Err(QueryCreationError::Source);
        };
        if matches!(QueryAttribute::from_code(*code), QueryAttribute::Unknown(_)) {
            return Err(QueryCreationError::Source);
        }
    }

    // A catalog Query with no fragments is not silently treated as an inert
    // complete declaration. Ownership must exist in both directions.
    for origin in image
        .catalog()
        .origins()
        .iter()
        .filter(|origin| origin.type_code() == QUERY_OBJECT_TYPE)
    {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, snapshot.rows().len() as u64)?;
        if !snapshot
            .rows()
            .iter()
            .any(|row| row.get(object) == Some(&Value::Int32(origin.native_id())))
        {
            return Err(QueryCreationError::Source);
        }
    }
    Ok(Captured {
        snapshot,
        object,
        attribute,
    })
}

impl Captured {
    pub(super) fn derive_cohort(
        &self,
        image: &NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Cohort, QueryCreationError> {
        preservation::derive(
            image,
            self.snapshot.rows(),
            self.object,
            self.attribute,
            budget,
            cancelled,
        )
    }

    pub(super) fn require_known(
        &self,
        image: &NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), QueryCreationError> {
        let columns = self.snapshot.schema().columns();
        budget.charge(Resource::Steps, columns.len() as u64)?;
        let flag = columns
            .iter()
            .position(|column| column.name() == "Flag")
            .ok_or(QueryCreationError::Source)?;
        preservation::qualify(
            image,
            self.snapshot.rows(),
            self.object,
            self.attribute,
            flag,
            budget,
            cancelled,
        )
    }
}
