//! Independent retained LONG/Currency rows with real saved-query bystanders.
use super::{field_changes, fields, typed_fields, unadorned_fields};
use crate::fixtures::access::raw_forwarding_chain;
use crate::fixtures::access::saved_queries::{
    EMPTY_ID, QUERY_ID,
    creation::replacement::definition::{self, Body},
    writable,
};
use tablecraft_core::values::LegacyDateTime;

/// Physical target and immutable original image, including both real QueryDefs.
pub struct Source {
    pub before: Vec<u8>,
    pub definition: u32,
}

/// Keep differs from explicitly assigning NULL, including historical absent tails.
#[derive(Clone, Copy)]
pub enum Assignment<T> {
    Keep,
    Set(Option<T>),
}

/// Raw ordinal refers to the original root slot, not a production row handle.
#[derive(Clone, Copy)]
pub struct Change {
    pub root: usize,
    pub score: Assignment<i32>,
    pub amount: Assignment<i64>,
}

/// Rows are (ID, Score, scaled Amount): (1,17,250000), (2,NULL,NULL),
/// (3,20,25000). The second record retains its historical two-field tail.
pub fn source() -> Source {
    let original = fields::source(fields::Case::FirstNumber);
    let bytes = unadorned_fields::after(
        &original.bytes,
        original.definition,
        "Amount",
        typed_fields::Kind::Currency,
        [9, 4, 0, 1],
    );
    let bytes = typed_fields::update_currency(&bytes, original.definition, 0, Some(250_000));
    let bytes =
        unadorned_fields::append_currency(&bytes, original.definition, Some(20), Some(25_000));
    let mut before = writable::append_to(bytes).0;
    let captured_at = LegacyDateTime::from_ole_days(45000.5).unwrap();
    for (native_id, name, value) in [(QUERY_ID, "Saved", 7), (EMPTY_ID, "Empty", 0)] {
        before = definition::after(
            &before,
            native_id,
            Body::Constant {
                destination: name,
                alias: "Value",
                value,
                captured_at,
            },
            captured_at,
        );
    }

    Source {
        before,
        definition: original.definition,
    }
}

/// Reuse independent raw terminal-row framing, never a fitted plan or encoder.
/// Currency materializes the full declared row before the LONG helper edits it.
pub fn after(source: &Source, changes: &[Change]) -> Vec<u8> {
    // NO_CLONE: The immutable original remains the full-file oracle while this
    // independently mutable image receives only literal row payload/mask edits.
    let mut bytes = source.before.to_vec();
    for change in changes {
        if let Assignment::Set(value) = change.amount {
            bytes = typed_fields::update_currency(&bytes, source.definition, change.root, value);
        }
        if let Assignment::Set(value) = change.score {
            bytes = score_after(&bytes, source.definition, change.root, value);
        }
    }

    bytes
}

// A changed old LONG materializes the complete current fixed frame even when
// the new Currency is not selected. An unchanged historical NULL stays literal.
fn score_after(before: &[u8], definition: u32, root: usize, value: Option<i32>) -> Vec<u8> {
    let old = raw_forwarding_chain::record(before, definition + 1, root);
    let count = u16::from_le_bytes(old[..2].try_into().unwrap());
    assert!(matches!(count, 2 | 3));
    if count == 3 {
        return field_changes::update_score(before, definition, root, value);
    }

    assert_eq!(old.len(), 11);
    let original = (old[10] & 2 != 0).then(|| i32::from_le_bytes(old[6..10].try_into().unwrap()));
    if original == value {
        // NO_CLONE: Return an independent complete AFTER while the caller retains
        // the immutable full BEFORE; this historical no-op must stay byte-identical.
        return before.to_vec();
    }
    // NO_CLONE: Preserve the old fixed prefix while constructing a separately
    // owned larger raw row; placement still borrows the complete original image.
    let mut record = old[..10].to_vec();
    record[..2].copy_from_slice(&3_u16.to_le_bytes());
    record.resize(18, 0);
    record.push(old[10] & 3);
    let expanded = raw_forwarding_chain::place_terminal(before, definition + 1, root, &record);
    field_changes::update_score(&expanded, definition, root, value)
}
