//! Independent full-image saved-query replacement oracles.
pub mod bystanders;
pub mod definition;
pub mod metadata;
pub mod original;
use super::{encoded_query_fragments, local_select::Case, memo, select};
use crate::fixtures::access::{canonical_native17_creation, packed_record::append_record, put32};
use std::borrow::Cow;
use tablecraft_core::values::LegacyDateTime;

pub struct Source {
    pub before: Vec<u8>,
    pub expected: Vec<u8>,
    pub native_query_id: i32,
}

/// Construct a complete BEFORE, then replace its fragments cumulatively.
/// Existing LVAL pages and unrelated records remain literal while newly encoded
/// Memo values append through the independent raw map/record owner. Creation
/// time and identity stay unchanged; only the explicit update time moves.
pub fn source(
    case: Case,
    previous: select::Request<'_>,
    replacement: select::Request<'_>,
    updated: LegacyDateTime,
) -> Source {
    assert_eq!(previous.destination, replacement.destination);
    let old = select::source(case, previous);
    let expected = after(&old.expected, old.native_query_id, replacement, updated);
    Source {
        before: old.expected,
        expected,
        native_query_id: old.native_query_id,
    }
}

/// Independently replace the target in a complete raw cohort, preserving old
/// LVAL history and unrelated queries rather than rebuilding from an empty base.
pub fn after(
    before: &[u8],
    native_query_id: i32,
    replacement: select::Request<'_>,
    updated: LegacyDateTime,
) -> Vec<u8> {
    replace_with(
        before,
        native_query_id,
        None,
        updated,
        |expected, definition| {
            select::with_fragments(native_query_id, replacement, |fragments| {
                encoded_query_fragments(expected, definition, fragments)
            })
        },
    )
}

// Both SELECT-only and family-changing UPDATE fixtures retain the same real
// query DATA repack and cumulative Memo/map history. Only literal row recipes
// and the explicit catalog-family choice differ between their consumers.
fn replace_with(
    before: &[u8],
    native_query_id: i32,
    family: Option<u32>,
    updated: LegacyDateTime,
    encode: impl FnOnce(&mut Vec<u8>, usize) -> Vec<(u16, Vec<u8>)>,
) -> Vec<u8> {
    let storage = memo::query_storage(before);
    // NO_CLONE: BEFORE remains an independent immutable golden while the full
    // expected AFTER owns mutable map cells, appended LVAL pages and query rows.
    let mut expected = before.to_vec();
    let new_records = encode(&mut expected, storage.definition);
    let mut replacement = Some(new_records);
    let page = &before[storage.data * 4096..(storage.data + 1) * 4096];
    let count = usize::from(u16::from_le_bytes(page[12..14].try_into().unwrap()));
    let mut records = Vec::new();
    let mut end = 4096;
    let mut removed = 0;
    for slot in 0..count {
        let directory = 14 + 2 * slot;
        let start = usize::from(u16::from_le_bytes(
            page[directory..directory + 2].try_into().unwrap(),
        ));
        let row = &page[start..end];
        end = start;
        let id = i32::from_le_bytes(row[2..6].try_into().unwrap());
        if id == native_query_id {
            removed += 1;
            if let Some(new_records) = replacement.take() {
                for (flags, row) in new_records {
                    assert_eq!(flags, 0);
                    records.push(Cow::Owned(row));
                }
            }
        } else {
            records.push(Cow::Borrowed(row));
        }
    }
    assert!(removed > 0 && replacement.is_none());
    let mut packed = canonical_native17_creation::packed(storage.definition as u32, Vec::new());
    for row in &records {
        append_record(&mut packed, row);
    }
    expected[storage.data * 4096..(storage.data + 1) * 4096].copy_from_slice(&packed);
    put32(
        &mut expected,
        storage.definition * 4096 + 16,
        u32::try_from(records.len()).unwrap(),
    );
    update_catalog(&mut expected, native_query_id, family, updated);
    expected
}

/// Add the same unrelated saved query after the target in both independent
/// images, exercising physical movement without changing its literal records.
pub fn with_following(mut source: Source, following: select::Request<'_>) -> Source {
    let id = source.native_query_id.checked_add(1).unwrap();
    source.before = select::after(&source.before, id, following);
    source.expected = select::after(&source.expected, id, following);
    source
}

fn update_catalog(bytes: &mut [u8], native_id: i32, family: Option<u32>, updated: LegacyDateTime) {
    // Literal native17 catalog DATA and fixed DateUpdate geometry. No production
    // schema reader/encoder locates or authors either expected catalog value.
    let page = 4 * 4096;
    let count = usize::from(u16::from_le_bytes(
        bytes[page + 12..page + 14].try_into().unwrap(),
    ));
    let mut found = false;
    for slot in 0..count {
        let directory = page + 14 + 2 * slot;
        let row = page
            + usize::from(u16::from_le_bytes(
                bytes[directory..directory + 2].try_into().unwrap(),
            ));
        let id = i32::from_le_bytes(bytes[row + 2..row + 6].try_into().unwrap());
        if id == native_id {
            assert!(!found);
            bytes[row + 20..row + 28].copy_from_slice(&updated.to_bits().to_le_bytes());
            if let Some(family) = family {
                // Native17 catalog Flags has its own literal fixed span. ID,
                // Name, DateCreate and every unrelated payload remain untouched.
                bytes[row + 28..row + 32].copy_from_slice(&family.to_le_bytes());
            }
            found = true;
        }
    }
    assert!(found);
}
