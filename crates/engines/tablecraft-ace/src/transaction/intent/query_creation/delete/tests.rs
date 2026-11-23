//! Independent TCQC5 literals validate DELETE role framing before owned allocation.
#[cfg(feature = "ace16-create")]
mod recovery;

use super::{DeleteQueryCreationIntentError as Error, NativeDeleteQueryCreationIntent as Intent};
use crate::{
    InspectError, NativeLocalSelectQueryCreationIntent, NativeQueryCreationIntent,
    NativeQueryDefinitionReplacementIntent, NativeQueryExpressionEditsIntent,
    NativeQueryExpressionIntent, NativeSelectQueryCreationIntent,
    NativeSelectQueryReplacementIntent, NativeUpdateQueryCreationIntent,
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
    fixtures::access::saved_queries::creation::{delete as raw, local_select::Case},
    support::io::journal::MemoryStorage,
};

struct Parameter<'a> {
    name: &'a str,
    tag: u16,
    length: Option<u32>,
}

struct Literal<'a> {
    name: &'a str,
    table: &'a str,
    alias: Option<&'a str>,
    id: i32,
    source: i32,
    definition: u32,
    parameters: &'a [Parameter<'a>],
    targets: Option<&'a [&'a str]>,
    distinct_row: bool,
    selection: Option<&'a str>,
}

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn length16(text: Option<&str>) -> [u8; 2] {
    u16::try_from(text.map_or(0, str::len))
        .unwrap()
        .to_le_bytes()
}

fn basic<'a>(targets: Option<&'a [&'a str]>) -> Literal<'a> {
    Literal {
        name: "CreatedDelete",
        table: "Items",
        alias: None,
        id: -17,
        source: 7,
        definition: 7,
        parameters: &[],
        targets,
        distinct_row: false,
        selection: None,
    }
}

fn literal(before: &[u8], spec: &Literal<'_>) -> Vec<u8> {
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((before.len() as u64).to_le_bytes());
    digest.update(before);

    let mut wire = b"TCQC0005".to_vec();
    wire.extend(0_u32.to_le_bytes());
    wire.extend(5_u16.to_le_bytes());
    let presence = u16::from(spec.alias.is_some()) | (u16::from(spec.selection.is_some()) << 1);
    wire.extend(presence.to_le_bytes());
    wire.extend((before.len() as u64).to_le_bytes());
    wire.extend(digest.finalize());
    wire.extend(spec.id.to_le_bytes());
    wire.extend(spec.source.to_le_bytes());
    wire.extend(spec.definition.to_le_bytes());
    wire.extend(date().to_bits().to_le_bytes());
    let flags = u16::from(spec.targets.is_none()) | if spec.distinct_row { 8 } else { 0 };
    wire.extend(flags.to_le_bytes());
    wire.extend(0_u16.to_le_bytes());
    wire.extend(u32::try_from(spec.parameters.len()).unwrap().to_le_bytes());
    wire.extend(
        u32::try_from(spec.targets.map_or(0, <[_]>::len))
            .unwrap()
            .to_le_bytes(),
    );
    wire.extend(
        u32::try_from(spec.selection.map_or(0, str::len))
            .unwrap()
            .to_le_bytes(),
    );
    for text in [Some(spec.name), Some(spec.table), spec.alias] {
        wire.extend(length16(text));
    }
    wire.extend(0_u16.to_le_bytes());
    assert_eq!(wire.len(), 100);

    for text in [Some(spec.name), Some(spec.table), spec.alias]
        .into_iter()
        .flatten()
    {
        wire.extend(text.as_bytes());
    }
    for parameter in spec.parameters {
        wire.extend(parameter.tag.to_le_bytes());
        wire.extend(u16::from(parameter.length.is_some()).to_le_bytes());
        wire.extend(parameter.length.unwrap_or(0).to_le_bytes());
        wire.extend(length16(Some(parameter.name)));
        wire.extend(0_u16.to_le_bytes());
        wire.extend(parameter.name.as_bytes());
    }
    for target in spec.targets.unwrap_or(&[]) {
        wire.extend(u32::try_from(target.len()).unwrap().to_le_bytes());
        wire.extend(0_u32.to_le_bytes());
        wire.extend(target.as_bytes());
    }
    if let Some(selection) = spec.selection {
        wire.extend(selection.as_bytes());
    }
    let total = u32::try_from(wire.len()).unwrap().to_le_bytes();
    wire[8..12].copy_from_slice(&total);
    wire
}

#[test]
fn literal_delete_modes_parameters_and_creation_ids_retain_their_distinct_language() {
    let before = vec![0; 12 * 4096];
    let names = [
        "Any", "Yes", "Byte", "Short", "Long", "Money", "Single", "Double", "Date", "Bytes",
        "Text", "Blob", "Guid",
    ];
    let tags = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 15];
    let parameters: Vec<_> = names
        .iter()
        .zip(tags)
        .map(|(name, tag)| Parameter {
            name,
            tag,
            length: (tag == 10).then_some(31),
        })
        .collect();
    let targets = ["[P].[Id]", "[Table2].[col1]"];
    for target_mode in [None, Some(&targets[..])] {
        for distinct_row in [false, true] {
            for id in [i32::MIN + 1, -17, -1] {
                let mut spec = basic(target_mode);
                spec.parameters = &parameters;
                spec.alias = Some("P");
                spec.selection = Some("NeverRunMe([Text]) IS NOT NULL");
                spec.distinct_row = distinct_row;
                spec.id = id;
                let wire = literal(&before, &spec);
                let decoded = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
                assert_eq!(decoded.name(), "CreatedDelete");
                assert_eq!(decoded.native_query_id(), id);
                assert_eq!(decoded.source_native_id(), 7);
                assert_eq!(decoded.source_definition_page(), 7);
                assert_eq!(decoded.before_length(), before.len() as u64);
                assert_eq!(decoded.captured_at().to_bits(), date().to_bits());
                let body = decoded.declaration();
                assert_eq!(body.table(), "Items");
                assert_eq!(body.source_alias(), Some("P"));
                assert_eq!(body.parameters().len(), 13);
                assert_eq!(body.distinct_row(), distinct_row);
                assert_eq!(body.selection(), spec.selection);
                match target_mode {
                    None => assert!(body.targets().is_none()),
                    Some(expected) => assert_eq!(body.targets().unwrap(), expected),
                }
                assert_eq!(decoded.encode(&mut budget(), &|| false).unwrap(), wire);
                decoded
                    .verify_before(&before, &mut budget(), &|| false)
                    .unwrap();
                assert!(
                    NativeQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err()
                );
                assert!(
                    NativeLocalSelectQueryCreationIntent::decode(&wire, &mut budget(), &|| false)
                        .is_err()
                );
                assert!(
                    NativeSelectQueryCreationIntent::decode(&wire, &mut budget(), &|| false)
                        .is_err()
                );
                assert!(
                    NativeUpdateQueryCreationIntent::decode(&wire, &mut budget(), &|| false)
                        .is_err()
                );
                assert!(
                    NativeSelectQueryReplacementIntent::decode(&wire, &mut budget(), &|| false)
                        .is_err()
                );
                assert!(
                    NativeQueryDefinitionReplacementIntent::decode(&wire, &mut budget(), &|| false)
                        .is_err()
                );
                assert!(
                    NativeQueryExpressionIntent::decode(&wire, &mut budget(), &|| false).is_err()
                );
                assert!(
                    NativeQueryExpressionEditsIntent::decode(&wire, &mut budget(), &|| false)
                        .is_err()
                );
            }
        }
    }
}

#[test]
fn late_malformed_targets_and_where_refuse_before_owned_allocation_but_valid_data_is_paid() {
    let before = vec![0; 12 * 4096];
    let targets = ["[P].[Id]", "[Table2].[col1]"];
    let mut spec = basic(Some(&targets));
    spec.selection = Some("[Id] > 7");
    let wire = literal(&before, &spec);
    let second = 100 + "CreatedDelete".len() + "Items".len() + 8 + targets[0].len();
    for offset in [second + 4, second + 8, wire.len() - 1] {
        let mut bad = wire.clone();
        bad[offset] = if offset == second + 4 { 1 } else { 255 };
        assert!(
            matches!(
                Intent::decode(
                    &bad,
                    &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                    &|| false
                ),
                Err(Error::InvalidRecord)
            ),
            "late offset {offset}"
        );
    }
    for length in 0..wire.len() {
        assert!(
            Intent::decode(&wire[..length], &mut budget(), &|| false).is_err(),
            "truncation {length}"
        );
    }
    for offset in [8, 12, 14, 76, 78, 80, 84, 88, 92, 94, 96, 98] {
        let mut bad = wire.clone();
        bad[offset] ^= 0x80;
        assert!(
            Intent::decode(&bad, &mut budget(), &|| false).is_err(),
            "header offset {offset}"
        );
    }
    for id in [i32::MIN, 0, i32::MAX] {
        spec.id = id;
        assert!(Intent::decode(&literal(&before, &spec), &mut budget(), &|| false).is_err());
    }
    spec.id = -17;
    for mode in [0_u16, 1, 2, 9, 0x8000] {
        let mut bad = wire.clone();
        bad[76..78].copy_from_slice(&mode.to_le_bytes());
        if mode == 0 {
            assert!(Intent::decode(&bad, &mut budget(), &|| false).is_ok());
        } else {
            assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
        }
    }
    let mut trailing = wire.clone();
    trailing.push(7);
    let total = u32::try_from(trailing.len()).unwrap().to_le_bytes();
    trailing[8..12].copy_from_slice(&total);
    assert!(matches!(
        Intent::decode(
            &trailing,
            &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
            &|| false
        ),
        Err(Error::InvalidRecord)
    ));
    assert!(matches!(
        Intent::decode(
            &literal(&before, &basic(Some(&[]))),
            &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
            &|| false
        ),
        Err(Error::InvalidRecord)
    ));
    for bits in [f64::NAN.to_bits(), f64::INFINITY.to_bits()] {
        let mut bad = wire.clone();
        bad[68..76].copy_from_slice(&bits.to_le_bytes());
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
    }

    for version in *b"123469" {
        let mut bad = wire.clone();
        bad[7] = version;
        assert!(matches!(
            Intent::decode(&bad, &mut budget(), &|| false),
            Err(Error::UnsupportedVersion)
        ));
    }
    let duplicate = [
        Parameter {
            name: "P",
            tag: 4,
            length: None,
        },
        Parameter {
            name: "p",
            tag: 7,
            length: None,
        },
    ];
    let unknown = [Parameter {
        name: "P",
        tag: 12,
        length: None,
    }];
    let binary_length = [Parameter {
        name: "P",
        tag: 9,
        length: Some(7),
    }];
    let empty_text = [Parameter {
        name: "P",
        tag: 10,
        length: Some(0),
    }];
    for parameters in [&duplicate[..], &unknown, &binary_length, &empty_text] {
        let mut invalid = basic(Some(&targets));
        invalid.parameters = parameters;
        assert!(matches!(
            Intent::decode(
                &literal(&before, &invalid),
                &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                &|| false
            ),
            Err(Error::InvalidRecord)
        ));
    }

    for target in ["", " ", "A\0B"] {
        let invalid = [target];
        assert!(matches!(
            Intent::decode(
                &literal(&before, &basic(Some(&invalid))),
                &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                &|| false
            ),
            Err(Error::InvalidRecord)
        ));
    }
    assert!(matches!(Intent::decode(&wire,
        &mut ResourceBudget::new(0, 1_000_000, 500_000_000), &|| false),
        Err(Error::Inspect(InspectError::Limit(error))) if error.resource == Resource::Bytes));
    assert!(matches!(
        Intent::decode(&wire, &mut budget(), &|| true),
        Err(Error::Inspect(InspectError::Cancelled))
    ));
}

#[test]
fn unicode_prompt_long_target_and_full_before_digest_keep_separate_geometry() {
    let before = vec![0; 12 * 4096];
    let prompt = "新".repeat(255);
    let target = format!("[Unresolved].{}", "long新".repeat(600));
    let targets = [&target[..]];
    let parameters = [Parameter {
        name: &prompt,
        tag: 4,
        length: None,
    }];
    let mut spec = basic(Some(&targets));
    spec.parameters = &parameters;
    let wire = literal(&before, &spec);
    let decoded = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    assert_eq!(decoded.declaration().parameters()[0].name(), prompt);
    assert_eq!(decoded.declaration().targets().unwrap()[0], target);
    assert_eq!(decoded.encode(&mut budget(), &|| false).unwrap(), wire);
    let mut changed = before;
    changed[3 * 4096 + 3000] ^= 1;
    assert!(matches!(
        decoded.verify_before(&changed, &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
}

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_delete_data_cannot_qualify_native_effects() {
    let source = raw::source(
        Case::MissingStorage,
        raw::Request {
            destination: "CreatedDelete",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: None,
            distinct_row: false,
            selection: Some("[Id] > 7"),
            captured_at: date(),
        },
    );
    let mut spec = basic(None);
    spec.id = source.native_query_id;
    spec.source = source.source_native_id;
    spec.definition = source.source_definition_page;
    spec.selection = Some("[Id] > 7");
    let decoded =
        Intent::decode(&literal(&source.before, &spec), &mut budget(), &|| false).unwrap();
    let mut target = MemoryStorage::new(source.before.clone());
    let mut file = MemoryStorage::new(Vec::new());
    drop(
        journal::prepare_resizable_v3_expected(
            &mut target,
            &mut file,
            &source.before,
            &source.expected,
            &mut budget(),
            &|| false,
        )
        .unwrap(),
    );
    let writes = (target.writes, file.writes);
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    assert!(matches!(
        decoded.qualify_retained_recovery(
            checked,
            CatalogScope::new(62500),
            &mut budget(),
            &|| false
        ),
        Err(Error::UnsupportedSource)
    ));
    assert_eq!((target.writes, file.writes), writes);
    assert_eq!(target.bytes.get_ref(), &source.before);
}
