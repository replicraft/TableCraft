//! Literal ordinary and relational-body transitions at an unchanged native query identity.
#[cfg(test)]
mod tests;

use super::{Source, replace_with};
use crate::fixtures::access::saved_queries::creation::{
    QueryIdentity, append_query, delete, encoded_query_fragments, local_select, local_select::Case,
    relational_select, select, update, with_constant_fragments,
};
use tablecraft_core::values::LegacyDateTime;

/// Actual independent raw body recipes, never executable SQL or production rows.
/// Names and creation dates belong to creation requests; replacement retains the catalog record.
#[derive(Clone, Copy)]
pub enum Body<'a> {
    Select(select::Request<'a>),
    /// Ordered real Table/Join roles sharing the native raw append/storage owner.
    RelationalSelect(relational_select::Request<'a>),
    Update(update::Request<'a>),
    Delete(delete::Request<'a>),
    Constant {
        destination: &'a str,
        alias: &'a str,
        value: i32,
        captured_at: LegacyDateTime,
    },
}

impl<'a> Body<'a> {
    fn destination(self) -> &'a str {
        match self {
            Self::Select(request) => request.destination,
            Self::RelationalSelect(request) => request.destination,
            Self::Update(request) => request.destination,
            Self::Delete(request) => request.destination,
            Self::Constant { destination, .. } => destination,
        }
    }
}

/// Construct the complete old family, then replace its body and family cells.
/// All bodies share the same real raw storage path; no native planner,
/// allocator or SQL parser is invoked.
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
        Body::RelationalSelect(request) => {
            let base = local_select::base(case);
            let (before, storage, native_query_id) =
                local_select::query_storage(&base, case, request.captured_at);
            let after = relational_select::with_fragments(native_query_id, request, |fragments| {
                append_query(
                    before,
                    QueryIdentity {
                        native_id: native_query_id,
                        flags: 0,
                    },
                    request.destination,
                    request.captured_at,
                    storage,
                    fragments,
                )
            });
            (after, native_query_id)
        }
        Body::Update(request) => {
            let source = update::source(case, request);
            (source.expected, source.native_query_id)
        }
        Body::Delete(request) => {
            let source = delete::source(case, request);
            (source.expected, source.native_query_id)
        }
        Body::Constant {
            destination,
            alias,
            value,
            captured_at,
        } => {
            let base = local_select::base(case);
            let (before, storage, native_query_id) =
                local_select::query_storage(&base, case, captured_at);
            let after = with_constant_fragments(native_query_id, alias, value, |fragments| {
                append_query(
                    before,
                    QueryIdentity {
                        native_id: native_query_id,
                        flags: 0,
                    },
                    destination,
                    captured_at,
                    storage,
                    fragments,
                )
            });
            (after, native_query_id)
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
        Body::Constant { alias, value, .. } => replace_with(
            before,
            native_query_id,
            Some(0),
            updated,
            |bytes, definition| {
                with_constant_fragments(native_query_id, alias, value, |fragments| {
                    encoded_query_fragments(bytes, definition, fragments)
                })
            },
        ),
        Body::Delete(request) => replace_with(
            before,
            native_query_id,
            Some(0x20),
            updated,
            |bytes, definition| {
                delete::with_fragments(native_query_id, request, |fragments| {
                    encoded_query_fragments(bytes, definition, fragments)
                })
            },
        ),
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
        Body::RelationalSelect(request) => replace_with(
            before,
            native_query_id,
            Some(0),
            updated,
            |bytes, definition| {
                relational_select::with_fragments(native_query_id, request, |fragments| {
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

/// Set one selected boundary's literal Flag, retaining every other raw cell.
/// This deliberately creates readable unknown metadata for target-admission tests.
pub fn set_boundary_flag(bytes: &mut [u8], native_query_id: i32, end_boundary: bool, flag: i16) {
    let storage = super::memo::query_storage(bytes);
    let page = storage.data * 4096;
    let count = usize::from(u16::from_le_bytes(
        bytes[page + 12..page + 14].try_into().unwrap(),
    ));
    let attribute = if end_boundary { 255 } else { 0 };
    let mut end = page + 4096;
    let mut found = false;
    for slot in 0..count {
        let directory = page + 14 + 2 * slot;
        let start = page
            + usize::from(u16::from_le_bytes(
                bytes[directory..directory + 2].try_into().unwrap(),
            ));
        if i32::from_le_bytes(bytes[start + 2..start + 6].try_into().unwrap()) == native_query_id
            && bytes[start + 6] == attribute
        {
            assert!(!found, "duplicate boundary in raw fixture");
            bytes[start + 7..start + 9].copy_from_slice(&flag.to_le_bytes());
            bytes[end - 1] |= 0x40;
            found = true;
        }
        end = start;
    }
    assert!(found, "selected boundary in raw fixture");
}
