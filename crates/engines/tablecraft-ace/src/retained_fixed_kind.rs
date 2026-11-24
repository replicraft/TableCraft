//! Exact heterogeneous fixed descriptors, without native write authority.
use crate::{
    NativeFixedScalarKind,
    format::data_type::{CURRENCY, GUID, INT32},
};
use tablecraft_core::values::Value;
use tablecraft_schema::ScalarType;

/// Closed retained multi-column fixed carrier language.
/// Each consuming native plan independently verifies actual field metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRetainedFixedKind {
    /// Ordinary signed four-byte native LONG.
    Int32,
    /// Exact eight-byte scaled Currency.
    Currency,
    /// Existing Byte/Integer/Large Number/Single/Double/legacy DateTime carrier.
    Scalar(NativeFixedScalarKind),
    /// Canonical GUID carrier with native mixed-endian storage.
    Guid,
}

impl NativeRetainedFixedKind {
    /// Exact native field tag; Rust discriminants are never serialized.
    pub const fn native_type(self) -> u8 {
        match self {
            Self::Int32 => INT32,
            Self::Currency => CURRENCY,
            Self::Scalar(kind) => kind.native_type(),
            Self::Guid => GUID,
        }
    }

    /// Map a captured scalar declaration into this closed data language.
    /// Actual native fixed layout and field identity remain consuming checks.
    pub const fn from_scalar_type(kind: ScalarType) -> Option<Self> {
        match kind {
            ScalarType::Int32 => Some(Self::Int32),
            ScalarType::Currency => Some(Self::Currency),
            ScalarType::Guid => Some(Self::Guid),
            ScalarType::Byte => Some(Self::Scalar(NativeFixedScalarKind::Byte)),
            ScalarType::Int16 => Some(Self::Scalar(NativeFixedScalarKind::Int16)),
            ScalarType::Int64 => Some(Self::Scalar(NativeFixedScalarKind::Int64)),
            ScalarType::Single => Some(Self::Scalar(NativeFixedScalarKind::Single)),
            ScalarType::Double => Some(Self::Scalar(NativeFixedScalarKind::Double)),
            ScalarType::DateTime => Some(Self::Scalar(NativeFixedScalarKind::DateTime)),
            _ => None,
        }
    }

    pub(crate) const fn from_native_type(native: u8) -> Option<Self> {
        match native {
            INT32 => Some(Self::Int32),
            CURRENCY => Some(Self::Currency),
            GUID => Some(Self::Guid),
            _ => match NativeFixedScalarKind::from_native_type(native) {
                Some(kind) => Some(Self::Scalar(kind)),
                None => None,
            },
        }
    }

    pub(crate) fn accepts(self, value: &Value) -> bool {
        match (self, value) {
            (_, Value::Null)
            | (Self::Int32, Value::Int32(_))
            | (Self::Currency, Value::Currency(_))
            | (Self::Guid, Value::Guid(_)) => true,
            (Self::Scalar(kind), value) => kind.accepts(value),
            _ => false,
        }
    }
}
