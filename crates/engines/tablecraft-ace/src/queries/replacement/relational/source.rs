//! Actual source facts retain absence and single/relational identities distinctly.
use crate::{
    NativeRelationalProjectionBinding, NativeRelationalSourceObservation,
    queries::{
        creation::source_identity::QuerySourceIdentity,
        relational_select::source_identity::CapturedSources,
    },
};

/// Borrowed observations from a complete independently proved replacement.
/// These are data, never native source certificates or replay authority.
#[derive(Clone, Copy)]
pub enum NativeQueryRelationalReplacementSources<'a> {
    /// A genuine source-free body has no physical table identity.
    SourceFree,
    /// One actual physical local source under the existing scalar declaration.
    Single {
        /// Actual signed native catalog ID, without a sentinel convention.
        native_id: i32,
        /// Actual qualified TDEF page.
        definition_page: u32,
        /// Actual native column identities observed by the scalar declaration.
        projected_native_numbers: &'a [Option<u16>],
    },
    /// Every ordered source occurrence, including repeated physical tables.
    Relational {
        /// Actual native table ID/TDEF facts for all source occurrences.
        occurrences: &'a [NativeRelationalSourceObservation],
        /// Direct field occurrence/native-number facts; other outputs are absent.
        projected_native_bindings: &'a [Option<NativeRelationalProjectionBinding>],
    },
}

pub(crate) enum SourceFacts {
    SourceFree,
    Single(QuerySourceIdentity),
    Relational(CapturedSources),
}

impl SourceFacts {
    pub(crate) fn from_ordinary(value: Option<QuerySourceIdentity>) -> Self {
        match value {
            Some(value) => Self::Single(value),
            None => Self::SourceFree,
        }
    }

    pub(crate) fn borrowed(&self) -> NativeQueryRelationalReplacementSources<'_> {
        match self {
            Self::SourceFree => NativeQueryRelationalReplacementSources::SourceFree,
            Self::Single(source) => NativeQueryRelationalReplacementSources::Single {
                native_id: source.native_id,
                definition_page: source.definition,
                projected_native_numbers: &source.numbers,
            },
            Self::Relational(source) => NativeQueryRelationalReplacementSources::Relational {
                occurrences: &source.occurrences,
                projected_native_bindings: &source.projections,
            },
        }
    }
}
