//! Actual source/field metadata; no query evaluation or row-derived declarations.
use crate::{
    NativeImage, NativeLocalSelectProjection, NativeLocalSelectProjectionKind, NativeTableStorage,
    QueryCreationError, format::layout::COMPLEX_FK_EXT_FLAG, header::check, inspect_table_schema,
    queries::creation::source_identity::QuerySourceIdentity, table::mutation::schema_source,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

#[derive(Clone, Copy)]
pub(super) enum ProjectionPolicy {
    SelectedScalars,
    StoredMetadata,
}

const TABLE_TYPE: i16 = 1;

pub(super) fn capture<'a>(
    image: &NativeImage,
    table: &str,
    policy: ProjectionPolicy,
    projections: impl ExactSizeIterator<Item = Option<&'a NativeLocalSelectProjection>>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<QuerySourceIdentity, QueryCreationError> {
    let (schema, native_id) = inspect(image, table, budget, cancelled)?;

    budget.charge_allocation(projections.len() as u64, size_of::<Option<u16>>() as u64)?;
    let mut numbers = Vec::new();
    numbers
        .try_reserve_exact(projections.len())
        .map_err(|_| crate::InspectError::Allocation)?;
    for projection in projections {
        check(budget, cancelled)?;
        let Some(projection) = projection else {
            numbers.push(None);
            continue;
        };
        match projection.kind() {
            NativeLocalSelectProjectionKind::Wildcard => {
                for column in schema.columns() {
                    check(budget, cancelled)?;
                    budget.charge(Resource::Steps, 1)?;
                    if matches!(policy, ProjectionPolicy::SelectedScalars)
                        && (column.scalar_type().is_none()
                            || column.complex_type_id().is_some()
                            || column.extended_flags() & COMPLEX_FK_EXT_FLAG != 0)
                    {
                        return Err(QueryCreationError::Source);
                    }
                }
                numbers.push(None);
            }
            NativeLocalSelectProjectionKind::Field => {
                let name = projection.name().ok_or(QueryCreationError::Definition)?;
                let mut selected = None;
                for column in schema.columns() {
                    check(budget, cancelled)?;
                    budget.charge(Resource::Steps, column.name().len().max(name.len()) as u64)?;
                    if NameComparison::AsciiInsensitive.equals(column.name(), name)
                        && selected.replace(column).is_some()
                    {
                        return Err(QueryCreationError::Source);
                    }
                }
                let column = selected.ok_or(QueryCreationError::Definition)?;
                if matches!(policy, ProjectionPolicy::SelectedScalars)
                    && (column.scalar_type().is_none()
                        || column.complex_type_id().is_some()
                        || column.extended_flags() & COMPLEX_FK_EXT_FLAG != 0)
                {
                    return Err(QueryCreationError::Source);
                }
                numbers.push(Some(
                    u16::try_from(column.number()).map_err(|_| QueryCreationError::Source)?,
                ));
            }
        }
    }
    Ok(QuerySourceIdentity {
        native_id,
        definition: schema.definition_page(),
        numbers,
    })
}

pub(super) fn inspect(
    image: &NativeImage,
    table: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(crate::TableSchema, i32), QueryCreationError> {
    check(budget, cancelled)?;
    let schema = inspect_table_schema(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        table,
        budget,
        cancelled,
    )?;
    let parent = schema_source::find_role(image, "Tables", budget, cancelled)
        .map_err(|error| match error {
            schema_source::Error::Inspect(error) => QueryCreationError::Inspect(error),
            _ => QueryCreationError::Source,
        })?
        .native_id();
    budget.charge(Resource::Steps, image.catalog().origins().len() as u64)?;
    let origin = image
        .catalog()
        .origins()
        .iter()
        .find(|origin| origin.object_id() == schema.object_id())
        .ok_or(QueryCreationError::Source)?;
    if origin.is_system()
        || origin.type_code() != TABLE_TYPE
        || origin.flags() != 0
        || origin.parent_id() != parent
        || origin.table_storage() != Some(NativeTableStorage::Local)
    {
        return Err(QueryCreationError::Source);
    }

    let native_id = origin.native_id();
    Ok((schema, native_id))
}

pub(super) fn equal(
    left: &QuerySourceIdentity,
    right: &QuerySourceIdentity,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge(
        Resource::Steps,
        left.numbers.len().max(right.numbers.len()) as u64,
    )?;
    if left.native_id != right.native_id
        || left.definition != right.definition
        || left.numbers != right.numbers
    {
        return Err(QueryCreationError::Preservation);
    }
    Ok(())
}
