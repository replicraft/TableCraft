//! UPDATE role validation is separate from retrieval-family admission.
use crate::saved::{
    SavedReadError as E,
    context::Context,
    fragments::{QUERY_FAMILY_MASK, expression, no_payload, unique, zero_flag},
    parameters::MAX_DECLARATIONS,
    relations::{MAX_JOIN_PARTS, MAX_SOURCES, Relations},
};
use tablecraft_ace::{QueryAttribute as A, SavedQueryDefinition, SavedQueryRow};
use tablecraft_core::limits::Resource;

const UPDATE_FAMILY: u32 = 0x30;
const UPDATE_TYPE: i16 = 4;

pub(super) struct Fragments<'a> {
    pub relations: Relations<'a>,
    pub assignments: usize,
    pub parameters: usize,
    pub selection: Option<&'a SavedQueryRow>,
}

pub(super) fn validate<'a>(
    definition: &'a SavedQueryDefinition,
    rows: &[&'a SavedQueryRow],
    context: &mut Context<'_>,
) -> Result<Fragments<'a>, E> {
    if definition.origin().flags() & QUERY_FAMILY_MASK != UPDATE_FAMILY {
        return Err(E::Unsupported);
    }
    let mut result = Fragments {
        relations: Relations::default(),
        assignments: 0,
        parameters: 0,
        selection: None,
    };
    let (mut start, mut end, mut kind, mut flags) = (None, None, None, None);
    for &row in rows {
        context.check()?;
        context.budget.charge(Resource::Rows, 1)?;
        if row.extra().is_some() && row.attribute() != Some(A::Parameter) {
            return Err(E::Unsupported);
        }
        match row.attribute() {
            Some(A::Start | A::End) => {
                no_payload(row)?;
                zero_flag(row)?;
                if row.attribute() == Some(A::Start) {
                    unique(&mut start, row)?;
                } else {
                    unique(&mut end, row)?;
                }
            }
            Some(A::Type) => {
                no_payload(row)?;
                if row.flag() != Some(UPDATE_TYPE) {
                    return Err(E::InvalidMetadata);
                }
                unique(&mut kind, row)?;
            }
            Some(A::Flags) => {
                no_payload(row)?;
                zero_flag(row)?;
                unique(&mut flags, row)?;
            }
            Some(A::Parameter) => {
                if row.expression().is_some() || row.name2().is_some() {
                    return Err(E::Unsupported);
                }
                if result.parameters == MAX_DECLARATIONS {
                    return Err(E::SyntaxLimit);
                }
                result.parameters += 1;
            }
            Some(A::Table) => {
                zero_flag(row)?;
                if result.relations.table_count == MAX_SOURCES {
                    return Err(E::Unsupported);
                }
                result.relations.tables[result.relations.table_count] = Some(row);
                result.relations.table_count += 1;
            }
            Some(A::Join) => {
                expression(row)?;
                if result.relations.join_count == MAX_JOIN_PARTS {
                    return Err(E::SyntaxLimit);
                }
                result.relations.joins[result.relations.join_count] = Some(row);
                result.relations.join_count += 1;
            }
            Some(A::Column) => {
                zero_flag(row)?;
                expression(row)?;
                if row.name1().is_some() {
                    return Err(E::Unsupported);
                }
                if row.name2().is_none_or(str::is_empty) {
                    return Err(E::InvalidMetadata);
                }
                result.assignments += 1;
            }
            Some(A::Where) => {
                no_names(row)?;
                zero_flag(row)?;
                expression(row)?;
                unique(&mut result.selection, row)?;
            }
            _ => return Err(E::Unsupported),
        }
    }
    if kind.is_none() || result.relations.table_count == 0 || result.assignments == 0 {
        return Err(E::InvalidMetadata);
    }
    Ok(result)
}

fn no_names(row: &SavedQueryRow) -> Result<(), E> {
    if row.name1().is_some() || row.name2().is_some() {
        return Err(E::Unsupported);
    }
    Ok(())
}
