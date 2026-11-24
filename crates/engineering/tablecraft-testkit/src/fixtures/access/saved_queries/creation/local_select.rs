//! Independent local-source catalog/fragment images; no SQL or production codec.
use super::{Fragment, QueryIdentity, QueryStorage, append_query, initialization};
use crate::fixtures::access::{
    canonical_creation::{self as canonical, Field},
    canonical_creation_autonumber as generated, canonical_creation_properties as properties,
    canonical_database_options as options, canonical_native17_creation as native17, put32,
    saved_queries::{EMPTY_ID, writable},
};
use std::borrow::Cow;
use tablecraft_core::values::LegacyDateTime;

const PAGE: usize = 4096;
const ORDER: [u8; 4] = [0, 0, 0, 1];

#[derive(Clone, Copy, Debug)]
pub enum Case {
    Ordinary,
    Empty,
    Nullable,
    GeneratedPrimary,
    RequiredText,
    SpacedField,
    MissingStorage,
}

/// Literal native Memo text is supplied independently of typed producer inputs.
/// `*` and `[alias].*` stay dynamic expressions, never expanded metadata lists.
#[derive(Clone, Copy)]
pub struct Projection<'a> {
    pub expression: &'a str,
    pub alias: Option<&'a str>,
}

pub struct Request<'a> {
    pub destination: &'a str,
    pub table: &'a str,
    pub source_alias: Option<&'a str>,
    pub projections: &'a [Projection<'a>],
    pub captured_at: LegacyDateTime,
}

pub struct Source {
    pub before: Vec<u8>,
    pub expected: Vec<u8>,
    pub native_query_id: i32,
    pub source_native_id: i32,
    pub source_definition_page: u32,
}

pub(super) fn base(case: Case) -> Vec<u8> {
    match case {
        Case::Ordinary => writable::source().before,
        Case::GeneratedPrimary => {
            writable::append_to(options::explicit_off(
                &generated::source(generated::Case::HighLast).bytes,
            ))
            .0
        }
        Case::RequiredText => {
            writable::append_to(properties::source(properties::Case::RequiredText).bytes).0
        }
        Case::Empty | Case::Nullable | Case::SpacedField | Case::MissingStorage => {
            let mut bytes = canonical::source(if matches!(case, Case::Empty | Case::Nullable) {
                canonical::Case::Empty
            } else {
                canonical::Case::One
            })
            .bytes;

            if matches!(case, Case::Nullable) {
                let records = [(1_i32, 0_i32, 1_u8), (2, 17, 3)]
                    .into_iter()
                    .map(|(id, score, mask)| {
                        let mut row = 2_u16.to_le_bytes().to_vec();
                        row.extend(id.to_le_bytes());
                        row.extend(score.to_le_bytes());
                        row.push(mask);
                        row
                    })
                    .collect();
                bytes[8 * PAGE..9 * PAGE].copy_from_slice(&native17::packed(7, records));
                put32(&mut bytes, 7 * PAGE + 16, 2);
            }

            if matches!(case, Case::SpacedField) {
                let fields = [
                    Field::fixed("Id", 4, 4, 0, 0),
                    Field::fixed("Score Value: Ω", 4, 4, 4, 0),
                ];
                bytes[7 * PAGE..8 * PAGE].copy_from_slice(&canonical::definition(&fields, 1, 3));
            }

            let bytes = native17::source(bytes);
            if matches!(case, Case::MissingStorage) {
                bytes
            } else {
                writable::append_to(bytes).0
            }
        }
    }
}

/// A LONG column whose native extension denotes a complex-parent foreign key.
/// Its ordinary scalar carrier is readable, but local projection creation does
/// not acquire collection metadata authority from that carrier alone.
pub fn complex_foreign_key_source() -> Vec<u8> {
    let mut before = base(Case::Ordinary);
    let score_extension = 7 * PAGE + 63 + 25 + 16;
    assert_eq!(before[score_extension], 0);
    before[score_extension] = 0x08;
    before
}

fn group(object: i32, attribute: u8) -> Fragment<'static> {
    Fragment {
        object: Some(object),
        attribute: Some(attribute),
        order: Some(&ORDER),
        ..Default::default()
    }
}

pub fn source(case: Case, request: Request<'_>) -> Source {
    assert!(!request.projections.is_empty());

    let before = base(case);
    let (storage_before, storage, native_query_id) =
        query_storage(&before, case, request.captured_at);

    let expected = append_local(storage_before, native_query_id, storage, request);

    Source {
        before,
        expected,
        native_query_id,
        source_native_id: 7,
        source_definition_page: 7,
    }
}

pub(super) fn query_storage(
    before: &[u8],
    case: Case,
    captured_at: LegacyDateTime,
) -> (Cow<'_, [u8]>, QueryStorage, i32) {
    if matches!(case, Case::MissingStorage) {
        let definition = before.len() / PAGE;
        let data = definition + 1;
        (
            Cow::Owned(initialization::initialize(
                before,
                3,
                definition,
                data,
                captured_at,
            )),
            QueryStorage { definition, data },
            i32::MIN + 1,
        )
    } else {
        let definition = before.len() / PAGE - 2;
        (
            Cow::Borrowed(before),
            QueryStorage {
                definition,
                data: definition + 1,
            },
            EMPTY_ID + 1,
        )
    }
}

/// Independently append to the existing storage emitted by this raw owner.
/// The caller supplies the expected next signed identity explicitly; no native
/// allocator, parser, creation plan or production codec authors these bytes.
pub fn after(before: &[u8], native_query_id: i32, request: Request<'_>) -> Vec<u8> {
    let definition = before.len() / PAGE - 2;
    append_local(
        Cow::Borrowed(before),
        native_query_id,
        QueryStorage {
            definition,
            data: definition + 1,
        },
        request,
    )
}

/// Append to actual retained query storage even after unrelated Memo EOF growth.
/// The same literal local-field recipe authors both source and expected images;
/// no production schema reader, allocator or query encoder locates these pages.
pub fn after_retained(before: &[u8], native_query_id: i32, request: Request<'_>) -> Vec<u8> {
    append_local(
        Cow::Borrowed(before),
        native_query_id,
        super::memo::query_storage(before),
        request,
    )
}

fn append_local(
    before: Cow<'_, [u8]>,
    native_query_id: i32,
    storage: QueryStorage,
    request: Request<'_>,
) -> Vec<u8> {
    let orders: Vec<_> = (1..=request.projections.len())
        .map(|ordinal| u32::try_from(ordinal).unwrap().to_be_bytes())
        .collect();
    let mut fragments = vec![
        group(native_query_id, 0),
        Fragment {
            flag: Some(1),
            ..group(native_query_id, 1)
        },
        Fragment {
            flag: Some(0),
            ..group(native_query_id, 3)
        },
        Fragment {
            name1: Some(request.table),
            name2: request.source_alias,
            ..group(native_query_id, 5)
        },
    ];

    for (projection, order) in request.projections.iter().zip(&orders) {
        fragments.push(Fragment {
            expression: Some(projection.expression),
            name1: projection.alias,
            order: Some(order),
            ..group(native_query_id, 6)
        });
    }

    fragments.push(group(native_query_id, 255));

    append_query(
        before,
        QueryIdentity {
            native_id: native_query_id,
            flags: 0,
        },
        request.destination,
        request.captured_at,
        storage,
        &fragments,
    )
}
