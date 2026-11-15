//! Complete default-template catalog values and protected inert document data.
use super::{objects::Objects, settings};
use crate::{
    NativeImage, PropertyGroupKind, QueryCreationError, TableSchema, format::data_type,
    header::check, properties::decode, read_table,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::Value,
};

const LAYOUT_SIGNATURE: &[u8] = &[0xca, 0xbe, 4, 0];

pub(super) fn qualify(
    objects: &Objects<'_>,
    schema: &TableSchema,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let image = objects.image();
    let snapshot = read_table(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        schema.name(),
        budget,
        cancelled,
    )?;
    if snapshot.rows().len() != image.catalog().origins().len() {
        return Err(QueryCreationError::Source);
    }
    for row in snapshot.rows() {
        check(budget, cancelled)?;
        if row.len() != schema.columns().len() {
            return Err(QueryCreationError::Source);
        }
        let Some(Value::Int32(id)) = row.first() else {
            return Err(QueryCreationError::Source);
        };
        let facts = objects.facts(*id, budget, cancelled)?;
        let role = facts.map(|facts| facts.role);
        let owner = facts.and_then(|facts| facts.owner);
        for (column, value) in schema.columns().iter().zip(row) {
            check(budget, cancelled)?;
            if column.fixed() || column.name() == "Name" {
                continue;
            }
            match column.name() {
                "Owner" => match (owner, value) {
                    (None, Value::Null) => {}
                    (Some(expected), Value::Binary(actual)) => {
                        budget.charge(Resource::Steps, actual.len().max(expected.len()) as u64)?;
                        if actual.as_slice() != expected {
                            return Err(QueryCreationError::Source);
                        }
                    }
                    _ => return Err(QueryCreationError::Source),
                },
                "LvProp"
                    if property_role(role) && role != Some("MSysDb") && value == &Value::Null => {}
                "LvProp" if property_role(role) => {
                    let Value::Binary(raw) = value else {
                        return Err(QueryCreationError::Source);
                    };
                    qualify_properties(
                        image,
                        role.ok_or(QueryCreationError::Source)?,
                        raw,
                        budget,
                        cancelled,
                    )?;
                }
                "LvExtra" if role == Some("AccessLayout") => {
                    let Value::Binary(raw) = value else {
                        return Err(QueryCreationError::Source);
                    };
                    // This is the positively identified application-layout
                    // document, not a table/query program, form or macro body.
                    // Its opaque layout bytes remain protected and unexecuted.
                    budget.charge(Resource::Steps, LAYOUT_SIGNATURE.len() as u64)?;
                    if !raw.starts_with(LAYOUT_SIGNATURE) {
                        return Err(QueryCreationError::Source);
                    }
                }
                _ if value == &Value::Null => {}
                _ => return Err(QueryCreationError::Source),
            }
        }
    }
    check(budget, cancelled)?;
    Ok(())
}

fn property_role(role: Option<&str>) -> bool {
    matches!(
        role,
        Some(
            "MSysDb"
                | "AccessLayout"
                | "SummaryInfo"
                | "UserDefined"
                | "MSysNavPaneGroupCategories"
                | "MSysNavPaneGroups"
                | "MSysNavPaneGroupToObjects"
        )
    )
}

fn qualify_properties(
    image: &NativeImage,
    role: &str,
    raw: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    if role == "MSysDb" {
        return settings::qualify(image, raw, budget, cancelled);
    }
    let groups = decode::decode(raw, budget, cancelled)?;
    let [group] = groups.as_slice() else {
        return Err(QueryCreationError::Source);
    };
    if group.kind() != PropertyGroupKind::Table || !group.name().is_empty() {
        return Err(QueryCreationError::Source);
    }
    let names: &[(&str, u8, u8)] = match role {
        "SummaryInfo" => &[
            ("Title", 0, data_type::SHORT_TEXT),
            ("Author", 0, data_type::SHORT_TEXT),
            ("Company", 0, data_type::SHORT_TEXT),
        ],
        "UserDefined" => &[("ReplicateProject", 0, data_type::BOOLEAN)],
        "AccessLayout" => &[("KeepLocal", 0, data_type::SHORT_TEXT)],
        _ => &[("KeepLocal", 1, data_type::SHORT_TEXT)],
    };
    let mut seen = [false; 3];
    for property in group.properties() {
        let mut selected = None;
        for (position, &(name, flags, kind)) in names.iter().enumerate() {
            check(budget, cancelled)?;
            budget.charge(
                Resource::Steps,
                property.name().len().max(name.len()) as u64,
            )?;
            if property.name().eq_ignore_ascii_case(name) {
                selected = Some((position, flags, kind));
                break;
            }
        }
        let (position, flags, kind) = selected.ok_or(QueryCreationError::Source)?;
        if std::mem::replace(&mut seen[position], true)
            || property.flags() != flags
            || property.native_type() != kind
        {
            return Err(QueryCreationError::Source);
        }
    }
    check(budget, cancelled)?;
    Ok(())
}
