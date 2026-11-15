//! Literal SELECT/UPDATE family transitions at an unchanged native identity.
#[cfg(test)]
mod tests;

use super::{Source, replace_with};
use crate::fixtures::access::saved_queries::creation::{
    encoded_query_fragments, local_select::Case, select, update,
};
use tablecraft_core::values::LegacyDateTime;

/// The two actual independent raw body recipes, not executable SQL or rows
/// supplied by a production writer. Name/creation date belong to each creation
/// request only; replacement always retains the target catalog record.
#[derive(Clone, Copy)]
pub enum Body<'a> {
    Select(select::Request<'a>),
    Update(update::Request<'a>),
}

impl<'a> Body<'a> {
    fn destination(self) -> &'a str {
        match self {
            Self::Select(request) => request.destination,
            Self::Update(request) => request.destination,
        }
    }
}

/// Construct the complete old family, then replace its body and family cells.
/// All three transitions SELECT→UPDATE, UPDATE→UPDATE and UPDATE→SELECT use this
/// same raw storage path; no native planner/allocator or SQL parser is invoked.
pub fn source(
    case: Case,
    previous: Body<'_>,
    replacement: Body<'_>,
    updated: LegacyDateTime,
) -> Source {
    assert_eq!(previous.destination(), replacement.destination());
    let (before, native_query_id) = match previous {
        Body::Select(request) => {
            let source = select::source(case, request);
            (source.expected, source.native_query_id)
        }
        Body::Update(request) => {
            let source = update::source(case, request);
            (source.expected, source.native_query_id)
        }
    };
    let expected = after(&before, native_query_id, replacement, updated);
    Source {
        before,
        expected,
        native_query_id,
    }
}

/// Cumulative replacement preserves old external Memo storage/maps/EOF and
/// unrelated records. captured_at in the replacement recipe cannot change either
/// catalog date: DateCreate is retained, DateUpdate uses only `updated`.
pub fn after(
    before: &[u8],
    native_query_id: i32,
    replacement: Body<'_>,
    updated: LegacyDateTime,
) -> Vec<u8> {
    match replacement {
        Body::Select(request) => replace_with(
            before,
            native_query_id,
            Some(0),
            updated,
            |bytes, definition| {
                select::with_fragments(native_query_id, request, |fragments| {
                    encoded_query_fragments(bytes, definition, fragments)
                })
            },
        ),
        Body::Update(request) => replace_with(
            before,
            native_query_id,
            Some(0x30),
            updated,
            |bytes, definition| {
                update::with_fragments(native_query_id, request, |fragments| {
                    encoded_query_fragments(bytes, definition, fragments)
                })
            },
        ),
    }
}
