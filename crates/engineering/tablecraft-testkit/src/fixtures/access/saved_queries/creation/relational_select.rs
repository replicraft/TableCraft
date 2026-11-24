//! Independent local relational QueryDef fixtures using existing raw storage owners.
use super::{QueryIdentity, append_query, memo, select};
use crate::fixtures::access::{
    canonical_native17_creation, canonical_retained_add_table, put32,
    saved_queries::{EMPTY_ID, Fragment, writable},
};
use std::borrow::Cow;
use tablecraft_core::values::LegacyDateTime;

/// Independent counted original frames and matching complete native images.
pub mod original;

const PAGE: usize = 4096;
const ORDER: [u8; 4] = [0, 0, 0, 1];

/// Physical source recipes distinguish actual tables from aliased occurrences.
#[derive(Clone, Copy)]
pub enum Case {
    /// Items and Changes have different IDs/TDEFs and overlapping column names.
    DistinctTables,
    /// Two query occurrences refer to the same original physical Items table.
    SelfJoin,
}

/// Literal source ledger from this independent raw constructor.
pub struct Source {
    /// Complete native17 image with real retained saved-query storage.
    pub before: Vec<u8>,
    /// Next independently selected QueryDef identity.
    pub native_query_id: i32,
    /// Requested physical table names, retaining occurrence order.
    pub tables: [&'static str; 2],
    /// Actual native ID/TDEF pairs, repeated for the self-join case.
    pub identities: [(i32, u32); 2],
    /// Independently known Id/right-Score output of an equality join.
    pub rows: Vec<[i32; 2]>,
}

/// Construct genuine local metadata and rows, without a database reader/writer.
pub fn source(case: Case) -> Source {
    let before = writable::source().before;
    match case {
        Case::SelfJoin => Source {
            before,
            native_query_id: EMPTY_ID + 1,
            tables: ["Items", "Items"],
            identities: [(7, 7), (7, 7)],
            rows: vec![[1, 10], [2, 20], [3, 30]],
        },
        Case::DistinctTables => {
            let definition = u32::try_from(before.len() / PAGE).unwrap();
            let mut before = canonical_retained_add_table::append(
                &before,
                "Changes",
                canonical_retained_add_table::Target::KeylessNumber,
            );
            let records = [(1_i32, 100_i32), (3, 300)]
                .into_iter()
                .map(|(id, score)| {
                    let mut row = 2_u16.to_le_bytes().to_vec();
                    row.extend(id.to_le_bytes());
                    row.extend(score.to_le_bytes());
                    row.push(3);
                    row
                })
                .collect();
            let data = usize::try_from(definition).unwrap() + 1;
            before[data * PAGE..(data + 1) * PAGE]
                .copy_from_slice(&canonical_native17_creation::packed(definition, records));
            put32(&mut before, definition as usize * PAGE + 16, 2);
            Source {
                before,
                native_query_id: EMPTY_ID + 1,
                tables: ["Items", "Changes"],
                identities: [(7, 7), (i32::try_from(definition).unwrap(), definition)],
                rows: vec![[1, 100], [3, 300]],
            }
        }
    }
}

/// Literal native Table cells, independent of any typed declaration producer.
#[derive(Clone, Copy)]
pub struct Table<'a> {
    /// Physical local source name.
    pub name: &'a str,
    /// Optional written alias retained in Name2.
    pub alias: Option<&'a str>,
}

/// One postorder native Join row, including complete inert ON text.
#[derive(Clone, Copy)]
pub struct Join<'a> {
    /// Exact effective left endpoint label.
    pub left: &'a str,
    /// Exact effective right endpoint label.
    pub right: &'a str,
    /// Literal native kind: 1 INNER, 2 LEFT or 3 RIGHT.
    pub kind: i16,
    /// Entire ON expression; never evaluated by this fixture.
    pub condition: &'a str,
}

/// Complete literal row recipe; shared scalar clause carriers remain raw fixtures.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    /// Exact new query name.
    pub destination: &'a str,
    /// Ordered native Table rows.
    pub tables: &'a [Table<'a>],
    /// Ordered postorder native Join rows.
    pub joins: &'a [Join<'a>],
    /// Literal SELECT membership flag bits.
    pub flags: i16,
    /// Optional literal TOP text.
    pub top: Option<&'a str>,
    /// Independent native parameter-tag inputs.
    pub parameters: &'a [select::Parameter<'a>],
    /// Ordered literal Column expressions and aliases.
    pub projections: &'a [select::Projection<'a>],
    /// Optional WHERE text.
    pub selection: Option<&'a str>,
    /// Ordered GROUP BY expressions.
    pub group_by: &'a [&'a str],
    /// Optional HAVING text.
    pub having: Option<&'a str>,
    /// Ordered literal sort expressions/directions.
    pub order_by: &'a [select::Sort<'a>],
    /// Captured catalog dates for this append.
    pub captured_at: LegacyDateTime,
}

/// Append a complete independently framed native query at an explicit identity.
pub fn after(before: &[u8], native_query_id: i32, request: Request<'_>) -> Vec<u8> {
    with_fragments(native_query_id, request, |fragments| {
        append_query(
            Cow::Borrowed(before),
            QueryIdentity {
                native_id: native_query_id,
                flags: 0,
            },
            request.destination,
            request.captured_at,
            memo::query_storage(before),
            fragments,
        )
    })
}

fn row(object: i32, attribute: u8) -> Fragment<'static> {
    Fragment {
        object: Some(object),
        attribute: Some(attribute),
        order: Some(&ORDER),
        ..Default::default()
    }
}

fn orders(count: usize) -> Vec<[u8; 4]> {
    (1..=count)
        .map(|index| u32::try_from(index).unwrap().to_be_bytes())
        .collect()
}

pub(super) fn with_fragments<T>(
    native_query_id: i32,
    request: Request<'_>,
    consume: impl FnOnce(&[Fragment<'_>]) -> T,
) -> T {
    let tables = orders(request.tables.len());
    let joins = orders(request.joins.len());
    let mut relations = Vec::new();
    for (table, order) in request.tables.iter().zip(&tables) {
        relations.push(Fragment {
            name1: Some(table.name),
            name2: table.alias,
            order: Some(order),
            ..row(native_query_id, 5)
        });
    }
    for (join, order) in request.joins.iter().zip(&joins) {
        relations.push(Fragment {
            name1: Some(join.left),
            name2: Some(join.right),
            expression: Some(join.condition),
            flag: Some(join.kind),
            order: Some(order),
            ..row(native_query_id, 7)
        });
    }

    select::with_clause_fragments(
        native_query_id,
        select::Clauses {
            flags: request.flags,
            top: request.top,
            parameters: request.parameters,
            projections: request.projections,
            selection: request.selection,
            group_by: request.group_by,
            having: request.having,
            order_by: request.order_by,
        },
        relations,
        consume,
    )
}
