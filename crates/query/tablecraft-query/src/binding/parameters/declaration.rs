use super::ParameterType;
use crate::QueryError;
use tablecraft_schema::{ScalarType, TypeDescriptor};
use tablecraft_sql::query::DataType;

use ParameterDeclarationFamily as Family;

/// Semantic parameter declaration families, without concrete storage-format tags.
///
/// A family distinguishes declarations that share a runtime carrier, such as
/// Binary and LongBinary. It does not promise that a backend can persist it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterDeclarationFamily {
    /// An unconstrained VALUE declaration retaining the supplied carrier.
    Value,
    /// A Boolean parameter declaration.
    Boolean,
    /// An unsigned byte parameter declaration.
    Byte,
    /// A signed 16-bit integer parameter declaration.
    Int16,
    /// A signed 32-bit integer parameter declaration.
    Int32,
    /// A signed 64-bit integer parameter declaration.
    Int64,
    /// A single-precision floating-point parameter declaration.
    Single,
    /// A double-precision floating-point parameter declaration.
    Double,
    /// A fixed-scale Currency parameter declaration.
    Currency,
    /// A Decimal declaration with its exact precision and scale constraints.
    Decimal,
    /// A Text declaration with optional explicit character-length constraints.
    Text,
    /// A GUID parameter declaration.
    Guid,
    /// A legacy Date/Time parameter declaration.
    DateTime,
    /// An extended Date/Time parameter declaration.
    DateTimeExtended,
    /// A Binary declaration, distinct from LongBinary despite its shared carrier.
    Binary,
    /// A LongBinary declaration, distinct from Binary despite its shared carrier.
    LongBinary,
}

/// A resolved carrier and its independently qualified declaration family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedParameterDeclaration {
    parameter_type: ParameterType,
    family: Option<ParameterDeclarationFamily>,
}

impl ResolvedParameterDeclaration {
    /// The existing value-binding carrier, including exact declared constraints.
    pub fn parameter_type(self) -> ParameterType {
        self.parameter_type
    }

    /// The parameter-context family, when qualified beyond carrier compatibility.
    ///
    /// None preserves legacy carrier support without asserting declaration
    /// equivalence or persistence applicability. Consumers must not equate two
    /// unqualified declarations solely because their carriers match.
    pub fn family(self) -> Option<ParameterDeclarationFamily> {
        self.family
    }
}

/// Resolve a parameter declaration without source access or value conversion.
///
/// Existing binder aliases and constraints are retained. Long-text aliases and
/// TIMESTAMP keep their legacy carriers but have no qualified parameter family;
/// column-DDL synonym rules do not supply missing parameter-context evidence.
/// Names, declaration counts and operation budgets remain the caller's checks.
///
/// # Errors
/// Returns an error for unknown declarations, unsupported argument shapes or
/// invalid scalar constraints without reading a source or converting values.
pub fn resolve_parameter_declaration(
    data_type: &DataType,
) -> Result<ResolvedParameterDeclaration, QueryError> {
    if data_type.name == "VALUE" {
        if !data_type.arguments.is_empty() {
            return Err(QueryError::Unsupported);
        }
        return Ok(ResolvedParameterDeclaration {
            parameter_type: ParameterType::Value,
            family: Some(Family::Value),
        });
    }

    let (kind, family) = match data_type.name.as_str() {
        "BIT" | "YESNO" | "BOOLEAN" | "LOGICAL" | "LOGICAL1" => {
            (ScalarType::Boolean, Some(Family::Boolean))
        }
        "BYTE" | "TINYINT" | "INTEGER1" => (ScalarType::Byte, Some(Family::Byte)),
        "SHORT" | "SMALLINT" | "INTEGER2" => (ScalarType::Int16, Some(Family::Int16)),
        "LONG" | "LONGINTEGER" | "INTEGER" | "INT" | "INTEGER4" => {
            (ScalarType::Int32, Some(Family::Int32))
        }
        "BIGINT" | "LONGLONG" | "LARGE NUMBER" => (ScalarType::Int64, Some(Family::Int64)),
        "SINGLE" | "REAL" | "IEEESINGLE" | "FLOAT4" => (ScalarType::Single, Some(Family::Single)),
        "DOUBLE" | "FLOAT" | "IEEEDOUBLE" | "FLOAT8" | "NUMBER" => {
            (ScalarType::Double, Some(Family::Double))
        }
        "CURRENCY" | "MONEY" => (ScalarType::Currency, Some(Family::Currency)),
        "DECIMAL" | "NUMERIC" | "DEC" => (ScalarType::Decimal, Some(Family::Decimal)),
        "LONGTEXT" | "MEMO" | "LONGCHAR" | "NOTE" | "NTEXT" => (ScalarType::Text, None),
        "TEXT"
        | "CHAR"
        | "CHARACTER"
        | "VARCHAR"
        | "ALPHANUMERIC"
        | "STRING"
        | "NCHAR"
        | "CHARACTER VARYING"
        | "NATIONAL CHARACTER"
        | "NATIONAL CHAR"
        | "NATIONAL CHARACTER VARYING"
        | "NATIONAL CHAR VARYING" => (ScalarType::Text, Some(Family::Text)),
        "GUID" | "UNIQUEIDENTIFIER" => (ScalarType::Guid, Some(Family::Guid)),
        "DATETIME" | "DATE" | "TIME" => (ScalarType::DateTime, Some(Family::DateTime)),
        "TIMESTAMP" => (ScalarType::DateTime, None),
        "DATETIMEEXTENDED" => (ScalarType::DateTimeExtended, Some(Family::DateTimeExtended)),
        "BINARY" | "VARBINARY" | "BINARY VARYING" | "BIT VARYING" => {
            (ScalarType::Binary, Some(Family::Binary))
        }
        "IMAGE" | "LONGBINARY" | "GENERAL" | "OLEOBJECT" => {
            (ScalarType::Binary, Some(Family::LongBinary))
        }
        _ => return Err(QueryError::Unsupported),
    };

    let descriptor = match data_type.arguments.as_slice() {
        [] => TypeDescriptor::new(kind),
        [n] if kind == ScalarType::Text && *n > 0 => TypeDescriptor::text(*n as usize)?,
        [precision, scale] if kind == ScalarType::Decimal => {
            let precision = u8::try_from(*precision).map_err(|_| QueryError::Unsupported)?;
            let scale = u8::try_from(*scale).map_err(|_| QueryError::Unsupported)?;
            TypeDescriptor::decimal(precision, scale).map_err(|_| QueryError::Unsupported)?
        }
        _ => return Err(QueryError::Unsupported),
    };

    Ok(ResolvedParameterDeclaration {
        parameter_type: ParameterType::Scalar(descriptor),
        family,
    })
}
