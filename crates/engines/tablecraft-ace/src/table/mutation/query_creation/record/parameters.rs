//! One actual parameter-row emitter shared by SELECT and UPDATE recipes.
use super::super::memo::Memo;
use super::{Cell, encode, ordinal};
use crate::{
    NativeSelectQueryParameter, QueryAttribute, QueryCreationError, SelectQueryParameterType,
    TableSchema, encode_query_parameter_prompt,
    format::data_type,
    header::check,
    queries::{creation::declaration::prompt_error, select_flags::VALUE_PARAMETER},
};
use tablecraft_core::limits::ResourceBudget;

pub(super) fn append(
    schema: &TableSchema,
    native_id: i32,
    parameters: &[NativeSelectQueryParameter],
    memo: &mut Memo<'_>,
    rows: &mut Vec<Vec<u8>>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    for (position, parameter) in parameters.iter().enumerate() {
        check(budget, cancelled)?;
        let order = ordinal(position)?;
        let prompt = encode_query_parameter_prompt(parameter.name(), budget, cancelled)
            .map_err(prompt_error)?;
        let (flag, extra) = match parameter.data_type() {
            SelectQueryParameterType::Value => (VALUE_PARAMETER, None),
            SelectQueryParameterType::Boolean => (i16::from(data_type::BOOLEAN), None),
            SelectQueryParameterType::Byte => (i16::from(data_type::BYTE), None),
            SelectQueryParameterType::Int16 => (i16::from(data_type::INT16), None),
            SelectQueryParameterType::Int32 => (i16::from(data_type::INT32), None),
            SelectQueryParameterType::Currency => (i16::from(data_type::CURRENCY), None),
            SelectQueryParameterType::Single => (i16::from(data_type::SINGLE), None),
            SelectQueryParameterType::Double => (i16::from(data_type::DOUBLE), None),
            SelectQueryParameterType::DateTime => (i16::from(data_type::DATE_TIME), None),
            SelectQueryParameterType::Binary => (i16::from(data_type::SHORT_BINARY), None),
            SelectQueryParameterType::Text { length } => (i16::from(data_type::SHORT_TEXT), length),
            SelectQueryParameterType::LongBinary => (i16::from(data_type::OLE), None),
            SelectQueryParameterType::Guid => (i16::from(data_type::GUID), None),
        };
        let extra = extra
            .map(i32::try_from)
            .transpose()
            .map_err(|_| QueryCreationError::Definition)?;
        rows.push(encode(
            schema,
            Some(memo),
            |name| match name {
                "ObjectId" => Cell::Long(native_id),
                "Attribute" => Cell::Byte(QueryAttribute::Parameter.code()),
                "Order" => Cell::Binary(&order),
                "Flag" => Cell::Short(flag),
                "LvExtra" => extra.map_or(Cell::Null, Cell::Long),
                "Name1" => Cell::Text(&prompt),
                _ => Cell::Null,
            },
            budget,
            cancelled,
        )?);
    }

    Ok(())
}
