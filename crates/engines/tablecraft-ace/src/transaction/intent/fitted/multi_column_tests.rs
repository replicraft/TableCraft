//! Independent literal TCNI29 framing; these data tests grant no native effects.
#[cfg(feature = "ace16-create")]
mod recovery;

use crate::{
    FixedScalarUpdate, InspectError, NativeFittedEditIntent, NativeFittedIntentGroup,
    NativeFittedUpdates, NativeFixedScalarKind, NativeIntentError, NativeRetainedFixedKind as Kind,
    NativeUpdateIntent, NativeUpdateProfile,
};
use sha2::{Digest, Sha256};
use tablecraft_core::{
    limits::ResourceBudget,
    values::{Currency, Double, Guid, LegacyDateTime, Single, Value},
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(2_000_000_000, 4_000_000, 1_000_000_000)
}

struct Cell {
    row: usize,
    expected: Value,
    value: Value,
}

struct Group<'a> {
    name: &'a str,
    descriptor: u8,
    kind: Kind,
    cells: Vec<Cell>,
}

fn payload(value: &Value) -> (u8, Vec<u8>) {
    match value {
        Value::Null => (0, Vec::new()),
        Value::Int32(value) => (2, value.to_le_bytes().to_vec()),
        Value::Currency(value) => (4, value.scaled().to_le_bytes().to_vec()),
        Value::Byte(value) => (8, vec![*value]),
        Value::Int16(value) => (9, value.to_le_bytes().to_vec()),
        Value::Int64(value) => (3, value.to_le_bytes().to_vec()),
        Value::Single(value) => (10, value.to_bits().to_le_bytes().to_vec()),
        Value::Double(value) => (11, value.to_bits().to_le_bytes().to_vec()),
        Value::DateTime(value) => (5, value.to_bits().to_le_bytes().to_vec()),
        Value::Guid(value) => (12, value.to_bytes().to_vec()),
        _ => panic!("literal fixture uses only the declared fixed carriers"),
    }
}

fn literal(before: &[u8], table: &str, groups: &[Group<'_>]) -> Vec<u8> {
    let mut body = Vec::new();
    let mut count = 0_u32;
    for group in groups {
        let mut cells = Vec::new();
        for cell in &group.cells {
            let expected = payload(&cell.expected);
            let value = payload(&cell.value);
            let length = 28 + expected.1.len() + value.1.len();
            cells.extend((length as u32).to_le_bytes());
            cells.extend((cell.row as u64).to_le_bytes());
            for (tag, bytes) in [expected, value] {
                cells.extend([tag, 0, 0, 0]);
                cells.extend((bytes.len() as u32).to_le_bytes());
                cells.extend(bytes);
            }
            count += 1;
        }
        body.extend((20_u32 + group.name.len() as u32 + cells.len() as u32).to_le_bytes());
        body.extend((group.name.len() as u32).to_le_bytes());
        body.extend((group.cells.len() as u32).to_le_bytes());
        body.extend([0, group.descriptor, 0, 0]);
        body.extend(0_u32.to_le_bytes());
        body.extend(group.name.as_bytes());
        body.extend(cells);
    }
    let mut bytes = b"TCNI0029".to_vec();
    bytes.extend((72_u32 + table.len() as u32 + body.len() as u32).to_le_bytes());
    bytes.extend([29, 0, 0, 0]);
    bytes.extend((before.len() as u64).to_le_bytes());
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((before.len() as u64).to_le_bytes());
    digest.update(before);
    bytes.extend(digest.finalize());
    for word in [table.len() as u32, groups.len() as u32, count, 0] {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(table.as_bytes());
    bytes.extend(body);
    bytes
}

fn owned(groups: &[Group<'_>]) -> Vec<NativeFittedIntentGroup> {
    groups
        .iter()
        .map(|group| {
            let updates = group
                .cells
                .iter()
                .map(|cell| {
                    FixedScalarUpdate::new(cell.row, cell.expected.clone(), cell.value.clone())
                })
                .collect();
            NativeFittedIntentGroup::new_retained_multi_column(
                group.name,
                group.kind,
                NativeFittedUpdates::Fixed(updates),
                &mut budget(),
                &|| false,
            )
            .unwrap()
        })
        .collect()
}

#[test]
fn all_nine_descriptors_and_exact_payloads_match_the_literal_original() {
    let before = vec![0x29; 4096];
    let values = [
        ("K0", 4, Kind::Int32, Value::Int32(i32::MIN)),
        (
            "K1",
            5,
            Kind::Currency,
            Value::Currency(Currency::from_scaled(i64::MAX)),
        ),
        (
            "K2",
            2,
            Kind::Scalar(NativeFixedScalarKind::Byte),
            Value::Byte(255),
        ),
        (
            "K3",
            3,
            Kind::Scalar(NativeFixedScalarKind::Int16),
            Value::Int16(i16::MIN),
        ),
        (
            "K4",
            19,
            Kind::Scalar(NativeFixedScalarKind::Int64),
            Value::Int64(i64::MIN),
        ),
        (
            "K5",
            6,
            Kind::Scalar(NativeFixedScalarKind::Single),
            Value::Single(Single::from_bits(0x8000_0000)),
        ),
        (
            "K6",
            7,
            Kind::Scalar(NativeFixedScalarKind::Double),
            Value::Double(Double::from_bits(1)),
        ),
        (
            "K7",
            8,
            Kind::Scalar(NativeFixedScalarKind::DateTime),
            Value::DateTime(LegacyDateTime::from_ole_days(-2.5).unwrap()),
        ),
        (
            "K8",
            15,
            Kind::Guid,
            Value::Guid(Guid::from_bytes([
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
            ])),
        ),
    ];
    let groups: Vec<_> = values
        .into_iter()
        .map(|(name, descriptor, kind, value)| Group {
            name,
            descriptor,
            kind,
            cells: vec![
                Cell {
                    row: 0,
                    expected: Value::Null,
                    value: value.clone(),
                },
                Cell {
                    row: 1,
                    expected: value,
                    value: Value::Null,
                },
            ],
        })
        .collect();
    let bytes = literal(&before, "Table1", &groups);
    let original = NativeFittedEditIntent::new_retained_multi_column(
        "Table1",
        owned(&groups),
        &before,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(
        original
            .encode_retained_multi_column(&mut budget(), &|| false)
            .unwrap(),
        bytes
    );
    let decoded =
        NativeFittedEditIntent::decode_retained_multi_column(&bytes, &mut budget(), &|| false)
            .unwrap();
    assert_eq!(decoded.table(), "Table1");
    assert_eq!(decoded.groups().len(), 9);
    for (actual, expected) in decoded.groups().iter().zip(&groups) {
        assert_eq!(actual.column(), expected.name);
        assert_eq!(actual.retained_fixed_kind(), Some(expected.kind));
        assert_eq!(actual.fixed_scalar_kind(), None);
    }
    decoded
        .verify_before(&before, &mut budget(), &|| false)
        .unwrap();
    let mut changed = before;
    changed[0] ^= 1;
    assert!(matches!(
        decoded.verify_before(&changed, &mut budget(), &|| false),
        Err(NativeIntentError::BeforeMismatch)
    ));
    let intent = NativeUpdateIntent::decode(&bytes, &mut budget(), &|| false).unwrap();
    assert_eq!(
        intent.profile(),
        NativeUpdateProfile::Ace16RetainedMultiColumnRows
    );
    assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), bytes);
    for profile in [17_u16, 24, 25, 26, 27, 28] {
        let mut older = bytes.clone();
        older[..8].copy_from_slice(format!("TCNI{profile:04}").as_bytes());
        older[12..14].copy_from_slice(&profile.to_le_bytes());
        assert!(NativeUpdateIntent::decode(&older, &mut budget(), &|| false).is_err());
    }
}

#[test]
fn empty_singleton_and_varying_memberships_keep_typed_groups() {
    let before = vec![0x29; 4096];
    for counts in [[0, 0], [1, 0], [0, 1], [2, 1]] {
        let groups: Vec<_> = [
            ("AA", 4, Kind::Int32, counts[0]),
            ("BB", 5, Kind::Currency, counts[1]),
        ]
        .into_iter()
        .map(|(name, descriptor, kind, count)| Group {
            name,
            descriptor,
            kind,
            cells: (0..count)
                .map(|row| Cell {
                    row,
                    expected: Value::Null,
                    value: Value::Null,
                })
                .collect(),
        })
        .collect();
        let bytes = literal(&before, "Table1", &groups);
        let decoded =
            NativeFittedEditIntent::decode_retained_multi_column(&bytes, &mut budget(), &|| false)
                .unwrap();
        assert_eq!(
            decoded
                .encode_retained_multi_column(&mut budget(), &|| false)
                .unwrap(),
            bytes
        );
        assert_eq!(
            NativeFittedEditIntent::new_retained_multi_column(
                "Table1",
                owned(&groups),
                &before,
                &mut budget(),
                &|| false
            )
            .unwrap()
            .encode_retained_multi_column(&mut budget(), &|| false)
            .unwrap(),
            bytes
        );
    }
}

#[test]
fn late_invalid_descriptors_names_and_mismatched_carriers_refuse_before_retention() {
    let before = vec![0x29; 4096];
    let groups = [
        Group {
            name: "AA",
            descriptor: 4,
            kind: Kind::Int32,
            cells: vec![],
        },
        Group {
            name: "BB",
            descriptor: 5,
            kind: Kind::Currency,
            cells: vec![],
        },
    ];
    let valid = literal(&before, "Table1", &groups);
    let second = 72 + 6 + 20 + 2;
    for (offset, value) in [
        (second + 13, 1),
        (second + 13, 9),
        (second + 13, 16),
        (second + 13, 255),
        (second + 14, 1),
        (second + 20, 255),
    ] {
        let mut invalid = valid.clone();
        invalid[offset] = value;
        assert!(matches!(
            NativeUpdateIntent::decode(
                &invalid,
                &mut ResourceBudget::new(0, u64::MAX, u64::MAX),
                &|| false
            ),
            Err(NativeIntentError::InvalidRecord)
        ));
    }
    let mismatched = [
        Group {
            name: "AA",
            descriptor: 4,
            kind: Kind::Int32,
            cells: vec![],
        },
        Group {
            name: "BB",
            descriptor: 5,
            kind: Kind::Currency,
            cells: vec![Cell {
                row: 0,
                expected: Value::Null,
                value: Value::Int32(7),
            }],
        },
    ];
    assert!(matches!(
        NativeUpdateIntent::decode(
            &literal(&before, "Table1", &mismatched),
            &mut ResourceBudget::new(0, u64::MAX, u64::MAX),
            &|| false
        ),
        Err(NativeIntentError::InvalidRecord)
    ));
    assert!(matches!(
        NativeUpdateIntent::decode(
            &valid,
            &mut ResourceBudget::new(0, u64::MAX, u64::MAX),
            &|| false
        ),
        Err(NativeIntentError::Inspect(InspectError::Limit(_)))
    ));
    for end in 0..valid.len() {
        assert!(NativeUpdateIntent::decode(&valid[..end], &mut budget(), &|| false).is_err());
    }
    let mut trailing = valid;
    trailing.push(0);
    assert!(NativeUpdateIntent::decode(&trailing, &mut budget(), &|| false).is_err());
}

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_mixed_data_cannot_construct_native_recovery_authority() {
    use crate::{EditError, NativeRecoveryQualificationError, WriteBlocker};
    use tablecraft_io::journal;
    use tablecraft_model::CatalogScope;
    use tablecraft_testkit::support::io::journal::MemoryStorage;

    let before = vec![0x29; 4096];
    let groups = [
        Group {
            name: "AA",
            descriptor: 4,
            kind: Kind::Int32,
            cells: vec![],
        },
        Group {
            name: "BB",
            descriptor: 5,
            kind: Kind::Currency,
            cells: vec![],
        },
    ];
    let mut target = MemoryStorage::new(before.clone());
    let mut journal_file = MemoryStorage::new(Vec::new());
    drop(
        journal::prepare_resizable_v3_expected(
            &mut target,
            &mut journal_file,
            &before,
            &before,
            &mut budget(),
            &|| false,
        )
        .unwrap(),
    );
    let journal_before = journal_file.bytes.get_ref().to_vec();
    let writes = journal_file.writes;
    let checked = journal::inspect_v3(&mut journal_file, &mut budget(), &|| false).unwrap();
    let original =
        NativeUpdateIntent::decode(&literal(&before, "Table1", &groups), &mut budget(), &|| {
            false
        })
        .unwrap();
    assert!(matches!(
        original.qualify_retained_recovery(
            checked,
            CatalogScope::new(8200),
            &mut budget(),
            &|| false,
        ),
        Err(NativeRecoveryQualificationError::Edit(
            EditError::Unsupported(WriteBlocker::RowLayout)
        ))
    ));
    assert_eq!((target.writes, journal_file.writes), (0, writes));
    assert_eq!(target.bytes.get_ref(), &before);
    assert_eq!(journal_file.bytes.get_ref(), &journal_before);
}
