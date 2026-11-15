//! Inert direct-field/wildcard declaration data shared with semantic originals.
#[cfg(feature = "ace16-create")]
use crate::{QueryCreationError, header::check, identifier};
#[cfg(feature = "ace16-create")]
use arrayvec::ArrayString;
#[cfg(feature = "ace16-create")]
use std::fmt::Write;
#[cfg(feature = "ace16-create")]
use tablecraft_core::limits::{Resource, ResourceBudget};

#[cfg(feature = "ace16-create")]
const REFERENCE_BYTES: usize =
    2 * identifier::MAX_NAME_UNITS * char::MAX.len_utf8() + "[].[]".len();

/// Borrowed direct-field components; neither a field binding nor source authority.
#[derive(Clone, Copy)]
pub struct LocalSelectField<'a> {
    /// Written direct source field name, distinct from a wildcard.
    pub name: &'a str,
    /// Optional written table or declared source alias.
    pub qualifier: Option<&'a str>,
    /// Optional destination result-column alias.
    pub alias: Option<&'a str>,
}

/// A wildcard remains its own stored projection, never a current field expansion.
#[derive(Clone, Copy)]
pub enum LocalSelectProjection<'a> {
    /// One named source field with an optional result alias.
    Field(LocalSelectField<'a>),
    /// Dynamic source membership, retained as a native wildcard expression.
    /// The qualifier must name the written source or its declared alias.
    Wildcard {
        /// Optional written source or source-alias qualifier.
        qualifier: Option<&'a str>,
    },
}

/// Explicit persisted projection kind; constructing data grants no native authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeLocalSelectProjectionKind {
    /// A directly named field with an actual native column identity.
    Field,
    /// A dynamic wildcard without a captured field identity.
    Wildcard,
}

enum Body {
    Field { name: String, alias: Option<String> },
    Wildcard,
}

/// Owned inert projection components; native construction rechecks actual metadata.
pub struct NativeLocalSelectProjection {
    body: Body,
    qualifier: Option<String>,
}

impl NativeLocalSelectProjection {
    /// Stored projection kind, independent of any source binding.
    pub const fn kind(&self) -> NativeLocalSelectProjectionKind {
        match self.body {
            Body::Field { .. } => NativeLocalSelectProjectionKind::Field,
            Body::Wildcard => NativeLocalSelectProjectionKind::Wildcard,
        }
    }

    /// Written field name, absent for a wildcard.
    pub fn name(&self) -> Option<&str> {
        match &self.body {
            Body::Field { name, .. } => Some(name),
            Body::Wildcard => None,
        }
    }

    /// Optional written source qualifier.
    pub fn qualifier(&self) -> Option<&str> {
        self.qualifier.as_deref()
    }

    /// Optional result alias, absent for a wildcard.
    pub fn alias(&self) -> Option<&str> {
        match &self.body {
            Body::Field { alias, .. } => alias.as_deref(),
            Body::Wildcard => None,
        }
    }

    pub(crate) fn field(name: String, qualifier: Option<String>, alias: Option<String>) -> Self {
        Self {
            body: Body::Field { name, alias },
            qualifier,
        }
    }

    pub(crate) fn wildcard(qualifier: Option<String>) -> Self {
        Self {
            body: Body::Wildcard,
            qualifier,
        }
    }

    #[cfg(feature = "ace16-create")]
    pub(crate) fn as_input(&self) -> LocalSelectProjection<'_> {
        match &self.body {
            Body::Field { name, alias } => LocalSelectProjection::Field(LocalSelectField {
                name,
                qualifier: self.qualifier(),
                alias: alias.as_deref(),
            }),
            Body::Wildcard => LocalSelectProjection::Wildcard {
                qualifier: self.qualifier(),
            },
        }
    }

    /// This emitter handles only typed, validated components, with no general
    /// SQL expression input. The adapter separately checks its SQL-owner model.
    #[cfg(feature = "ace16-create")]
    pub(crate) fn reference(
        &self,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<ArrayString<REFERENCE_BYTES>, QueryCreationError> {
        check(budget, cancelled)?;
        let length =
            self.name().map_or(1, str::len) + self.qualifier().map_or(0, str::len) + "[].[]".len();
        budget.charge(Resource::Steps, length as u64)?;
        let mut text = ArrayString::new();
        if let Some(qualifier) = &self.qualifier {
            write!(text, "[{qualifier}].").map_err(|_| QueryCreationError::Definition)?;
        }
        match &self.body {
            Body::Field { name, .. } => write!(text, "[{name}]"),
            Body::Wildcard => text.write_char('*'),
        }
        .map_err(|_| QueryCreationError::Definition)?;
        Ok(text)
    }
}
