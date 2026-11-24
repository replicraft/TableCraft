//! Inert one-source SELECT declaration leaves; no SQL parser or executable AST.
pub(crate) mod clauses;
mod declaration;
mod parameter;
pub(crate) mod validation;
#[cfg(feature = "ace16-create")]
pub(crate) mod view;
pub use declaration::NativeSelectQueryDeclaration;

use crate::{LocalSelectField, NativeLocalSelectProjection};

/// One written local source, distinct from an external or named-query source.
#[derive(Clone, Copy)]
pub struct SelectQuerySource<'a> {
    /// Local table name.
    pub table: &'a str,
    /// Optional source alias.
    pub alias: Option<&'a str>,
}

/// Native SELECT membership modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectQueryDistinct {
    /// Preserve all selected rows.
    All,
    /// Distinct selected values.
    Distinct,
    /// Native DISTINCTROW behavior.
    DistinctRow,
}

/// Explicit TOP metadata; query execution admission is a separate consumer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectQueryTop {
    /// Written nonnegative count, including representable zero.
    pub count: u32,
    /// Whether the count is a percentage.
    pub percent: bool,
}

/// Closed SELECT flag declaration; native implementation owns bit encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectQueryPredicate {
    /// Membership modifier.
    pub distinct: SelectQueryDistinct,
    /// Optional explicit TOP declaration.
    pub top: Option<SelectQueryTop>,
}

/// Role-scoped projection metadata, without native record or flag authority.
#[derive(Clone, Copy)]
pub enum SelectQueryProjection<'a> {
    /// A metadata-bound direct source field.
    Field(LocalSelectField<'a>),
    /// A dynamic wildcard, never expanded into the current source schema.
    Wildcard {
        /// Optional written source qualifier.
        qualifier: Option<&'a str>,
    },
    /// Inert native expression text; SQL validation belongs to the adapter.
    Expression {
        /// Projection expression, without an alias suffix.
        expression: &'a str,
        /// Optional result alias.
        alias: Option<&'a str>,
    },
}

/// Parameter-context families with a qualified native reconstruction mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectQueryParameterType {
    /// Dynamic VALUE carrier.
    Value,
    /// Boolean carrier.
    Boolean,
    /// Unsigned byte carrier.
    Byte,
    /// Signed 16-bit integer carrier.
    Int16,
    /// Signed 32-bit integer carrier.
    Int32,
    /// Exact scaled Currency carrier.
    Currency,
    /// Finite single precision carrier.
    Single,
    /// Finite double precision carrier.
    Double,
    /// Legacy native DATE carrier.
    DateTime,
    /// Short binary declaration family.
    Binary,
    /// Text with an optional explicit positive character length.
    Text {
        /// None preserves native TEXT without a declared length.
        length: Option<u32>,
    },
    /// Long binary declaration family.
    LongBinary,
    /// GUID carrier.
    Guid,
}

/// One ordered logical prompt and its native-qualified declaration family.
#[derive(Clone, Copy)]
pub struct SelectQueryParameter<'a> {
    /// Logical literal prompt, without native bracket framing.
    pub name: &'a str,
    /// Explicit declaration family.
    pub data_type: SelectQueryParameterType,
}

/// One explicit native sort leaf, separate from projection visibility.
#[derive(Clone, Copy)]
pub struct SelectQuerySort<'a> {
    /// Inert sort expression.
    pub expression: &'a str,
    /// Native descending direction; false is the NULL ascending representation.
    pub descending: bool,
}

/// Borrowed clauses captured atomically into an immutable native definition.
#[derive(Clone, Copy)]
pub struct SelectQuerySpec<'a> {
    /// Exactly one local source.
    pub source: SelectQuerySource<'a>,
    /// Closed membership and TOP declaration.
    pub predicate: SelectQueryPredicate,
    /// Ordered explicit parameters.
    pub parameters: &'a [SelectQueryParameter<'a>],
    /// Ordered projections; wildcards retain their written position.
    pub projections: &'a [SelectQueryProjection<'a>],
    /// Optional WHERE expression.
    pub selection: Option<&'a str>,
    /// Ordered grouping expressions, including hidden QBE keys.
    pub group_by: &'a [&'a str],
    /// Optional HAVING expression.
    pub having: Option<&'a str>,
    /// Ordered sort expressions, including hidden QBE keys.
    pub order_by: &'a [SelectQuerySort<'a>],
}

/// Owned projection leaves; direct metadata identity remains independently proved.
pub enum NativeSelectQueryProjection {
    /// A direct field or wildcard with the existing typed component owner.
    Source(NativeLocalSelectProjection),
    /// An inert expression and optional result alias.
    Expression {
        /// Complete native projection expression.
        expression: String,
        /// Optional output name.
        alias: Option<String>,
    },
}

impl NativeSelectQueryProjection {
    /// The direct field/wildcard components, absent for computed metadata.
    pub fn source(&self) -> Option<&NativeLocalSelectProjection> {
        match self {
            Self::Source(source) => Some(source),
            Self::Expression { .. } => None,
        }
    }

    /// Optional output name, without inventing headings.
    pub fn alias(&self) -> Option<&str> {
        match self {
            Self::Source(source) => source.alias(),
            Self::Expression { alias, .. } => alias.as_deref(),
        }
    }
}

/// Owned ordered logical parameter metadata.
pub struct NativeSelectQueryParameter {
    pub(crate) name: String,
    pub(crate) data_type: SelectQueryParameterType,
}

impl NativeSelectQueryParameter {
    /// Logical prompt without storage framing.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Native-qualified declaration family.
    pub const fn data_type(&self) -> SelectQueryParameterType {
        self.data_type
    }
}

/// Owned ordered sort metadata.
pub struct NativeSelectQuerySort {
    pub(crate) expression: String,
    pub(crate) descending: bool,
}

impl NativeSelectQuerySort {
    /// Inert sort expression.
    pub fn expression(&self) -> &str {
        &self.expression
    }

    /// Whether native descending direction is declared.
    pub const fn descending(&self) -> bool {
        self.descending
    }
}
