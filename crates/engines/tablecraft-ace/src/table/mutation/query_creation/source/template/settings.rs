//! Preserve known inert settings; only action-governing options require values.
#[cfg(test)]
mod tests;

use crate::{
    DatabaseNameAutoCorrect, DatabaseQueryMode, NativeImage, PropertyGroupKind, QueryCreationError,
    format::data_type, header::check, inspect_database_properties,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const DDL: u8 = 1;
const ORDINARY: u8 = 0;
// These names identify preserved metadata roles, not required UI defaults.
// Numeric/display values remain opaque: append never consumes or rewrites them.
const SETTINGS: &[(&str, u8, u8)] = &[
    ("AccessVersion", ORDINARY, data_type::SHORT_TEXT),
    ("Build", ORDINARY, data_type::INT32),
    ("ProjVer", ORDINARY, data_type::INT16),
    ("Track Name AutoCorrect Info", DDL, data_type::INT32),
    ("Perform Name AutoCorrect", DDL, data_type::INT32),
    ("HasOfflineLists", ORDINARY, data_type::INT16),
    ("NavPane Closed", DDL, data_type::INT32),
    ("NavPane Width", DDL, data_type::INT32),
    ("NavPane Category", DDL, data_type::INT32),
    ("NavPane View By", DDL, data_type::INT32),
    ("NavPane Sort By", DDL, data_type::INT32),
    ("Show Navigation Pane Search Bar", DDL, data_type::INT32),
    ("StartUpShowDBWindow", DDL, data_type::BOOLEAN),
    ("StartUpShowStatusBar", DDL, data_type::BOOLEAN),
    ("AllowShortcutMenus", DDL, data_type::BOOLEAN),
    ("AllowFullMenus", DDL, data_type::BOOLEAN),
    ("AllowBuiltInToolbars", DDL, data_type::BOOLEAN),
    ("AllowToolbarChanges", DDL, data_type::BOOLEAN),
    ("AllowSpecialKeys", DDL, data_type::BOOLEAN),
    ("UseAppIconForFrmRpt", DDL, data_type::BOOLEAN),
    ("UseMDIMode", DDL, data_type::BYTE),
    ("ShowDocumentTabs", DDL, data_type::BOOLEAN),
    ("AllowDatasheetSchema", DDL, data_type::BOOLEAN),
    ("WebDesignMode", DDL, data_type::BYTE),
    ("DesignWithData", DDL, data_type::BOOLEAN),
    ("Show Values Limit", DDL, data_type::INT32),
    ("Show Values in Indexed", DDL, data_type::INT32),
    ("Show Values in Non-Indexed", DDL, data_type::INT32),
    ("Show Values in Remote", DDL, data_type::INT32),
    ("Auto Compact", DDL, data_type::INT32),
    ("ANSI Query Mode", DDL, data_type::INT32),
    ("Picture Property Storage Format", DDL, data_type::INT32),
    ("Theme Resource Name", DDL, data_type::SHORT_TEXT),
    (
        "Use BigInt for linking and importing data",
        DDL,
        data_type::INT32,
    ),
];

pub(super) fn qualify(
    image: &NativeImage,
    raw: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    let properties = inspect_database_properties(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        budget,
        cancelled,
    )?
    .ok_or(QueryCreationError::Source)?;
    budget.charge(
        Resource::Steps,
        raw.len().max(properties.raw_bytes().len()) as u64,
    )?;
    if properties.raw_bytes() != raw
        || properties.name_auto_correct(budget, cancelled)? != DatabaseNameAutoCorrect::ExplicitOff
        || !matches!(
            properties.query_mode(budget, cancelled)?,
            DatabaseQueryMode::Ansi89 | DatabaseQueryMode::Ansi92
        )
    {
        return Err(QueryCreationError::Source);
    }
    let [group] = properties.groups() else {
        return Err(QueryCreationError::Source);
    };
    if group.kind() != PropertyGroupKind::Table || !group.name().is_empty() {
        return Err(QueryCreationError::Source);
    }
    let mut seen = [false; SETTINGS.len()];
    for property in group.properties() {
        let mut selected = None;
        for (position, &(name, flags, kind)) in SETTINGS.iter().enumerate() {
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
