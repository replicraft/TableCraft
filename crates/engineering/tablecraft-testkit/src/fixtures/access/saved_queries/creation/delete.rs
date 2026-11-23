//! Independent DELETE QueryDef cells and complete images, without native codecs.
use super::{Fragment, QueryIdentity, QueryStorage, append_query, local_select, memo, select};
use std::borrow::Cow;
use tablecraft_core::values::LegacyDateTime;

const FIRST: [u8; 4] = [0, 0, 0, 1];

/// Literal DELETE metadata; None targets means the global star flag.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub destination: &'a str,
    pub table: &'a str,
    pub source_alias: Option<&'a str>,
    pub parameters: &'a [select::Parameter<'a>],
    pub targets: Option<&'a [&'a str]>,
    pub distinct_row: bool,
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

/// Preserve the real declared table and its original system storage.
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

/// Independently append at the caller's expected next identity, preserving prior Memo storage.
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
                flags: 0x20,
            },
            request.destination,
            request.captured_at,
            storage,
            fragments,
        )
    })
}

/// Literal row roles follow independently observed DELETE metadata; targets are Expression.
pub(super) fn with_fragments<T>(
    native_query_id: i32,
    request: Request<'_>,
    consume: impl FnOnce(&[Fragment<'_>]) -> T,
) -> T {
    assert!(request.targets.is_none_or(|targets| !targets.is_empty()));
    let parameters: Vec<_> = (1..=request.parameters.len())
        .map(|index| u32::try_from(index).unwrap().to_be_bytes())
        .collect();
    let targets: Vec<_> = (1..=request.targets.map_or(0, <[_]>::len))
        .map(|index| u32::try_from(index).unwrap().to_be_bytes())
        .collect();
    let mut fragments = vec![
        Fragment {
            flag: Some(0),
            ..group(native_query_id, 0)
        },
        Fragment {
            flag: Some(5),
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
    let flags = i16::from(request.targets.is_none()) | if request.distinct_row { 8 } else { 0 };
    fragments.push(Fragment {
        flag: Some(flags),
        ..group(native_query_id, 3)
    });
    fragments.push(Fragment {
        name1: Some(request.table),
        name2: request.source_alias,
        ..group(native_query_id, 5)
    });
    for (target, order) in request.targets.unwrap_or(&[]).iter().zip(&targets) {
        fragments.push(Fragment {
            flag: Some(0),
            expression: Some(target),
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
