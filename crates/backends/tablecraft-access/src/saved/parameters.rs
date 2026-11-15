use super::{SavedSelectError, context::Context};
use tablecraft_ace::{
    QueryAttribute, QueryParameterPromptError, SavedQueryRow, decode_query_parameter_prompt,
};
use tablecraft_core::limits::Resource;
use tablecraft_sql::query::{DataType, Parameter};

// Match the existing owned SQL parser's declaration ceiling, not a claim about
// every native engine/provider's parameter limit.
pub(super) const MAX_DECLARATIONS: usize = 255;
const VALUE: i16 = 0;
const BOOLEAN: i16 = 1;
const BYTE: i16 = 2;
const SHORT: i16 = 3;
const LONG: i16 = 4;
const CURRENCY: i16 = 5;
const SINGLE: i16 = 6;
const DOUBLE: i16 = 7;
const DATE_TIME: i16 = 8;
const BINARY: i16 = 9;
const TEXT: i16 = 10;
const LONG_BINARY: i16 = 11;
const GUID: i16 = 15;

pub(super) fn read(
    rows: &[&SavedQueryRow],
    count: usize,
    context: &mut Context<'_>,
) -> Result<Vec<Parameter>, SavedSelectError> {
    let mut result: Vec<Parameter> = context.reserve(count)?;
    for &row in rows {
        context.check()?;
        if row.attribute() != Some(QueryAttribute::Parameter) {
            continue;
        }
        let name = row.name1().ok_or(SavedSelectError::InvalidMetadata)?;
        let name = decode_query_parameter_prompt(name, context.budget, context.cancelled).map_err(
            |error| match error {
                QueryParameterPromptError::Invalid
                | QueryParameterPromptError::RuntimeReference => SavedSelectError::Unsupported,
                QueryParameterPromptError::Cancelled => SavedSelectError::Cancelled,
                QueryParameterPromptError::Limit(error) => SavedSelectError::Limit(error),
                QueryParameterPromptError::Allocation => SavedSelectError::Allocation,
            },
        )?;
        // Use the same ASCII-insensitive/otherwise-exact spelling policy as
        // owned query binding. Retain Unicode; do not normalize or approximate
        // native NLS identity, or interpret qualified Forms!/control syntax.
        for before in &result {
            context.check()?;
            context.budget.charge(
                Resource::Steps,
                (name.len() + before.name.as_str().len()) as u64,
            )?;
            if before.name.as_str().eq_ignore_ascii_case(name) {
                return Err(SavedSelectError::InvalidMetadata);
            }
        }
        let flag = row.flag().ok_or(SavedSelectError::InvalidMetadata)?;
        let type_name = match flag {
            VALUE => "VALUE",
            BOOLEAN => "BIT",
            BYTE => "BYTE",
            SHORT => "SHORT",
            LONG => "LONG",
            CURRENCY => "CURRENCY",
            SINGLE => "IEEESINGLE",
            DOUBLE => "IEEEDOUBLE",
            DATE_TIME => "DATETIME",
            BINARY => "BINARY",
            TEXT => "TEXT",
            LONG_BINARY => "LONGBINARY",
            GUID => "GUID",
            _ => return Err(SavedSelectError::Unsupported),
        };
        let length = match (flag, row.extra()) {
            (TEXT, None | Some(0)) => None,
            (TEXT, Some(length)) if length > 0 => Some(length as u32),
            (_, None) => None,
            _ => return Err(SavedSelectError::Unsupported),
        };
        let name = context.parameter_name(name)?;
        let name_type = context.text(&[type_name])?;
        let mut arguments = context.reserve(usize::from(length.is_some()))?;
        if let Some(length) = length {
            context.syntax(length.ilog10() as usize + "0()".len())?;
            arguments.push(length);
        }
        result.push(Parameter {
            name,
            data_type: DataType {
                name: name_type,
                arguments,
            },
        });
    }
    context.check()?;
    Ok(result)
}
