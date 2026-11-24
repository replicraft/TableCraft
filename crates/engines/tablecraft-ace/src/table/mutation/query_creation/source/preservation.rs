//! Exact known QueryDef family/type pairs; all other bystander cells remain inert.
use super::Cohort;
use crate::{
    NativeImage, QueryAttribute, QueryCreationError, header::check,
    queries::creation::kind::QueryFamily,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};

const SELECT_FLAGS: u32 = 0;
const CROSSTAB_FLAGS: u32 = 0x10;
const DELETE_FLAGS: u32 = 0x20;
const UPDATE_FLAGS: u32 = 0x30;
const APPEND_FLAGS: u32 = 0x40;
const MAKE_TABLE_FLAGS: u32 = 0x50;
const DDL_FLAGS: u32 = 0x60;
const PASS_THROUGH_FLAGS: u32 = 0x70;
const UNION_FLAGS: u32 = 0x80;
const QUERY_OBJECT_TYPE: i16 = 5;
const SELECT_TYPE: i16 = 1;
const MAKE_TABLE_TYPE: i16 = 2;
const APPEND_TYPE: i16 = 3;
const UPDATE_TYPE: i16 = 4;
const DELETE_TYPE: i16 = 5;
const CROSSTAB_TYPE: i16 = 6;
const DDL_TYPE: i16 = 7;
const PASS_THROUGH_TYPE: i16 = 8;
const UNION_TYPE: i16 = 9;

/// Exact source admission, deliberately not the reader's masked/fallback policy.
/// This returns the actual MSysQueries Type.Flag, never writer output authority.
pub(super) const fn kind(flags: u32) -> Option<i16> {
    match flags {
        SELECT_FLAGS => Some(SELECT_TYPE),
        CROSSTAB_FLAGS => Some(CROSSTAB_TYPE),
        DELETE_FLAGS => Some(DELETE_TYPE),
        UPDATE_FLAGS => Some(UPDATE_TYPE),
        APPEND_FLAGS => Some(APPEND_TYPE),
        MAKE_TABLE_FLAGS => Some(MAKE_TABLE_TYPE),
        DDL_FLAGS => Some(DDL_TYPE),
        PASS_THROUGH_FLAGS => Some(PASS_THROUGH_TYPE),
        UNION_FLAGS => Some(UNION_TYPE),
        _ => None,
    }
}

pub(super) fn qualify(
    image: &NativeImage,
    rows: &[Vec<Value>],
    object: usize,
    attribute: usize,
    flag: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    for origin in image
        .catalog()
        .origins()
        .iter()
        .filter(|origin| origin.type_code() == QUERY_OBJECT_TYPE)
    {
        check(budget, cancelled)?;
        let expected = kind(origin.flags()).ok_or(QueryCreationError::Source)?;
        let mut found = false;
        for row in rows {
            check(budget, cancelled)?;
            budget.charge(Resource::Steps, 1)?;
            if row.get(object) != Some(&Value::Int32(origin.native_id()))
                || row.get(attribute) != Some(&Value::Byte(QueryAttribute::Type.code()))
            {
                continue;
            }
            if found || row.get(flag) != Some(&Value::Int16(expected)) {
                return Err(QueryCreationError::Source);
            }
            found = true;
        }
        if !found {
            return Err(QueryCreationError::Source);
        }
    }
    Ok(())
}

/// Choose by positive metadata facts, never by retrying a failed qualifier.
/// Legacy accepted SELECT and UPDATE joins remain on their original policy.
pub(super) fn derive(
    image: &NativeImage,
    rows: &[Vec<Value>],
    object: usize,
    attribute: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Cohort, QueryCreationError> {
    let mut preserved = false;
    for origin in image
        .catalog()
        .origins()
        .iter()
        .filter(|origin| origin.type_code() == QUERY_OBJECT_TYPE)
    {
        check(budget, cancelled)?;
        match origin.flags() {
            SELECT_FLAGS | UPDATE_FLAGS => {}
            CROSSTAB_FLAGS | APPEND_FLAGS | MAKE_TABLE_FLAGS | DDL_FLAGS | PASS_THROUGH_FLAGS
            | UNION_FLAGS => {
                preserved = true;
            }
            DELETE_FLAGS => {
                let mut table = false;
                for row in rows {
                    check(budget, cancelled)?;
                    budget.charge(Resource::Steps, 1)?;
                    if row.get(object) != Some(&Value::Int32(origin.native_id())) {
                        continue;
                    }
                    let Some(Value::Byte(code)) = row.get(attribute) else {
                        return Err(QueryCreationError::Source);
                    };
                    match QueryAttribute::from_code(*code) {
                        QueryAttribute::Join => preserved = true,
                        QueryAttribute::Table => {
                            if table {
                                preserved = true;
                            }
                            table = true;
                        }
                        QueryAttribute::Unknown(_) => return Err(QueryCreationError::Source),
                        _ => {}
                    }
                }
            }
            _ => return Err(QueryCreationError::Source),
        }
    }
    Ok(if preserved {
        Cohort::PreservedDefinitions
    } else {
        Cohort::Family(QueryFamily::Delete)
    })
}
