//! Literal TCQC2 framing; neither bytes nor witnesses come from its encoder.
#[cfg(feature = "ace16-create")]
mod recovery;

use super::{
    LocalSelectQueryCreationIntentError as Error, NativeLocalSelectQueryCreationIntent as Intent,
};
use crate::{
    InspectError, NativeLocalSelectProjectionKind as Kind, NativeQueryCreationIntent,
    NativeQueryExpressionEditsIntent, NativeQueryExpressionIntent,
};
use sha2::{Digest, Sha256};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
#[cfg(not(feature = "ace16-create"))]
use tablecraft_io::journal;
#[cfg(not(feature = "ace16-create"))]
use tablecraft_model::CatalogScope;
#[cfg(not(feature = "ace16-create"))]
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::local_select as raw,
    support::io::journal::MemoryStorage,
};

struct Projection<'a> {
    number: Option<u16>,
    name: Option<&'a str>,
    qualifier: Option<&'a str>,
    alias: Option<&'a str>,
}

struct Literal<'a> {
    name: &'a str,
    table: &'a str,
    source_alias: Option<&'a str>,
    query_id: i32,
    source_id: i32,
    definition: u32,
    date: LegacyDateTime,
    projections: &'a [Projection<'a>],
}

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 1_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn literal(before: &[u8], spec: &Literal<'_>) -> Vec<u8> {
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((before.len() as u64).to_le_bytes());
    digest.update(before);

    let mut wire = b"TCQC0002".to_vec();
    wire.extend(0_u32.to_le_bytes());
    wire.extend(2_u16.to_le_bytes());
    wire.extend(u16::from(spec.source_alias.is_some()).to_le_bytes());
    wire.extend((before.len() as u64).to_le_bytes());
    wire.extend(digest.finalize());
    wire.extend(spec.query_id.to_le_bytes());
    wire.extend(spec.source_id.to_le_bytes());
    wire.extend(spec.definition.to_le_bytes());
    wire.extend(spec.date.to_bits().to_le_bytes());
    wire.extend(u32::try_from(spec.projections.len()).unwrap().to_le_bytes());
    for name in [Some(spec.name), Some(spec.table), spec.source_alias] {
        wire.extend(
            u16::try_from(name.map_or(0, str::len))
                .unwrap()
                .to_le_bytes(),
        );
    }
    wire.extend(0_u16.to_le_bytes());
    assert_eq!(wire.len(), 88);
    for name in [Some(spec.name), Some(spec.table), spec.source_alias]
        .into_iter()
        .flatten()
    {
        wire.extend(name.as_bytes());
    }
    for projection in spec.projections {
        wire.extend(projection.number.unwrap_or(0).to_le_bytes());
        let flags = u16::from(projection.qualifier.is_some())
            | (u16::from(projection.alias.is_some()) << 1)
            | (u16::from(projection.name.is_none()) << 2);
        wire.extend(flags.to_le_bytes());
        for name in [projection.name, projection.qualifier, projection.alias] {
            wire.extend(
                u16::try_from(name.map_or(0, str::len))
                    .unwrap()
                    .to_le_bytes(),
            );
        }
        wire.extend(0_u16.to_le_bytes());
        for name in [projection.name, projection.qualifier, projection.alias]
            .into_iter()
            .flatten()
        {
            wire.extend(name.as_bytes());
        }
    }
    let total = u32::try_from(wire.len()).unwrap().to_le_bytes();
    wire[8..12].copy_from_slice(&total);
    wire
}

fn basic<'a>(projections: &'a [Projection<'a>]) -> Literal<'a> {
    Literal {
        name: "Created",
        table: "Items",
        source_alias: None,
        query_id: -17,
        source_id: 7,
        definition: 7,
        date: date(),
        projections,
    }
}

#[test]
fn literal_field_zero_and_wildcard_absence_stay_distinct_with_aliases_repeats_and_dates() {
    let before = vec![0; 9 * 4096];
    let projections = [
        Projection {
            number: None,
            name: None,
            qualifier: None,
            alias: None,
        },
        Projection {
            number: Some(0),
            name: Some("Id"),
            qualifier: Some("P"),
            alias: Some("First"),
        },
        Projection {
            number: Some(0),
            name: Some("iD"),
            qualifier: None,
            alias: None,
        },
        Projection {
            number: None,
            name: None,
            qualifier: Some("p"),
            alias: None,
        },
        Projection {
            number: Some(1),
            name: Some("Score Value: Ω"),
            qualifier: Some("p"),
            alias: Some("Total: 新"),
        },
    ];
    let mut spec = basic(&projections);
    spec.name = "Résumé 新";
    spec.source_alias = Some("P");
    for native_id in [i32::MIN + 1, -17, -1] {
        spec.query_id = native_id;
        let wire = literal(&before, &spec);
        let original = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
        assert_eq!(original.name(), spec.name);
        assert_eq!(original.source_alias(), Some("P"));
        assert_eq!(original.native_query_id(), native_id);
        assert_eq!(original.source_native_id(), 7);
        assert_eq!(original.source_definition_page(), 7);
        assert_eq!(original.captured_at().to_bits(), date().to_bits());
        assert_eq!(
            original.projected_native_numbers(),
            &[None, Some(0), Some(0), None, Some(1)]
        );
        for (actual, expected) in original.projections().iter().zip(&projections) {
            assert_eq!(
                actual.kind(),
                if expected.name.is_none() {
                    Kind::Wildcard
                } else {
                    Kind::Field
                }
            );
            assert_eq!(actual.name(), expected.name);
            assert_eq!(actual.qualifier(), expected.qualifier);
            assert_eq!(actual.alias(), expected.alias);
        }
        assert_eq!(original.encode(&mut budget(), &|| false).unwrap(), wire);
        original
            .verify_before(&before, &mut budget(), &|| false)
            .unwrap();
        assert!(NativeQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err());
        assert!(NativeQueryExpressionIntent::decode(&wire, &mut budget(), &|| false).is_err());
        assert!(NativeQueryExpressionEditsIntent::decode(&wire, &mut budget(), &|| false).is_err());
    }
}

#[test]
fn malformed_geometry_kinds_names_and_late_records_refuse_before_owned_allocation() {
    let before = vec![0; 9 * 4096];
    let projections = [Projection {
        number: Some(0),
        name: Some("Id"),
        qualifier: None,
        alias: None,
    }];
    let wire = literal(&before, &basic(&projections));
    for end in 0..wire.len() {
        assert!(
            Intent::decode(&wire[..end], &mut budget(), &|| false).is_err(),
            "truncation {end}"
        );
    }
    for offset in [0, 8, 12, 14, 15, 76, 80, 82, 84, 86, 87, 88] {
        // NO_CLONE: Each control independently corrupts one literal field while retaining the original golden.
        let mut bad = wire.clone();
        bad[offset] ^= 0x80;
        assert!(
            Intent::decode(&bad, &mut budget(), &|| false).is_err(),
            "offset {offset}"
        );
    }
    let field = 88 + "Created".len() + "Items".len();
    for offset in [
        field + 2,
        field + 3,
        field + 4,
        field + 6,
        field + 8,
        field + 10,
        field + 11,
    ] {
        // NO_CLONE: Each malformed projection is an independent fixture mutation.
        let mut bad = wire.clone();
        bad[offset] ^= 0x80;
        assert!(
            Intent::decode(&bad, &mut budget(), &|| false).is_err(),
            "projection offset {offset}"
        );
    }
    for query_id in [i32::MIN, 0, i32::MAX] {
        let mut spec = basic(&projections);
        spec.query_id = query_id;
        assert!(Intent::decode(&literal(&before, &spec), &mut budget(), &|| false).is_err());
    }
    for length in [0_u64, 1, u64::MAX] {
        // NO_CLONE: Each invalid full-image length owns a separate framing control.
        let mut bad = wire.clone();
        bad[16..24].copy_from_slice(&length.to_le_bytes());
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
    }
    // NO_CLONE: A valid shape with a future family version is distinct from a truncated record.
    let mut future = wire.clone();
    future[7] = b'3';
    assert!(matches!(
        Intent::decode(&future, &mut budget(), &|| false),
        Err(Error::UnsupportedVersion)
    ));
    for byte in [0_u8, 0xff] {
        // NO_CLONE: Invalid UTF8/name controls mutate one payload while retaining the golden.
        let mut bad = wire.clone();
        bad[88] = byte;
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
    }
    let long_name = "x".repeat(65);
    let mut invalid_name = basic(&projections);
    invalid_name.name = &long_name;
    assert!(Intent::decode(&literal(&before, &invalid_name), &mut budget(), &|| false).is_err());
    for invalid in [f64::NAN.to_bits(), f64::INFINITY.to_bits()] {
        // NO_CLONE: Invalid DATE bits mutate a distinct wire while preserving the valid source.
        let mut bad = wire.clone();
        bad[68..76].copy_from_slice(&invalid.to_le_bytes());
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
    }
    for projection in [
        Projection {
            number: None,
            name: None,
            qualifier: None,
            alias: Some("Illegal"),
        },
        Projection {
            number: Some(1),
            name: None,
            qualifier: None,
            alias: None,
        },
        Projection {
            number: Some(0),
            name: Some("*"),
            qualifier: None,
            alias: None,
        },
        Projection {
            number: Some(0),
            name: Some("Id"),
            qualifier: Some("Foreign"),
            alias: None,
        },
    ] {
        assert!(
            Intent::decode(
                &literal(&before, &basic(&[projection])),
                &mut budget(),
                &|| false
            )
            .is_err()
        );
    }
    // An intact first record must not be allocated before detecting a malformed
    // second record, even when no owned-byte budget remains.
    let two = [
        Projection {
            number: Some(0),
            name: Some("Id"),
            qualifier: None,
            alias: None,
        },
        Projection {
            number: Some(1),
            name: Some("Score"),
            qualifier: None,
            alias: None,
        },
    ];
    let mut late = literal(&before, &basic(&two));
    let second = field + 12 + "Id".len();
    late[second + 10] = 1;
    assert!(matches!(
        Intent::decode(
            &late,
            &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
            &|| false
        ),
        Err(Error::InvalidRecord)
    ));
    assert!(
        matches!(Intent::decode(&wire, &mut ResourceBudget::new(0, 1_000_000, 500_000_000), &|| false),
        Err(Error::Inspect(InspectError::Limit(error))) if error.resource == Resource::Bytes)
    );
    assert!(matches!(
        Intent::decode(&wire, &mut budget(), &|| true),
        Err(Error::Inspect(InspectError::Cancelled))
    ));

    for magic in [b"TCQC0001", b"TCQE0001", b"TCQE0002"] {
        // NO_CLONE: Wrong-family controls own their framing mutation and must never trigger decoder retries.
        let mut bad = wire.clone();
        bad[..8].copy_from_slice(magic);
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
    }
}

#[test]
fn data_list_has_only_representation_and_caller_limits_and_binds_every_before_byte() {
    let before = vec![0; 9 * 4096];
    let projections: Vec<_> = (0..300)
        .map(|_| Projection {
            number: Some(0),
            name: Some("Id"),
            qualifier: None,
            alias: None,
        })
        .collect();
    let wire = literal(&before, &basic(&projections));
    let original = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    assert_eq!(original.projections().len(), 300);
    let mut changed = before;
    changed[3 * 4096 + 3000] ^= 1;
    assert!(matches!(
        original.verify_before(&changed, &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
}

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_data_cannot_qualify_native_source_or_write_target() {
    let case = raw::source(
        raw::Case::MissingStorage,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: None,
            projections: &[raw::Projection {
                expression: "[Id]",
                alias: None,
            }],
            captured_at: date(),
        },
    );
    let projections = [Projection {
        number: Some(0),
        name: Some("Id"),
        qualifier: None,
        alias: None,
    }];
    let mut spec = basic(&projections);
    spec.query_id = case.native_query_id;
    let intent = Intent::decode(&literal(&case.before, &spec), &mut budget(), &|| false).unwrap();
    // NO_CLONE: The mutable protocol target is independent of the complete raw BEFORE binding oracle.
    let mut target = MemoryStorage::new(case.before.clone());
    let mut file = MemoryStorage::new(Vec::new());
    drop(
        journal::prepare_resizable_v3_expected(
            &mut target,
            &mut file,
            &case.before,
            &case.expected,
            &mut budget(),
            &|| false,
        )
        .unwrap(),
    );
    let writes = file.writes;
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    assert!(matches!(
        intent
            .qualify_retained_recovery(checked, CatalogScope::new(32010), &mut budget(), &|| false),
        Err(Error::UnsupportedSource)
    ));
    assert_eq!((target.writes, file.writes), (0, writes));
    assert_eq!(target.bytes.get_ref(), &case.before);
}
