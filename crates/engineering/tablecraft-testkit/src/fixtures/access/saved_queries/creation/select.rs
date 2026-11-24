//! Independent literal SELECT fragments over the real retained local sources.
use super::{Fragment, QueryIdentity, QueryStorage, append_query, local_select};
use std::borrow::Cow;
use tablecraft_core::values::LegacyDateTime;

const FIRST: [u8; 4] = [0, 0, 0, 1];

/// Exact stored native prompt spelling, including any explicit literal brackets.
#[derive(Clone, Copy)]
pub struct Parameter<'a> {
    pub name: &'a str,
    pub native_type: i16,
    pub length: Option<i32>,
}

/// Literal Memo body and optional short-text result alias; never a SQL formatter.
#[derive(Clone, Copy)]
pub struct Projection<'a> {
    pub expression: &'a str,
    pub alias: Option<&'a str>,
}

/// Literal sort metadata: D for descending, NULL for the chosen ascending form.
#[derive(Clone, Copy)]
pub struct Sort<'a> {
    pub expression: &'a str,
    pub direction: Option<&'a str>,
}

#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub destination: &'a str,
    pub table: &'a str,
    pub source_alias: Option<&'a str>,
    pub flags: i16,
    pub top: Option<&'a str>,
    pub parameters: &'a [Parameter<'a>],
    pub projections: &'a [Projection<'a>],
    pub selection: Option<&'a str>,
    pub group_by: &'a [&'a str],
    pub having: Option<&'a str>,
    pub order_by: &'a [Sort<'a>],
    pub captured_at: LegacyDateTime,
}

pub struct Source {
    pub before: Vec<u8>,
    pub expected: Vec<u8>,
    pub native_query_id: i32,
    pub source_native_id: i32,
    pub source_definition_page: u32,
}

/// The actual local-source owner, without a dummy declaration or candidate.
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

/// A second complete append with caller-supplied expected identity. It uses only
/// this raw owner's known storage placement, not the production allocator.
pub fn after(before: &[u8], native_query_id: i32, request: Request<'_>) -> Vec<u8> {
    append(
        Cow::Borrowed(before),
        native_query_id,
        super::memo::query_storage(before),
        request,
    )
}

fn orders(count: usize) -> Vec<[u8; 4]> {
    (1..=count)
        .map(|ordinal| u32::try_from(ordinal).unwrap().to_be_bytes())
        .collect()
}

fn group(object: i32, attribute: u8) -> Fragment<'static> {
    Fragment {
        object: Some(object),
        attribute: Some(attribute),
        order: Some(&FIRST),
        ..Default::default()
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
                flags: 0,
            },
            request.destination,
            request.captured_at,
            storage,
            fragments,
        )
    })
}

/// Shared raw scalar clauses, separate from the actual relation row recipe.
pub(super) struct Clauses<'a> {
    pub flags: i16,
    pub top: Option<&'a str>,
    pub parameters: &'a [Parameter<'a>],
    pub projections: &'a [Projection<'a>],
    pub selection: Option<&'a str>,
    pub group_by: &'a [&'a str],
    pub having: Option<&'a str>,
    pub order_by: &'a [Sort<'a>],
}

pub(super) fn with_fragments<T>(
    native_query_id: i32,
    request: Request<'_>,
    consume: impl FnOnce(&[Fragment<'_>]) -> T,
) -> T {
    with_clause_fragments(
        native_query_id,
        Clauses {
            flags: request.flags,
            top: request.top,
            parameters: request.parameters,
            projections: request.projections,
            selection: request.selection,
            group_by: request.group_by,
            having: request.having,
            order_by: request.order_by,
        },
        [Fragment {
            name1: Some(request.table),
            name2: request.source_alias,
            ..group(native_query_id, 5)
        }],
        consume,
    )
}

/// Keep order buffers alive while the actual raw consumer encodes every role.
/// Relation cells move in; no borrowed payload is copied to extend its lifetime.
pub(super) fn with_clause_fragments<'a, T>(
    native_query_id: i32,
    request: Clauses<'a>,
    relations: impl IntoIterator<Item = Fragment<'a>>,
    consume: impl FnOnce(&[Fragment<'_>]) -> T,
) -> T {
    assert!(!request.projections.is_empty());
    let parameters = orders(request.parameters.len());
    let columns = orders(request.projections.len());
    let groups = orders(request.group_by.len());
    let sorts = orders(request.order_by.len());
    let mut fragments = vec![
        group(native_query_id, 0),
        Fragment {
            flag: Some(1),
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
        flag: Some(request.flags),
        name1: request.top,
        ..group(native_query_id, 3)
    });
    for relation in relations {
        fragments.push(relation);
    }
    for (projection, order) in request.projections.iter().zip(&columns) {
        fragments.push(Fragment {
            expression: Some(projection.expression),
            name1: projection.alias,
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
    for (expression, order) in request.group_by.iter().zip(&groups) {
        fragments.push(Fragment {
            expression: Some(expression),
            order: Some(order),
            ..group(native_query_id, 9)
        });
    }
    if let Some(expression) = request.having {
        fragments.push(Fragment {
            expression: Some(expression),
            ..group(native_query_id, 10)
        });
    }
    for (sort, order) in request.order_by.iter().zip(&sorts) {
        fragments.push(Fragment {
            expression: Some(sort.expression),
            name1: sort.direction,
            order: Some(order),
            ..group(native_query_id, 11)
        });
    }
    fragments.push(group(native_query_id, 255));

    consume(&fragments)
}
