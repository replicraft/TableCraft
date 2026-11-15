//! Default ACCDB permission metadata is preserved, never granted or executed.
use super::objects::Objects;
use crate::{
    QueryCreationError, format::data_type, header::check, inspect_table_schema, read_table,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};

mod defaults;
use defaults::RULES;

pub(super) fn qualify(
    objects: &Objects<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    let image = objects.image();
    let schema = inspect_table_schema(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        "MSysACEs",
        budget,
        cancelled,
    )?;
    let expected = [
        ("ObjectId", data_type::INT32),
        ("SID", data_type::SHORT_BINARY),
        ("ACM", data_type::INT32),
        ("FInheritable", data_type::BOOLEAN),
    ];
    if schema.columns().len() != expected.len() {
        return Err(QueryCreationError::Source);
    }
    for (position, (column, (name, kind))) in schema.columns().iter().zip(expected).enumerate() {
        check(budget, cancelled)?;
        if column.number() != position || column.name() != name || column.native_type() != kind {
            return Err(QueryCreationError::Source);
        }
    }
    let snapshot = read_table(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        schema.name(),
        budget,
        cancelled,
    )?;
    if snapshot.rows().len() != RULES.len() {
        return Err(QueryCreationError::Source);
    }
    let mut identities = [0_i32; RULES.len()];
    for ((role, _, _, _), id) in RULES.iter().zip(&mut identities) {
        *id = objects
            .native_id(role, budget, cancelled)?
            .ok_or(QueryCreationError::Source)?;
    }
    let mut matched = [false; RULES.len()];
    for row in snapshot.rows() {
        check(budget, cancelled)?;
        let [
            Value::Int32(id),
            Value::Binary(principal),
            Value::Int32(mask),
            Value::Boolean(inheritable),
        ] = row.as_slice()
        else {
            return Err(QueryCreationError::Source);
        };
        let mut found = None;
        for (position, ((_, expected, expected_mask, expected_inheritance), expected_id)) in
            RULES.iter().zip(&identities).enumerate()
        {
            check(budget, cancelled)?;
            budget.charge(Resource::Steps, 1)?;
            if id != expected_id || mask != expected_mask || inheritable != expected_inheritance {
                continue;
            }
            budget.charge(Resource::Steps, principal.len().max(expected.len()) as u64)?;
            if principal.as_slice() == *expected && found.replace(position).is_some() {
                return Err(QueryCreationError::Source);
            }
        }
        let position = found.ok_or(QueryCreationError::Source)?;
        if std::mem::replace(&mut matched[position], true) {
            return Err(QueryCreationError::Source);
        }
    }
    if matched.iter().any(|matched| !matched) {
        return Err(QueryCreationError::Source);
    }
    check(budget, cancelled)?;
    Ok(())
}
