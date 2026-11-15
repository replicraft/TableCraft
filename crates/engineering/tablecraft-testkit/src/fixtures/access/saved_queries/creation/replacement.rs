//! Independent full-image existing SELECT replacement oracle.
use super::{local_select::Case, select};
use tablecraft_core::values::LegacyDateTime;

pub struct Source {
    pub before: Vec<u8>,
    pub expected: Vec<u8>,
    pub native_query_id: i32,
}

/// Independently construct both complete definitions from the same raw base.
/// Replacing fragments does not allocate another catalog query or native ID.
/// Creation time stays the original literal; only the explicit update time moves.
pub fn source(
    case: Case,
    previous: select::Request<'_>,
    replacement: select::Request<'_>,
    updated: LegacyDateTime,
) -> Source {
    assert_eq!(previous.destination, replacement.destination);
    let old = select::source(case, previous);
    let new = select::source(
        case,
        select::Request {
            captured_at: previous.captured_at,
            ..replacement
        },
    );
    assert_eq!(old.before, new.before);
    assert_eq!(old.native_query_id, new.native_query_id);
    let mut expected = new.expected;
    update_date(&mut expected, old.native_query_id, updated);
    Source {
        before: old.expected,
        expected,
        native_query_id: old.native_query_id,
    }
}

/// Add the same unrelated saved query after the target in both independent
/// images, exercising physical movement without changing its literal records.
pub fn with_following(mut source: Source, following: select::Request<'_>) -> Source {
    let id = source.native_query_id.checked_add(1).unwrap();
    source.before = select::after(&source.before, id, following);
    source.expected = select::after(&source.expected, id, following);
    source
}

fn update_date(bytes: &mut [u8], native_id: i32, updated: LegacyDateTime) {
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
            found = true;
        }
    }
    assert!(found);
}
