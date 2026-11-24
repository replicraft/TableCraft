//! Closed selected-definition profiles and fixed catalog modification spans.
mod relations;
use super::super::{local_source, source::CheckedStorage};
use crate::{
    NativeImage, QueryAttribute, QueryCreationError, SavedQueryRow, SelectQueryParameterType,
    TableSchema,
    format::{
        data_type::{DATE_TIME_BYTES, SHORT_TEXT},
        row::{COLUMN_COUNT_BYTES, MASK_BITS},
    },
    header::check,
    queries::{
        creation::kind::QueryFamily,
        select_flags::{DISTINCT, DISTINCT_ROW, PERCENT, TOP},
    },
    read_saved_query_definition,
    table::record_layout,
};
use std::ops::Range;
use tablecraft_core::limits::{Resource, ResourceBudget};

const FRAGMENT_ROLE_SLOTS: usize = QueryAttribute::OrderBy.code() as usize + 1;
const QUERY_TYPE: i16 = 5;
const SELECT_TYPE: i16 = 1;
const UPDATE_TYPE: i16 = 4;
const DELETE_TYPE: i16 = 5;
const STAR: i16 = 1;
const SUPPORTED_FLAGS: i16 = STAR | DISTINCT | DISTINCT_ROW | TOP | PERCENT;

#[derive(Clone, Copy)]
enum Profile {
    Select,
    Definition,
    Complete,
    Relational,
}

pub(super) struct Target {
    pub native_id: i32,
    pub catalog_slot: usize,
    pub fragments: usize,
    pub family: QueryFamily,
}

pub(super) fn capture(
    image: &NativeImage,
    storage: &CheckedStorage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Target, QueryCreationError> {
    capture_with_profile(image, storage, name, Profile::Select, budget, cancelled)
}

pub(super) fn capture_definition(
    image: &NativeImage,
    storage: &CheckedStorage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Target, QueryCreationError> {
    capture_with_profile(image, storage, name, Profile::Definition, budget, cancelled)
}

pub(super) fn capture_complete(
    image: &NativeImage,
    storage: &CheckedStorage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Target, QueryCreationError> {
    capture_with_profile(image, storage, name, Profile::Complete, budget, cancelled)
}

pub(super) fn capture_relational(
    image: &NativeImage,
    storage: &CheckedStorage,
    name: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Target, QueryCreationError> {
    capture_with_profile(image, storage, name, Profile::Relational, budget, cancelled)
}

fn capture_with_profile(
    image: &NativeImage,
    storage: &CheckedStorage,
    name: &str,
    profile: Profile,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Target, QueryCreationError> {
    let saved = read_saved_query_definition(
        &mut image.reader(),
        image.catalog().catalog().scope(),
        name,
        budget,
        cancelled,
    )?;
    let origin = saved.origin();
    budget.charge(
        Resource::Steps,
        saved.object().name().as_str().len().max(name.len()) as u64,
    )?;
    if origin.type_code() != QUERY_TYPE
        || (matches!(profile, Profile::Select) && origin.flags() != 0)
        || (matches!(profile, Profile::Definition) && !QueryFamily::Update.protects(origin.flags()))
        || (matches!(profile, Profile::Complete | Profile::Relational)
            && !QueryFamily::Delete.protects(origin.flags()))
        || origin.is_system()
        || origin.parent_id() != storage.parent
        || origin.page() != storage.catalog_page
    {
        return Err(QueryCreationError::Source);
    }
    let family = if matches!(profile, Profile::Complete | Profile::Relational)
        && origin.flags() == u32::from(QueryFamily::Delete.catalog_flags())
    {
        QueryFamily::Delete
    } else if origin.flags() == u32::from(QueryFamily::Update.catalog_flags()) {
        QueryFamily::Update
    } else {
        QueryFamily::Select
    };
    let mut kinds = [0_usize; FRAGMENT_ROLE_SLOTS];
    let mut start = 0;
    let mut end = 0;
    let mut table = None;
    let mut columns = 0;
    let mut target_flags = None;
    for row in saved.rows() {
        check(budget, cancelled)?;
        if matches!(profile, Profile::Relational)
            && family == QueryFamily::Select
            && row.attribute() == Some(QueryAttribute::Join)
        {
            relations::join_row(row)?;
        } else if matches!(profile, Profile::Complete | Profile::Relational) {
            complete_row(row, family)?;
        } else if family == QueryFamily::Select {
            read_payload(row)?;
        }
        if row.attribute() == Some(QueryAttribute::Flags) {
            target_flags = row.flag();
        }
        match row.attribute() {
            Some(QueryAttribute::Start) => {
                if !no_payload(row) || !zero_flag(row) {
                    return Err(QueryCreationError::Source);
                }
                start += 1;
            }
            Some(QueryAttribute::End) => {
                if !no_payload(row) || !zero_flag(row) {
                    return Err(QueryCreationError::Source);
                }
                end += 1;
            }
            Some(
                attribute @ (QueryAttribute::Type
                | QueryAttribute::Parameter
                | QueryAttribute::Flags
                | QueryAttribute::Table
                | QueryAttribute::Join
                | QueryAttribute::Column
                | QueryAttribute::Where
                | QueryAttribute::GroupBy
                | QueryAttribute::Having
                | QueryAttribute::OrderBy),
            ) => {
                kinds[usize::from(attribute.code())] += 1;
                if family != QueryFamily::Select
                    && matches!(
                        attribute,
                        QueryAttribute::GroupBy | QueryAttribute::Having | QueryAttribute::OrderBy
                    )
                {
                    return Err(QueryCreationError::Source);
                }
                match attribute {
                    QueryAttribute::Join
                        if !matches!(profile, Profile::Relational)
                            || family != QueryFamily::Select =>
                    {
                        return Err(QueryCreationError::Source);
                    }
                    QueryAttribute::Type
                        if row.flag()
                            != Some(match family {
                                QueryFamily::Select => SELECT_TYPE,
                                QueryFamily::Update => UPDATE_TYPE,
                                QueryFamily::Delete => DELETE_TYPE,
                            })
                            || (family == QueryFamily::Update && !no_payload(row)) =>
                    {
                        return Err(QueryCreationError::Source);
                    }
                    QueryAttribute::Flags
                        if (family == QueryFamily::Select
                            && row.flag().is_none_or(|flags| flags & !SUPPORTED_FLAGS != 0))
                            || (family == QueryFamily::Update
                                && (!zero_flag(row) || !no_payload(row))) =>
                    {
                        return Err(QueryCreationError::Source);
                    }
                    QueryAttribute::Table => {
                        if row.expression().is_some()
                            || (family == QueryFamily::Select
                                && !matches!(profile, Profile::Relational)
                                && row.flag().is_some())
                            || (family == QueryFamily::Update && !zero_flag(row))
                            || row.extra().is_some()
                        {
                            return Err(QueryCreationError::Source);
                        }
                        table = row.name1();
                    }
                    QueryAttribute::Column => {
                        if family == QueryFamily::Update
                            && (!zero_flag(row)
                                || row.extra().is_some()
                                || row.name1().is_some()
                                || row.name2().is_none_or(str::is_empty)
                                || row.expression().is_none_or(str::is_empty))
                        {
                            return Err(QueryCreationError::Source);
                        }
                        columns += 1;
                    }
                    QueryAttribute::Where if family == QueryFamily::Update => {
                        if !zero_flag(row)
                            || row.extra().is_some()
                            || row.name1().is_some()
                            || row.name2().is_some()
                            || row.expression().is_none_or(str::is_empty)
                        {
                            return Err(QueryCreationError::Source);
                        }
                    }
                    QueryAttribute::Parameter => {
                        if row.expression().is_some()
                            || row.name2().is_some()
                            || row.name1().is_none_or(str::is_empty)
                            || row.flag().is_none()
                        {
                            return Err(QueryCreationError::Source);
                        }
                        parameter(row)?;
                    }
                    _ => {}
                }
            }
            _ => return Err(QueryCreationError::Source),
        }
    }
    if start != 1
        || end != 1
        || kinds[usize::from(QueryAttribute::Type.code())] != 1
        || kinds[usize::from(QueryAttribute::Flags.code())] != 1
        || (if matches!(profile, Profile::Relational) && family == QueryFamily::Select {
            let tables = kinds[usize::from(QueryAttribute::Table.code())];
            let joins = kinds[usize::from(QueryAttribute::Join.code())];
            let star = target_flags.is_some_and(|flags| flags & STAR != 0);
            (tables == 0 && (joins != 0 || star)) || (columns == 0 && !star)
        } else if matches!(profile, Profile::Complete | Profile::Relational) {
            let tables = kinds[usize::from(QueryAttribute::Table.code())];
            let star = target_flags.is_some_and(|flags| flags & STAR != 0);
            tables > 1
                || (tables == 0 && (family != QueryFamily::Select || star))
                || (columns == 0 && !star)
                || (family == QueryFamily::Delete && star != (columns == 0))
        } else {
            kinds[usize::from(QueryAttribute::Table.code())] != 1 || columns == 0
        })
        || kinds[usize::from(QueryAttribute::Where.code())] > 1
        || kinds[usize::from(QueryAttribute::Having.code())] > 1
    {
        return Err(QueryCreationError::Source);
    }
    // Old expression leaves are inert too. Observe the real one-table source;
    // do not infer field binding or reject unrelated preserved source columns.
    if matches!(profile, Profile::Relational) && family == QueryFamily::Select {
        relations::qualify(image, &saved, budget, cancelled)?;
    } else if let Some(table) = table {
        drop(local_source::capture(
            image,
            table,
            local_source::ProjectionPolicy::StoredMetadata,
            std::iter::empty(),
            budget,
            cancelled,
        )?);
    } else if !matches!(profile, Profile::Complete | Profile::Relational)
        || family != QueryFamily::Select
    {
        return Err(QueryCreationError::Source);
    }
    Ok(Target {
        native_id: origin.native_id(),
        catalog_slot: usize::from(origin.slot()),
        fragments: saved.rows().len(),
        family,
    })
}

pub(super) fn object_id(schema: &TableSchema, row: &[u8]) -> Result<i32, QueryCreationError> {
    let field = schema
        .columns()
        .iter()
        .find(|column| column.name() == "ObjectId")
        .ok_or(QueryCreationError::Source)?;
    let start = COLUMN_COUNT_BYTES + field.field.offset;
    let bytes = row
        .get(start..start + size_of::<i32>())
        .ok_or(QueryCreationError::Source)?;
    Ok(i32::from_le_bytes(
        bytes.try_into().map_err(|_| QueryCreationError::Source)?,
    ))
}

pub(super) fn update_span(
    schema: &TableSchema,
    row: &[u8],
    budget: &mut ResourceBudget,
) -> Result<(Range<usize>, usize, u8), QueryCreationError> {
    let frame = record_layout::parse(row, schema, budget)?;
    let field = schema
        .columns()
        .iter()
        .find(|column| column.name() == "DateUpdate")
        .ok_or(QueryCreationError::Source)?;
    let start = COLUMN_COUNT_BYTES + field.field.offset;
    let end = start
        .checked_add(DATE_TIME_BYTES)
        .ok_or(QueryCreationError::Source)?;
    let mask = frame.mask_start + field.number() / MASK_BITS;
    if end > frame.data_end || row.get(mask).is_none() {
        return Err(QueryCreationError::Source);
    }
    Ok((start..end, mask, 1 << (field.number() % MASK_BITS)))
}

fn no_payload(row: &SavedQueryRow) -> bool {
    row.expression().is_none()
        && row.name1().is_none()
        && row.name2().is_none()
        && row.extra().is_none()
}

fn zero_flag(row: &SavedQueryRow) -> bool {
    row.flag().is_none_or(|value| value == 0)
}

pub(super) fn flags_span(
    schema: &TableSchema,
    row: &[u8],
    budget: &mut ResourceBudget,
) -> Result<Range<usize>, QueryCreationError> {
    let frame = record_layout::parse(row, schema, budget)?;
    let field = schema
        .columns()
        .iter()
        .find(|column| column.name() == "Flags")
        .ok_or(QueryCreationError::Source)?;
    let start = COLUMN_COUNT_BYTES + field.field.offset;
    let end = start
        .checked_add(size_of::<i32>())
        .ok_or(QueryCreationError::Source)?;
    if end > frame.data_end {
        return Err(QueryCreationError::Source);
    }
    Ok(start..end)
}

fn parameter(row: &SavedQueryRow) -> Result<(), QueryCreationError> {
    let tag = row.flag().ok_or(QueryCreationError::Source)?;
    // Native stored TEXT accepts an absent or zero length as unspecified.
    // Other families have no Extra payload; a positive TEXT length is retained.
    let length = match (tag, row.extra()) {
        (tag, None | Some(0)) if tag == i16::from(SHORT_TEXT) => None,
        (tag, Some(length)) if tag == i16::from(SHORT_TEXT) && length > 0 => {
            Some(u32::try_from(length).map_err(|_| QueryCreationError::Source)?)
        }
        (_, None) => None,
        _ => return Err(QueryCreationError::Source),
    };
    let tag = u16::try_from(tag).map_err(|_| QueryCreationError::Source)?;
    SelectQueryParameterType::from_native_tag(tag, length).ok_or(QueryCreationError::Source)?;
    Ok(())
}

fn complete_row(row: &SavedQueryRow, family: QueryFamily) -> Result<(), QueryCreationError> {
    if family == QueryFamily::Select
        && matches!(
            row.attribute(),
            Some(
                QueryAttribute::Column
                    | QueryAttribute::Where
                    | QueryAttribute::GroupBy
                    | QueryAttribute::Having
                    | QueryAttribute::OrderBy
            )
        )
    {
        return read_payload(row);
    }

    let expression = row.expression().is_some_and(|value| !value.is_empty());
    let no_names = row.name1().is_none() && row.name2().is_none();
    let ordinary = zero_flag(row) && row.extra().is_none();
    let accepted = match row.attribute() {
        Some(QueryAttribute::Start | QueryAttribute::End) => no_payload(row) && zero_flag(row),
        Some(QueryAttribute::Type) => no_payload(row),
        Some(QueryAttribute::Parameter) => true, // The shared strict parameter guard runs below.
        Some(QueryAttribute::Flags) => {
            let flags = row.flag().ok_or(QueryCreationError::Source)?;
            let payload =
                row.expression().is_none() && row.name2().is_none() && row.extra().is_none();
            match family {
                QueryFamily::Select => {
                    payload
                        && flags & !SUPPORTED_FLAGS == 0
                        && flags & (DISTINCT | DISTINCT_ROW) != (DISTINCT | DISTINCT_ROW)
                        && (flags & PERCENT == 0 || flags & TOP != 0)
                        && if flags & TOP != 0 {
                            row.name1()
                                .is_some_and(|value| value.parse::<u32>().is_ok())
                        } else {
                            row.name1().is_none()
                        }
                }
                QueryFamily::Update => payload && zero_flag(row) && row.name1().is_none(),
                QueryFamily::Delete => {
                    payload && flags & !(STAR | DISTINCT_ROW) == 0 && row.name1().is_none()
                }
            }
        }
        Some(QueryAttribute::Table) => {
            ordinary
                && row.expression().is_none()
                && row.name1().is_some_and(|value| !value.is_empty())
                && row.name2().is_none_or(|value| !value.is_empty())
        }
        Some(QueryAttribute::Column) => {
            ordinary
                && expression
                && match family {
                    QueryFamily::Select => false,
                    QueryFamily::Update => {
                        row.name1().is_none() && row.name2().is_some_and(|value| !value.is_empty())
                    }
                    QueryFamily::Delete => no_names,
                }
        }
        Some(QueryAttribute::Where | QueryAttribute::GroupBy | QueryAttribute::Having) => {
            ordinary && expression && no_names
        }
        Some(QueryAttribute::OrderBy) => false,
        _ => false,
    };
    if accepted {
        Ok(())
    } else {
        Err(QueryCreationError::Source)
    }
}

fn read_payload(row: &SavedQueryRow) -> Result<(), QueryCreationError> {
    let clause = match row.attribute() {
        Some(QueryAttribute::Column) => false,
        Some(
            QueryAttribute::Where
            | QueryAttribute::GroupBy
            | QueryAttribute::Having
            | QueryAttribute::OrderBy,
        ) => true,
        _ => return Ok(()),
    };

    if !zero_flag(row)
        || row.extra().is_some()
        || row.name2().is_some()
        || row.expression().is_none_or(str::is_empty)
    {
        return Err(QueryCreationError::Source);
    }

    if clause {
        let order = row.attribute() == Some(QueryAttribute::OrderBy);
        let valid_name = if order {
            row.name1()
                .is_none_or(|name| name.eq_ignore_ascii_case("A") || name.eq_ignore_ascii_case("D"))
        } else {
            row.name1().is_none()
        };
        if !valid_name {
            return Err(QueryCreationError::Source);
        }
    }

    Ok(())
}
