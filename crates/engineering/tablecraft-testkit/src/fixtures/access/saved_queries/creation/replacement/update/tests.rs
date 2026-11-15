//! Literal catalog spans and whole-image preservation in the independent fixture.
use super::{Body, after, source};
use crate::fixtures::access::saved_queries::creation::{local_select::Case, memo, select, update};
use tablecraft_core::values::LegacyDateTime;

fn catalog_row(bytes: &[u8], identity: i32) -> usize {
    let page = 4 * 4096;
    let count = usize::from(u16::from_le_bytes(
        bytes[page + 12..page + 14].try_into().unwrap(),
    ));
    (0..count)
        .map(|slot| {
            let directory = page + 14 + 2 * slot;
            page + usize::from(u16::from_le_bytes(
                bytes[directory..directory + 2].try_into().unwrap(),
            ))
        })
        .find(|&row| i32::from_le_bytes(bytes[row + 2..row + 6].try_into().unwrap()) == identity)
        .unwrap()
}

#[test]
fn all_three_family_transitions_preserve_identity_creation_and_whole_unrelated_image() {
    let created = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let updated = LegacyDateTime::from_ole_days(45001.25).unwrap();
    let unrelated_capture = LegacyDateTime::from_ole_days(-3.5).unwrap();
    let projections = [select::Projection {
        expression: "[Id]",
        alias: Some("Kept"),
    }];
    let assignments = [update::Assignment {
        target: "[Table2].[col1]",
        expression: "NULL",
    }];
    let old_select = select::Request {
        destination: "Transition",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections: &projections,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: created,
    };
    let old_update = update::Request {
        destination: "Transition",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments: &assignments,
        selection: None,
        captured_at: created,
    };
    let new_select = select::Request {
        captured_at: unrelated_capture,
        ..old_select
    };
    let new_update = update::Request {
        captured_at: unrelated_capture,
        ..old_update
    };
    for (before_body, after_body, old_family, new_family) in [
        (
            Body::Select(old_select),
            Body::Update(new_update),
            0_u32,
            0x30_u32,
        ),
        (
            Body::Update(old_update),
            Body::Update(new_update),
            0x30,
            0x30,
        ),
        (Body::Update(old_update), Body::Select(new_select), 0x30, 0),
    ] {
        let oracle = source(Case::Ordinary, before_body, after_body, updated);
        let old_row = catalog_row(&oracle.before, oracle.native_query_id);
        let new_row = catalog_row(&oracle.expected, oracle.native_query_id);
        assert_eq!(old_row, new_row);
        assert_eq!(
            &oracle.before[old_row + 12..old_row + 20],
            &created.to_bits().to_le_bytes()
        );
        assert_eq!(
            &oracle.expected[new_row + 12..new_row + 20],
            &created.to_bits().to_le_bytes()
        );
        assert_eq!(
            &oracle.before[old_row + 28..old_row + 32],
            &old_family.to_le_bytes()
        );
        assert_eq!(
            &oracle.expected[new_row + 28..new_row + 32],
            &new_family.to_le_bytes()
        );
        assert_eq!(
            &oracle.expected[new_row + 20..new_row + 28],
            &updated.to_bits().to_le_bytes()
        );
        let storage = memo::query_storage(&oracle.before);
        assert_eq!(oracle.before.len(), oracle.expected.len());
        for (offset, (&before, &after)) in oracle.before.iter().zip(&oracle.expected).enumerate() {
            let authorized = (storage.data * 4096..(storage.data + 1) * 4096).contains(&offset)
                || (storage.definition * 4096 + 16..storage.definition * 4096 + 20)
                    .contains(&offset)
                || (old_row + 20..old_row + 32).contains(&offset);
            if !authorized {
                assert_eq!(before, after, "unrelated byte {offset}");
            }
        }
        let again = after(
            &oracle.expected,
            oracle.native_query_id,
            before_body,
            created,
        );
        assert_eq!(catalog_row(&again, oracle.native_query_id), old_row);
        assert_eq!(
            &again[old_row + 12..old_row + 20],
            &created.to_bits().to_le_bytes()
        );
        assert_eq!(
            &again[old_row + 28..old_row + 32],
            &old_family.to_le_bytes()
        );
    }
}

#[test]
fn replacing_external_select_keeps_old_memo_history_and_following_query_storage() {
    let created = LegacyDateTime::from_ole_days(45000.5).unwrap();
    let updated = LegacyDateTime::from_ole_days(45002.5).unwrap();
    let long = format!("'{}'", "新".repeat(2200));
    let projections = [select::Projection {
        expression: &long,
        alias: Some("Payload"),
    }];
    let old = select::Request {
        destination: "Transition",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections: &projections,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: created,
    };
    let first = select::source(Case::Ordinary, old);
    let following = select::Request {
        destination: "UnrelatedExternal",
        ..old
    };
    let before = select::after(&first.expected, first.native_query_id + 1, following);
    let assignments = [update::Assignment {
        target: "[Table2].[col1]",
        expression: "NULL",
    }];
    let replacement = update::Request {
        destination: "Transition",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments: &assignments,
        selection: None,
        captured_at: created,
    };
    let expected = after(
        &before,
        first.native_query_id,
        Body::Update(replacement),
        updated,
    );
    let storage = memo::query_storage(&before);
    let old_lval_start = (storage.data + 1) * 4096;
    assert!(old_lval_start < before.len());
    assert_eq!(expected.len(), before.len());
    assert_eq!(&expected[old_lval_start..], &before[old_lval_start..]);
    let unrelated = catalog_row(&before, first.native_query_id + 1);
    assert_eq!(
        &expected[unrelated..unrelated + 32],
        &before[unrelated..unrelated + 32]
    );
    let target = catalog_row(&expected, first.native_query_id);
    assert_eq!(
        &expected[target + 12..target + 20],
        &created.to_bits().to_le_bytes()
    );
    assert_eq!(
        &expected[target + 20..target + 28],
        &updated.to_bits().to_le_bytes()
    );
    assert_eq!(&expected[target + 28..target + 32], &0x30_u32.to_le_bytes());
}
