//! Native parameter tag interpretation shared by wire and actual target metadata.
use super::SelectQueryParameterType;
use crate::{format::data_type, queries::select_flags::VALUE_PARAMETER};

impl SelectQueryParameterType {
    pub(crate) fn from_native_tag(tag: u16, length: Option<u32>) -> Option<Self> {
        let value = match u8::try_from(tag).ok()? {
            tag if i16::from(tag) == VALUE_PARAMETER => Self::Value,
            data_type::BOOLEAN => Self::Boolean,
            data_type::BYTE => Self::Byte,
            data_type::INT16 => Self::Int16,
            data_type::INT32 => Self::Int32,
            data_type::CURRENCY => Self::Currency,
            data_type::SINGLE => Self::Single,
            data_type::DOUBLE => Self::Double,
            data_type::DATE_TIME => Self::DateTime,
            data_type::SHORT_BINARY => Self::Binary,
            data_type::SHORT_TEXT => Self::Text { length },
            data_type::OLE => Self::LongBinary,
            data_type::GUID => Self::Guid,
            _ => return None,
        };
        if length.is_some() && !matches!(value, Self::Text { .. }) {
            return None;
        }
        Some(value)
    }
}
