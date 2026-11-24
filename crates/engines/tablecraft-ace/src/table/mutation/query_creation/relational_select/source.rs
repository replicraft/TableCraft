//! Every physical source is checked before binding direct output occurrences.
use super::super::local_source;
use crate::{
    NativeImage, NativeLocalSelectProjectionKind, NativeRelationalProjectionBinding,
    NativeRelationalSelectDeclaration, NativeRelationalSourceObservation, QueryCreationError,
    TableSchema,
    header::check,
    queries::{creation::declaration::vector, relational_select::source_identity::CapturedSources},
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

struct Physical {
    schema: TableSchema,
    native_id: i32,
}

pub(in crate::table::mutation::query_creation) fn capture(
    image: &NativeImage,
    declaration: &NativeRelationalSelectDeclaration,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<CapturedSources, QueryCreationError> {
    let mut physical: Vec<Physical> = vector(declaration.sources().len(), budget, cancelled)?;
    let mut occurrences = vector(declaration.sources().len(), budget, cancelled)?;
    let mut source_schema = vector(declaration.sources().len(), budget, cancelled)?;
    for source in declaration.sources() {
        check(budget, cancelled)?;
        let mut existing = None;
        for (position, retained) in physical.iter().enumerate() {
            check(budget, cancelled)?;
            budget.charge(
                Resource::Steps,
                retained.schema.name().len().max(source.table().len()) as u64,
            )?;
            if NameComparison::AsciiInsensitive.equals(retained.schema.name(), source.table()) {
                existing = Some(position);
                break;
            }
        }
        let position = match existing {
            Some(position) => position,
            None => {
                let (schema, native_id) =
                    local_source::inspect(image, source.table(), budget, cancelled)?;
                let position = physical.len();
                physical.push(Physical { schema, native_id });
                position
            }
        };
        let observed = &physical[position];
        occurrences.push(NativeRelationalSourceObservation {
            native_id: observed.native_id,
            definition: observed.schema.definition_page(),
        });
        source_schema.push(position);
    }

    let mut projections = vector(declaration.projections().len(), budget, cancelled)?;
    for projection in declaration.projections() {
        check(budget, cancelled)?;
        let Some(field) = projection.source() else {
            projections.push(None);
            continue;
        };
        if field.kind() == NativeLocalSelectProjectionKind::Wildcard {
            projections.push(None);
            continue;
        }
        let name = field.name().ok_or(QueryCreationError::Definition)?;
        let mut selected = None;
        for (occurrence, source) in declaration.sources().iter().enumerate() {
            check(budget, cancelled)?;
            if let Some(qualifier) = field.qualifier() {
                budget.charge(
                    Resource::Steps,
                    qualifier.len().max(source.label().len()) as u64,
                )?;
                if !NameComparison::AsciiInsensitive.equals(qualifier, source.label()) {
                    continue;
                }
            }
            let schema = &physical[source_schema[occurrence]].schema;
            for column in schema.columns() {
                check(budget, cancelled)?;
                budget.charge(Resource::Steps, name.len().max(column.name().len()) as u64)?;
                if !NameComparison::AsciiInsensitive.equals(name, column.name()) {
                    continue;
                }
                if selected.is_some() {
                    return Err(QueryCreationError::Definition);
                }
                selected = Some(NativeRelationalProjectionBinding {
                    occurrence: u32::try_from(occurrence)
                        .map_err(|_| QueryCreationError::Definition)?,
                    number: u16::try_from(column.number())
                        .map_err(|_| QueryCreationError::Source)?,
                });
            }
        }
        projections.push(Some(selected.ok_or(QueryCreationError::Definition)?));
    }
    Ok(CapturedSources {
        occurrences,
        projections,
    })
}

pub(in crate::table::mutation::query_creation) fn equal(
    left: &CapturedSources,
    right: &CapturedSources,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    budget.charge(
        Resource::Steps,
        left.occurrences.len().max(right.occurrences.len()) as u64
            + left.projections.len().max(right.projections.len()) as u64,
    )?;
    if left.occurrences != right.occurrences || left.projections != right.projections {
        return Err(QueryCreationError::Preservation);
    }
    Ok(())
}
