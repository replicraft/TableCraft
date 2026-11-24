//! Independent TCQR3 bytes retain four body kinds and exact source presence.
#[cfg(feature = "ace16-create")]
mod preservation;
#[cfg(feature = "ace16-create")]
mod recovery;

use super::{NativeQueryBodyReplacementIntent as Intent, QueryBodyReplacementIntentError as Error};
use crate::{
    InspectError, NativeDeleteQueryCreationIntent, NativeQueryDefinitionReplacementIntent,
    NativeSelectQueryReplacementIntent, QueryDefinitionReplacementBody,
};
use sha2::{Digest, Sha256};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn put16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn put32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn text_length(bytes: &mut [u8], at: usize, text: &str) {
    put16(bytes, at, u16::try_from(text.len()).unwrap());
}

fn literal(before: &[u8], kind: u16, query_id: i32, expression: &str) -> Vec<u8> {
    let header = match kind {
        1 | 2 => 116,
        3 => 100,
        4 => 92,
        _ => unreachable!(),
    };
    let mut bytes = vec![0; header];
    bytes[..8].copy_from_slice(b"TCQR0003");
    put16(&mut bytes, 12, 3);
    bytes[16..24].copy_from_slice(&(before.len() as u64).to_le_bytes());
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((before.len() as u64).to_le_bytes());
    digest.update(before);
    bytes[24..56].copy_from_slice(&digest.finalize());
    bytes[56..60].copy_from_slice(&query_id.to_le_bytes());
    bytes[68..76].copy_from_slice(&date().to_bits().to_le_bytes());
    put16(&mut bytes, 78, kind);
    if kind != 4 {
        bytes[60..64].copy_from_slice(&7_i32.to_le_bytes());
        put32(&mut bytes, 64, 7);
    }
    match kind {
        1 | 2 => {
            put32(&mut bytes, 88, 1);
            text_length(&mut bytes, 108, "Target");
            text_length(&mut bytes, 110, "Items");
            bytes.extend(b"TargetItems");
            if kind == 1 {
                bytes.extend(0_u16.to_le_bytes());
                bytes.extend([2, 2]);
                bytes.extend(u32::try_from(expression.len()).unwrap().to_le_bytes());
                bytes.extend(0_u16.to_le_bytes());
                bytes.extend(5_u16.to_le_bytes());
                bytes.extend(0_u32.to_le_bytes());
                bytes.extend(expression.as_bytes());
                bytes.extend(b"After");
            } else {
                bytes.extend(7_u16.to_le_bytes());
                bytes.extend(0_u16.to_le_bytes());
                bytes.extend(u32::try_from(expression.len()).unwrap().to_le_bytes());
                bytes.extend(b"[Score]");
                bytes.extend(expression.as_bytes());
            }
        }
        3 => {
            put16(&mut bytes, 14, 2);
            put16(&mut bytes, 76, 1);
            put32(&mut bytes, 88, u32::try_from(expression.len()).unwrap());
            text_length(&mut bytes, 92, "Target");
            text_length(&mut bytes, 94, "Items");
            bytes.extend(b"TargetItems");
            bytes.extend(expression.as_bytes());
        }
        4 => {
            bytes[80..84].copy_from_slice(&(-17_i32).to_le_bytes());
            text_length(&mut bytes, 84, "Target");
            text_length(&mut bytes, 86, "Answer");
            bytes.extend(b"TargetAnswer");
        }
        _ => unreachable!(),
    }
    let total = u32::try_from(bytes.len()).unwrap();
    put32(&mut bytes, 8, total);
    bytes
}

#[test]
fn independent_four_kind_frames_roundtrip_signed_retained_ids_and_exact_absent_source() {
    let before = vec![0; 10 * 4096];
    for query_id in [i32::MIN, -1, 0, 1, i32::MAX] {
        for kind in 1..=4 {
            let wire = literal(&before, kind, query_id, "88");
            let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
            assert_eq!(intent.native_query_id(), query_id);
            assert_eq!(intent.name(), "Target");
            assert_eq!(intent.captured_update(), date());
            assert_eq!(intent.before_length(), before.len() as u64);
            assert_eq!(intent.source_native_id(), (kind != 4).then_some(7));
            assert_eq!(intent.source_definition_page(), (kind != 4).then_some(7));
            match intent.body() {
                QueryDefinitionReplacementBody::Select(body) => {
                    assert_eq!(kind, 1);
                    assert_eq!(body.projections().len(), 1);
                    assert_eq!(intent.projected_native_numbers(), &[None]);
                }
                QueryDefinitionReplacementBody::Update(body) => {
                    assert_eq!(kind, 2);
                    assert_eq!(body.assignments()[0].expression(), "88");
                }
                QueryDefinitionReplacementBody::Delete(body) => {
                    assert_eq!(kind, 3);
                    assert_eq!(body.targets(), None);
                    assert_eq!(body.selection(), Some("88"));
                }
                QueryDefinitionReplacementBody::Constant(body) => {
                    assert_eq!(kind, 4);
                    assert_eq!(body.value(), -17);
                    assert_eq!(body.alias(), "Answer");
                }
            }
            if kind != 1 {
                assert!(intent.projected_native_numbers().is_empty());
            }
            assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
            intent
                .verify_before(&before, &mut budget(), &|| false)
                .unwrap();
            let mut changed = before.clone();
            *changed.last_mut().unwrap() = 1;
            assert!(matches!(
                intent.verify_before(&changed, &mut budget(), &|| false),
                Err(Error::BeforeMismatch)
            ));
            assert!(
                NativeQueryDefinitionReplacementIntent::decode(&wire, &mut budget(), &|| false)
                    .is_err()
            );
            assert!(
                NativeSelectQueryReplacementIntent::decode(&wire, &mut budget(), &|| false)
                    .is_err()
            );
            assert!(
                NativeDeleteQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err()
            );
        }
    }
}

#[test]
fn malformed_late_payload_and_source_kind_cells_refuse_before_owned_allocation() {
    let before = vec![0; 10 * 4096];
    for kind in 1..=4 {
        let wire = literal(&before, kind, -42, "88");
        let reserved = match kind {
            1 | 2 => 114,
            3 => 98,
            4 => 88,
            _ => unreachable!(),
        };
        for offset in [14, 76, 78, reserved, wire.len() - 1] {
            let mut bad = wire.clone();
            bad[offset] = 255;
            assert!(
                matches!(
                    Intent::decode(
                        &bad,
                        &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                        &|| false
                    ),
                    Err(Error::InvalidRecord)
                ),
                "kind {kind}, offset {offset}"
            );
        }
        let mut invalid_date = wire.clone();
        invalid_date[68..76].copy_from_slice(&f64::NAN.to_bits().to_le_bytes());
        assert!(matches!(
            Intent::decode(&invalid_date, &mut budget(), &|| false),
            Err(Error::InvalidRecord)
        ));
        let mut trailing = wire.clone();
        trailing.push(0);
        let total = u32::try_from(trailing.len()).unwrap();
        put32(&mut trailing, 8, total);
        assert!(matches!(
            Intent::decode(&trailing, &mut budget(), &|| false),
            Err(Error::InvalidRecord)
        ));
        let mut source = wire.clone();
        if kind == 4 {
            source[60] = 7;
        } else {
            source[64..68].fill(0);
        }
        assert!(matches!(
            Intent::decode(&source, &mut budget(), &|| false),
            Err(Error::InvalidRecord)
        ));
        assert!(matches!(
            Intent::decode(&wire, &mut ResourceBudget::new(0, 1_000_000, 500_000_000), &|| false),
            Err(Error::Inspect(InspectError::Limit(error))) if error.resource == Resource::Bytes
        ));
        let mut future = wire.clone();
        future[7] = b'9';
        assert!(matches!(
            Intent::decode(&future, &mut budget(), &|| false),
            Err(Error::UnsupportedVersion)
        ));
        assert!(matches!(
            Intent::decode(&wire, &mut budget(), &|| true),
            Err(Error::Inspect(InspectError::Cancelled))
        ));
    }
}

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_constant_original_remains_data_and_refuses_same_checked_journal_without_effects() {
    use tablecraft_io::journal;
    use tablecraft_model::CatalogScope;
    use tablecraft_testkit::{
        fixtures::access::saved_queries::creation::{
            self as creation, replacement::definition as raw,
        },
        support::io::journal::MemoryStorage,
    };

    let source = creation::source("Target", "Before", 42, date());
    let expected = raw::after(
        &source.expected,
        source.native_query_id,
        raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: date(),
        },
        date(),
    );
    let wire = literal(&source.expected, 4, source.native_query_id, "unused");
    let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    assert_eq!(intent.source_native_id(), None);
    assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
    let mut target = MemoryStorage::new(source.expected.clone());
    let mut file = MemoryStorage::new(Vec::new());
    drop(
        journal::prepare_resizable_v3_expected(
            &mut target,
            &mut file,
            &source.expected,
            &expected,
            &mut budget(),
            &|| false,
        )
        .unwrap(),
    );
    let writes = (target.writes, file.writes);
    let journal_bytes = file.bytes.get_ref().clone();
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    assert!(matches!(
        intent.qualify_retained_recovery(
            checked,
            CatalogScope::new(62705),
            &mut budget(),
            &|| false,
        ),
        Err(Error::UnsupportedSource)
    ));
    assert_eq!((target.writes, file.writes), writes);
    assert_eq!(target.bytes.get_ref(), &source.expected);
    assert_eq!(file.bytes.get_ref(), &journal_bytes);
}
