//! Literal expected append to the retained default ACE16 template.
//! The caller supplies private reference bytes; this fixture grants no admission.
use super::super::{Fragment, fragment_records};
use crate::fixtures::access::{
    canonical_creation, canonical_native17_creation, packed_record::append_record, put16, put32,
};

const PAGE: usize = 4096;
const QUERY_ID: i32 = -2_147_483_639;

/// Private-reference input and independently authored complete new-query image.
pub struct Source {
    pub before: Vec<u8>,
    pub expected: Vec<u8>,
    pub native_query_id: i32,
}

/// Author Created = SELECT 99 AS Answer at captured OLE DATE45000.5.
/// All positions are literal evidence for this fixture, never engine predicates.
/// No native codec, planner, schema reader or index encoder is called.
pub fn created(before: Vec<u8>) -> Source {
    assert_eq!(before.len(), 89 * PAGE);
    assert_eq!(before[20], 5);
    let mut catalog = canonical_native17_creation::catalog_row(
        &canonical_creation::catalog_record(QUERY_ID as u32, 0x0f00_0001, "Created", 5, 0),
    );
    let date = 45000.5_f64.to_bits().to_le_bytes();
    catalog[12..20].copy_from_slice(&date);
    catalog[20..28].copy_from_slice(&date);
    assert_eq!(&catalog[catalog.len() - 3..], &[0xbf, 0, 0]);
    let order = [0, 0, 0, 1];
    let fragments = [
        Fragment {
            object: Some(QUERY_ID),
            attribute: Some(0),
            order: Some(&order),
            ..Default::default()
        },
        Fragment {
            object: Some(QUERY_ID),
            attribute: Some(1),
            flag: Some(1),
            order: Some(&order),
            ..Default::default()
        },
        Fragment {
            object: Some(QUERY_ID),
            attribute: Some(3),
            flag: Some(0),
            order: Some(&order),
            ..Default::default()
        },
        Fragment {
            object: Some(QUERY_ID),
            attribute: Some(6),
            expression: Some("99"),
            name1: Some("Answer"),
            order: Some(&order),
            ..Default::default()
        },
        Fragment {
            object: Some(QUERY_ID),
            attribute: Some(255),
            order: Some(&order),
            ..Default::default()
        },
    ];
    let rows = fragment_records(&fragments)
        .into_iter()
        .map(|(_, row)| row)
        .collect();
    let query_data = canonical_native17_creation::packed(4, rows);
    // NO_CLONE: AFTER must be independently mutable while the returned fixture
    // retains the exact original reference bytes for preservation comparisons.
    let mut expected = before.clone();
    append_record(&mut expected[17 * PAGE..18 * PAGE], &catalog);
    assert_eq!(word(&expected, 17 * PAGE + 12), 35);
    expected.extend_from_slice(&query_data);
    for (definition, offset, old, new) in [
        (2, 16, 34, 35),
        (2, 67, 34, 35),
        (2, 79, 34, 35),
        (4, 16, 0, 5),
        (4, 67, 0, 5),
    ] {
        let at = definition * PAGE + offset;
        assert_eq!(long(&expected, at), old);
        put32(&mut expected, at, new);
    }
    for slot in [0, 1] {
        map_bit(&mut expected, 11, slot, 89, true);
    }
    map_bit(&mut expected, 1, 0, 89, false);

    let mut parent_name = vec![
        0x7f, 0x8f, 0, 0, 1, // ParentId251658241.
        0x7f, 0x0e, 0x0a, 0x0e, 0x8a, 0x0e, 0x21, 0x0e, 0x02, // Crea.
        0x0e, 0x99, 0x0e, 0x21, 0x0e, 0x1a, 1, 0, // ted + text terminator.
    ];
    parent_name.extend_from_slice(&[0, 0, 17, 34]);
    append_index(&mut expected, 7, &[parent_name]);
    append_index(&mut expected, 8, &[vec![0x7f, 0, 0, 0, 9, 0, 0, 17, 34]]);
    let queries = [0, 1, 3, 6, 255]
        .into_iter()
        .enumerate()
        .map(|(slot, attribute)| {
            let mut entry = vec![
                0x7f, 0, 0, 0, 9, // Signed LONG query ID.
                0x7f, attribute, // BYTE attribute.
                0x7f, 0, 0, 0, 1, 0, 0, 0, 0, 4, // Binary Order, four bytes.
            ];
            entry.extend_from_slice(&[0, 0, 89, slot as u8]);
            entry
        })
        .collect::<Vec<_>>();
    append_index(&mut expected, 12, &queries);
    Source {
        before,
        expected,
        native_query_id: QUERY_ID,
    }
}

fn word(bytes: &[u8], at: usize) -> usize {
    usize::from(u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()))
}

fn long(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

fn map_bit(bytes: &mut [u8], page: usize, slot: usize, number: usize, present: bool) {
    let base = page * PAGE;
    let row = base + word(bytes, base + 14 + 2 * slot);
    assert_eq!(&bytes[row..row + 5], &[0; 5]);
    let at = row + 5 + number / 8;
    let bit = 1 << (number % 8);
    assert_ne!(bytes[at] & bit != 0, present);
    if present {
        bytes[at] |= bit;
    } else {
        bytes[at] &= !bit;
    }
}

fn append_index(bytes: &mut [u8], page: usize, additions: &[Vec<u8>]) {
    let page = &mut bytes[page * PAGE..(page + 1) * PAGE];
    assert_eq!(&page[..2], &[4, 1]);
    assert_eq!(&page[12..27], &[0; 15]);
    let mut entries = Vec::new();
    let mut previous = 0;
    for end in 1..=3616 {
        if page[27 + end / 8] & (1 << (end % 8)) != 0 {
            // NO_CLONE: Existing literal wires must survive mutable leaf repacking;
            // retaining borrowed page slices would alias the output mutation.
            entries.push(page[480 + previous..480 + end].to_vec());
            previous = end;
        }
    }
    assert_eq!(word(page, 2), 3616 - previous);
    assert!(page[480 + previous..].iter().all(|byte| *byte == 0));
    for entry in additions {
        // NO_CLONE: The sortable output owns complete new literal wires alongside
        // preserved old entries; additions remain caller-owned for other roots.
        entries.push(entry.to_vec());
    }
    entries.sort();
    assert!(entries.windows(2).all(|pair| pair[0] < pair[1]));
    page[27..].fill(0);
    let mut used = 0;
    for entry in entries {
        let end = used + entry.len();
        assert!(end <= 3616);
        page[480 + used..480 + end].copy_from_slice(&entry);
        page[27 + end / 8] |= 1 << (end % 8);
        used = end;
    }
    put16(page, 2, (3616 - used) as u16);
}

/// Independently readable source faults for the actual template cohort.
#[derive(Clone, Copy)]
pub enum Fault {
    /// Alter an existing permission mask without changing any permission key.
    AclMask,
    /// Replace a present catalog Owner principal with an unknown principal.
    Owner,
    /// Redirect an existing system-index entry to another physical row.
    IndexRow,
    /// Change a protected local DATA page's actual owning table.
    DataOwner,
}

/// Mutate source data only; no engine qualification or expected refusal is used.
pub fn corrupt(mut before: Vec<u8>, fault: Fault) -> Vec<u8> {
    match fault {
        Fault::AclMask => {
            let row = 75 * PAGE + word(&before, 75 * PAGE + 14);
            before[row + 6] ^= 1;
        }
        Fault::Owner => {
            let row = 17 * PAGE + word(&before, 17 * PAGE + 14);
            let end = 18 * PAGE;
            let owner = row + word(&before, end - 9);
            assert_eq!(&before[owner..owner + 2], &[0x42, 0x59]);
            before[owner + 1] = 0x58;
        }
        Fault::IndexRow => {
            assert_eq!(
                &before[8 * PAGE + 480..8 * PAGE + 489],
                &[0x7f, 0, 0, 0, 0, 0, 0, 17, 18]
            );
            before[8 * PAGE + 488] = 19;
        }
        Fault::DataOwner => {
            assert_eq!(long(&before, 80 * PAGE + 4), 41);
            put32(&mut before, 80 * PAGE + 4, 42);
        }
    }
    before
}
