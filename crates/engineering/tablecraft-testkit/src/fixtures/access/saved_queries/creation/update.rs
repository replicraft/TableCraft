//! Independent literal UPDATE metadata; never a SQL parser or native writer.
use super::{Fragment, QueryIdentity, QueryStorage, append_query, local_select, memo};
use std::borrow::Cow;
use tablecraft_core::values::LegacyDateTime;

const FIRST: [u8; 4] = [0, 0, 0, 1];

/// Exact stored prompt spelling and native declaration cells.
#[derive(Clone, Copy)]
pub struct Parameter<'a> {
    pub name: &'a str,
    pub native_type: i16,
    pub length: Option<i32>,
}

/// Literal target identifier text belongs in Name2, never the SELECT alias cell.
#[derive(Clone, Copy)]
pub struct Assignment<'a> {
    pub target: &'a str,
    pub expression: &'a str,
}

/// One named source with ordered inert assignment/parameter payloads.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub destination: &'a str,
    pub table: &'a str,
    pub source_alias: Option<&'a str>,
    pub parameters: &'a [Parameter<'a>],
    pub assignments: &'a [Assignment<'a>],
    pub selection: Option<&'a str>,
    pub captured_at: LegacyDateTime,
}

pub struct Source {
    pub before: Vec<u8>,
    pub expected: Vec<u8>,
    pub native_query_id: i32,
    pub source_native_id: i32,
    pub source_definition_page: u32,
}

/// Preserve the actual local-table source cohort before any QueryDef append.
pub fn before(case: local_select::Case) -> Vec<u8> {
    local_select::base(case)
}

pub fn source(case: local_select::Case, request: Request<'_>) -> Source {
    let before = before(case);
    let (storage_before, storage, native_query_id) =
        local_select::query_storage(&before, case, request.captured_at);
    let expected = append(storage_before, native_query_id, storage, request);
    Source {
        before,
        expected,
        native_query_id,
        source_native_id: 7,
        source_definition_page: 7,
    }
}

/// Cumulative append retains real prior Memo/maps/EOF storage. The caller gives
/// the independently expected identity; no production allocator is consulted.
pub fn after(before: &[u8], native_query_id: i32, request: Request<'_>) -> Vec<u8> {
    append(
        Cow::Borrowed(before),
        native_query_id,
        memo::query_storage(before),
        request,
    )
}

fn group(object: i32, attribute: u8) -> Fragment<'static> {
    Fragment {
        object: Some(object),
        attribute: Some(attribute),
        order: Some(&FIRST),
        ..Fragment::default()
    }
}

fn orders(count: usize) -> Vec<[u8; 4]> {
    (1..=count)
        .map(|ordinal| u32::try_from(ordinal).unwrap().to_be_bytes())
        .collect()
}

fn append(
    before: Cow<'_, [u8]>,
    native_query_id: i32,
    storage: QueryStorage,
    request: Request<'_>,
) -> Vec<u8> {
    with_fragments(native_query_id, request, |fragments| {
        append_query(
            before,
            QueryIdentity {
                native_id: native_query_id,
                flags: 0x30,
            },
            request.destination,
            request.captured_at,
            storage,
            fragments,
        )
    })
}

/// Borrow the literal row recipe while order buffers remain alive. Unresolved
/// target/RHS qualifiers remain authored syntax; this fixture never binds them.
pub(super) fn with_fragments<T>(
    native_query_id: i32,
    request: Request<'_>,
    consume: impl FnOnce(&[Fragment<'_>]) -> T,
) -> T {
    assert!(!request.assignments.is_empty());
    let parameters = orders(request.parameters.len());
    let assignments = orders(request.assignments.len());
    let mut fragments = vec![
        Fragment {
            flag: Some(0),
            ..group(native_query_id, 0)
        },
        Fragment {
            flag: Some(4),
            ..group(native_query_id, 1)
        },
    ];
    for (parameter, order) in request.parameters.iter().zip(&parameters) {
        fragments.push(Fragment {
            name1: Some(parameter.name),
            flag: Some(parameter.native_type),
            extra: parameter.length,
            order: Some(order),
            ..group(native_query_id, 2)
        });
    }
    fragments.push(Fragment {
        flag: Some(0),
        ..group(native_query_id, 3)
    });
    fragments.push(Fragment {
        name1: Some(request.table),
        name2: request.source_alias,
        ..group(native_query_id, 5)
    });
    for (assignment, order) in request.assignments.iter().zip(&assignments) {
        fragments.push(Fragment {
            flag: Some(0),
            expression: Some(assignment.expression),
            name2: Some(assignment.target),
            order: Some(order),
            ..group(native_query_id, 6)
        });
    }
    if let Some(expression) = request.selection {
        fragments.push(Fragment {
            expression: Some(expression),
            ..group(native_query_id, 8)
        });
    }
    fragments.push(group(native_query_id, 255));
    consume(&fragments)
}
