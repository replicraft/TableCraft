//! Validate preserved DELETE metadata without granting execution or writable targets.
use crate::{
    NativeImage, QueryAttribute as A, QueryCreationError, SavedQueryDefinition, header::check,
    read_saved_query_definition,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const QUERY_OBJECT_TYPE: i16 = 5;
const DELETE_CATALOG_FLAGS: u32 = 0x20;
const DELETE_TYPE_FLAG: i16 = 5;
const STAR_FLAG: i16 = 1;
const DISTINCT_ROW_FLAG: i16 = 8;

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
        if origin.type_code() != QUERY_OBJECT_TYPE || origin.flags() != DELETE_CATALOG_FLAGS {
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
    let (mut types, mut flags, mut starts, mut ends, mut sources, mut targets, mut predicates) = (
        0_usize, 0_usize, 0_usize, 0_usize, 0_usize, 0_usize, 0_usize,
    );
    let mut star = false;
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
                types == 1 && no_payload && row.flag() == Some(DELETE_TYPE_FLAG)
            }
            Some(A::Flags) => {
                flags += 1;
                star = row.flag().is_some_and(|value| value & STAR_FLAG != 0);
                flags == 1
                    && no_payload
                    && row
                        .flag()
                        .is_some_and(|value| value & !(STAR_FLAG | DISTINCT_ROW_FLAG) == 0)
            }
            Some(A::Parameter) => {
                row.expression().is_none()
                    && row.name2().is_none()
                    && row.name1().is_some_and(|name| !name.is_empty())
                    && row.flag().is_some()
            }
            Some(A::Table) => {
                sources += 1;
                sources == 1
                    && zero
                    && row.extra().is_none()
                    && row.expression().is_none()
                    && row.name1().is_some_and(|name| !name.is_empty())
            }
            Some(A::Column) => {
                targets += 1;
                zero && row.extra().is_none()
                    && row.name1().is_none()
                    && row.name2().is_none()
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
            _ => false,
        };
        if !accepted {
            return Err(QueryCreationError::Source);
        }
    }
    if types != 1 || flags != 1 || sources != 1 || (targets == 0 && !star) {
        return Err(QueryCreationError::Source);
    }
    Ok(())
}
