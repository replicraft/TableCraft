//! Positive protected native roles; no ordinary scalar or write authority is invented.
use super::objects::Objects;
use crate::{
    IndexCheckStatus, InspectError, NativeImage, NativeTableStorage, QueryCreationError,
    TableSchema, TableSnapshotLimits,
    format::{data_type, layout::UPDATABLE_FLAG},
    header::check,
    inspect_table_indexes,
    table::{
        indexes::{check_table_retained, protected},
        page,
    },
};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_schema::DecimalConstraints;

// Observed empty conceptual declaration width; no value encoding is inferred.
const EMPTY_DECIMAL_BYTES: usize = 9;

pub(super) fn qualify(
    objects: &Objects<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let image = objects.image();
    let scope = image.catalog().catalog().scope();
    // This actual service resolves complex mapping, all parent/child records and
    // every index key/ROW under complete owned-page traversal before returning.
    let links = protected::resource_attachments(image, "MSysResources", "Data", budget, cancelled)?;
    for (role, observed) in [
        ("MSysResources", links.schema().owner().definition_page()),
        (
            "MSysComplexType_Attachment",
            links.column().type_table().definition_page(),
        ),
        (
            "SharedStorage",
            links.column().flat_table().definition_page(),
        ),
    ] {
        check(budget, cancelled)?;
        if objects
            .native_id(role, budget, cancelled)?
            .and_then(|id| u32::try_from(id).ok())
            != Some(observed)
        {
            return Err(QueryCreationError::Source);
        }
    }
    for (object, origin) in image
        .catalog()
        .catalog()
        .objects()
        .iter()
        .zip(image.catalog().origins())
    {
        check(budget, cancelled)?;
        if origin.table_storage() != Some(NativeTableStorage::Local) {
            continue;
        }
        let facts = objects
            .facts(origin.native_id(), budget, cancelled)?
            .ok_or(QueryCreationError::Source)?;
        match facts.role {
            "MSysResources" | "SharedStorage" => {}
            "MSysComplexType_Decimal" => {
                let inspection = inspect_table_indexes(
                    &mut image.reader(),
                    scope,
                    object.name().as_str(),
                    budget,
                    cancelled,
                )?;
                let schema = inspection.schema();
                let [field] = schema.columns() else {
                    return Err(QueryCreationError::Source);
                };
                let native = field.physical_field();
                // This known empty conceptual declaration has no Decimal9 value
                // decoder. Its real native shape stays separate from Decimal17.
                if !field.name().eq_ignore_ascii_case("Value")
                    || field.native_type() != data_type::NUMERIC
                    || field.storage_length() != EMPTY_DECIMAL_BYTES
                    || field.fixed()
                    || field.flags() != UPDATABLE_FLAG
                    || field.extended_flags() != 0
                {
                    return Err(QueryCreationError::Source);
                }
                DecimalConstraints::new(native.precision, native.scale)
                    .map_err(InspectError::from)?;
                empty(schema, image, budget, cancelled)?;
            }
            "MSysComplexType_Attachment" => {
                let inspection = inspect_table_indexes(
                    &mut image.reader(),
                    scope,
                    object.name().as_str(),
                    budget,
                    cancelled,
                )?;
                if !inspection
                    .schema()
                    .same_definition(links.column().type_table())
                {
                    return Err(QueryCreationError::Source);
                }
                empty(inspection.schema(), image, budget, cancelled)?;
            }
            _ => {
                let checked = check_table_retained(
                    &mut image.reader(),
                    scope,
                    object.name().as_str(),
                    budget,
                    cancelled,
                )?;
                if checked
                    .indexes()
                    .iter()
                    .any(|index| index.status() != IndexCheckStatus::Checked)
                {
                    return Err(QueryCreationError::Source);
                }
            }
        }
    }
    Ok(())
}

fn empty(
    schema: &TableSchema,
    image: &NativeImage,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    if schema.declared_rows() != 0
        || schema.layout.physical_indexes != 0
        || schema.layout.logical_indexes != 0
    {
        return Err(QueryCreationError::Source);
    }
    // Empty projection proves actual live-root absence without inventing a
    // scalar carrier for any conceptual member. Physical census already checked
    // every definition/map/DATA/retired span and global allocation role.
    let rows = page::read_records_batched(
        &mut image.reader(),
        schema,
        &[],
        Some(&[]),
        TableSnapshotLimits::default(),
        budget,
        cancelled,
    )?;
    if !rows.is_empty() {
        return Err(QueryCreationError::Source);
    }
    Ok(())
}
