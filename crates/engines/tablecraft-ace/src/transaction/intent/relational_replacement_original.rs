//! Closed TCQR4 envelope over actual data-only declaration grammars.
mod envelope;
mod payload;

use super::{NativeIntentError, binding, relational_original, select_original, update_original};
use crate::{
    InspectError, NativeRelationalProjectionBinding, NativeRelationalSourceObservation,
    QueryRelationalReplacementBody, header::check,
};
use tablecraft_core::limits::{LimitError, ResourceBudget};

pub(super) use envelope::{decode, encode};

#[derive(Debug)]
pub(super) enum Error {
    Inspect(InspectError),
    Binding(NativeIntentError),
    InvalidRecord,
    UnsupportedVersion,
}

impl From<InspectError> for Error {
    fn from(error: InspectError) -> Self {
        Self::Inspect(error)
    }
}

impl From<LimitError> for Error {
    fn from(error: LimitError) -> Self {
        Self::Inspect(error.into())
    }
}

impl From<select_original::Error> for Error {
    fn from(error: select_original::Error) -> Self {
        match error {
            select_original::Error::Inspect(error) => Self::Inspect(error),
            select_original::Error::Binding(error) => Self::Binding(error),
            select_original::Error::InvalidRecord => Self::InvalidRecord,
            select_original::Error::UnsupportedVersion => Self::UnsupportedVersion,
        }
    }
}

impl From<update_original::Error> for Error {
    fn from(error: update_original::Error) -> Self {
        match error {
            update_original::Error::Inspect(error) => Self::Inspect(error),
            update_original::Error::Binding(error) => Self::Binding(error),
            update_original::Error::InvalidRecord => Self::InvalidRecord,
            update_original::Error::UnsupportedVersion => Self::UnsupportedVersion,
        }
    }
}

impl From<relational_original::Error> for Error {
    fn from(error: relational_original::Error) -> Self {
        match error {
            relational_original::Error::Inspect(error) => Self::Inspect(error),
            relational_original::Error::Binding(error) => Self::Binding(error),
            relational_original::Error::InvalidRecord => Self::InvalidRecord,
            relational_original::Error::UnsupportedVersion => Self::UnsupportedVersion,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum SourceView<'a> {
    SourceFree,
    Single {
        native_id: i32,
        definition_page: u32,
        numbers: &'a [Option<u16>],
    },
    Relational {
        occurrences: &'a [NativeRelationalSourceObservation],
        bindings: &'a [Option<NativeRelationalProjectionBinding>],
    },
}

pub(super) enum SourceData {
    SourceFree,
    Single {
        native_id: i32,
        definition_page: u32,
        numbers: Vec<Option<u16>>,
    },
    Relational {
        occurrences: Vec<NativeRelationalSourceObservation>,
        bindings: Vec<Option<NativeRelationalProjectionBinding>>,
    },
}

impl SourceData {
    pub(super) fn borrowed(&self) -> SourceView<'_> {
        match self {
            Self::SourceFree => SourceView::SourceFree,
            Self::Single {
                native_id,
                definition_page,
                numbers,
            } => SourceView::Single {
                native_id: *native_id,
                definition_page: *definition_page,
                numbers,
            },
            Self::Relational {
                occurrences,
                bindings,
            } => SourceView::Relational {
                occurrences,
                bindings,
            },
        }
    }
}

pub(super) struct View<'a> {
    pub body: &'a QueryRelationalReplacementBody,
    pub source: SourceView<'a>,
    pub native_id: i32,
    pub before_length: u64,
    pub before_binding: &'a [u8; binding::DIGEST_BYTES],
}

pub(super) struct Data {
    pub body: QueryRelationalReplacementBody,
    pub source: SourceData,
    pub native_id: i32,
    pub before_length: u64,
    pub before_binding: [u8; binding::DIGEST_BYTES],
}

pub(super) fn validate(
    view: &View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(budget, cancelled)?;
    payload::validate(view, budget, cancelled)
}

#[cfg(test)]
mod tests;
