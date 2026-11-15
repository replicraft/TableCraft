//! Preserve actual UPDATE-family metadata without granting executable membership.
use crate::{
    NativeImage, QueryAttribute as A, QueryCreationError, SavedQueryDefinition, header::check,
    read_saved_query_definition,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const QUERY_OBJECT_TYPE: i16 = 5;
const UPDATE_FAMILY: u32 = 0x30;
const UPDATE_TYPE: i16 = 4;

pub(super) fn qualify(
    image: &NativeImage,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    for (object, origin) in image
        .catalog()
        .catalog()
        .objects()
        .iter()
        .zip(image.catalog().origins())
    {
        check(budget, cancelled)?;
        if origin.type_code() != QUERY_OBJECT_TYPE || origin.flags() != UPDATE_FAMILY {
            continue;
        }
        let definition = read_saved_query_definition(
            &mut image.reader(),
            image.catalog().catalog().scope(),
            object.name().as_str(),
            budget,
            cancelled,
        )?;
        validate(&definition, budget, cancelled)?;
    }
    Ok(())
}

fn validate(
    definition: &SavedQueryDefinition,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let (mut types, mut flags, mut starts, mut ends, mut sources, mut assignments, mut predicates) = (
        0_usize, 0_usize, 0_usize, 0_usize, 0_usize, 0_usize, 0_usize,
    );
    for row in definition.rows() {
        check(budget, cancelled)?;
        budget.charge(Resource::Rows, 1)?;
        let no_payload = row.expression().is_none()
            && row.name1().is_none()
            && row.name2().is_none()
            && row.extra().is_none();
        let zero = row.flag().is_none_or(|value| value == 0);
        let accepted = match row.attribute() {
            Some(A::Start) => {
                starts += 1;
                starts == 1 && no_payload && zero
            }
            Some(A::End) => {
                ends += 1;
                ends == 1 && no_payload && zero
            }
            Some(A::Type) => {
                types += 1;
                types == 1 && no_payload && row.flag() == Some(UPDATE_TYPE)
            }
            Some(A::Flags) => {
                flags += 1;
                flags == 1 && no_payload && zero
            }
            Some(A::Parameter) => {
                row.expression().is_none()
                    && row.name2().is_none()
                    && row.name1().is_some_and(|name| !name.is_empty())
                    && row.flag().is_some()
            }
            Some(A::Table) => {
                sources += 1;
                zero && row.extra().is_none() && row.name1().is_some_and(|name| !name.is_empty())
            }
            Some(A::Column) => {
                assignments += 1;
                zero && row.extra().is_none()
                    && row.name1().is_none()
                    && row.name2().is_some_and(|target| !target.is_empty())
                    && row.expression().is_some_and(|value| !value.is_empty())
            }
            Some(A::Where) => {
                predicates += 1;
                predicates == 1
                    && zero
                    && row.extra().is_none()
                    && row.name1().is_none()
                    && row.name2().is_none()
                    && row.expression().is_some_and(|value| !value.is_empty())
            }
            Some(A::Join) => {
                row.extra().is_none()
                    && matches!(row.flag(), Some(1..=3))
                    && row.name1().is_some()
                    && row.name2().is_some()
                    && row.expression().is_some()
            }
            _ => false,
        };
        if !accepted {
            return Err(QueryCreationError::Source);
        }
    }
    if types != 1 || sources == 0 || assignments == 0 {
        return Err(QueryCreationError::Source);
    }
    Ok(())
}
