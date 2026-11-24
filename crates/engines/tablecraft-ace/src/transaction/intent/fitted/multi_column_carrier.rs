//! TCNI29 composes actual fixed carriers without widening older dialects.
use super::{
    carrier::{self, Borrowed, CURRENCY, Encoded, INT32, NULL},
    fixed_scalar_carrier::{self, BYTE, DATE, DOUBLE, INT16, INT64, SINGLE},
    model::Family,
    wide_value_carrier::{self, GUID},
};
use crate::transaction::intent::NativeIntentError;
use tablecraft_core::{limits::ResourceBudget, values::Value};

pub(super) fn view(value: &Value, family: Family) -> Result<Encoded<'_>, NativeIntentError> {
    if family != Family::Fixed {
        return Err(NativeIntentError::InvalidRecord);
    }
    match value {
        Value::Null | Value::Int32(_) | Value::Currency(_) => {
            carrier::length_prefixed_view(value, family)
        }
        Value::Byte(_)
        | Value::Int16(_)
        | Value::Int64(_)
        | Value::Single(_)
        | Value::Double(_)
        | Value::DateTime(_) => fixed_scalar_carrier::view(value, family),
        Value::Guid(_) => wide_value_carrier::view(value, family),
        _ => Err(NativeIntentError::InvalidRecord),
    }
}

pub(super) fn parse<'a>(
    tag: u8,
    bytes: &'a [u8],
    family: Family,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Borrowed<'a>, NativeIntentError> {
    if family != Family::Fixed {
        return Err(NativeIntentError::InvalidRecord);
    }
    match tag {
        NULL | INT32 | CURRENCY => {
            carrier::length_prefixed_parse(tag, bytes, family, budget, cancelled)
        }
        BYTE | INT16 | INT64 | SINGLE | DOUBLE | DATE => {
            fixed_scalar_carrier::parse(tag, bytes, family, budget, cancelled)
        }
        GUID => wide_value_carrier::parse(tag, bytes, family, budget, cancelled),
        _ => Err(NativeIntentError::InvalidRecord),
    }
}
