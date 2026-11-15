//! Independent TCQC4 frames, not bytes emitted by the production codec.
#[cfg(feature = "ace16-create")]
mod recovery;

use super::{NativeUpdateQueryCreationIntent as Intent, UpdateQueryCreationIntentError as Error};
use crate::{
    InspectError, NativeLocalSelectQueryCreationIntent, NativeQueryCreationIntent,
    NativeQueryExpressionEditsIntent, NativeQueryExpressionIntent, NativeSelectQueryCreationIntent,
    NativeSelectQueryReplacementIntent,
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
    fixtures::access::saved_queries::creation::{local_select::Case, update as raw},
    support::io::journal::MemoryStorage,
};

struct Parameter<'a> {
    name: &'a str,
    tag: u16,
    length: Option<u32>,
}

struct Assignment<'a> {
    target: &'a str,
    expression: &'a str,
}

struct Literal<'a> {
    name: &'a str,
    table: &'a str,
    source_alias: Option<&'a str>,
    query_id: i32,
    source_id: i32,
    definition: u32,
    parameters: &'a [Parameter<'a>],
    assignments: &'a [Assignment<'a>],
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

fn literal(before: &[u8], spec: &Literal<'_>) -> Vec<u8> {
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((before.len() as u64).to_le_bytes());
    digest.update(before);
    let mut bytes = b"TCQC0004".to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes());
    let presence =
        u16::from(spec.source_alias.is_some()) | (u16::from(spec.selection.is_some()) << 1);
    bytes.extend(presence.to_le_bytes());
    bytes.extend((before.len() as u64).to_le_bytes());
    bytes.extend(digest.finalize());
    bytes.extend(spec.query_id.to_le_bytes());
    bytes.extend(spec.source_id.to_le_bytes());
    bytes.extend(spec.definition.to_le_bytes());
    bytes.extend(date().to_bits().to_le_bytes());
    bytes.extend(u32::try_from(spec.parameters.len()).unwrap().to_le_bytes());
    bytes.extend(u32::try_from(spec.assignments.len()).unwrap().to_le_bytes());
    bytes.extend(
        u32::try_from(spec.selection.map_or(0, str::len))
            .unwrap()
            .to_le_bytes(),
    );
    for text in [Some(spec.name), Some(spec.table), spec.source_alias] {
        bytes.extend(length16(text));
    }
    bytes.extend(0_u16.to_le_bytes());
    assert_eq!(bytes.len(), 96);

    for text in [Some(spec.name), Some(spec.table), spec.source_alias]
        .into_iter()
        .flatten()
    {
        bytes.extend(text.as_bytes());
    }
    for parameter in spec.parameters {
        bytes.extend(parameter.tag.to_le_bytes());
        bytes.extend(u16::from(parameter.length.is_some()).to_le_bytes());
        bytes.extend(parameter.length.unwrap_or(0).to_le_bytes());
        bytes.extend(length16(Some(parameter.name)));
        bytes.extend(0_u16.to_le_bytes());
        bytes.extend(parameter.name.as_bytes());
    }
    for assignment in spec.assignments {
        bytes.extend(length16(Some(assignment.target)));
        bytes.extend(0_u16.to_le_bytes());
        bytes.extend(
            u32::try_from(assignment.expression.len())
                .unwrap()
                .to_le_bytes(),
        );
        bytes.extend(assignment.target.as_bytes());
        bytes.extend(assignment.expression.as_bytes());
    }
    if let Some(selection) = spec.selection {
        bytes.extend(selection.as_bytes());
    }
    let total = u32::try_from(bytes.len()).unwrap().to_le_bytes();
    bytes[8..12].copy_from_slice(&total);
    bytes
}

fn basic<'a>(assignments: &'a [Assignment<'a>]) -> Literal<'a> {
    Literal {
        name: "CreatedUpdate",
        table: "Items",
        source_alias: None,
        query_id: -17,
        source_id: 7,
        definition: 7,
        parameters: &[],
        assignments,
        selection: None,
    }
}

#[test]
fn literal_update_roles_preserve_unbound_name2_order_prompts_and_distinct_family() {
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
            length: (tag == 10).then_some(7),
        })
        .collect();
    let assignments = [
        Assignment {
            target: "[Table2].[col1]",
            expression: "[Text]",
        },
        Assignment {
            target: "[Items].[Score]",
            expression: "[Table2].[col3]",
        },
    ];
    let mut spec = basic(&assignments);
    spec.parameters = &parameters;
    spec.source_alias = Some("P");
    spec.selection = Some("[Table2].[col1] Is Not Null");
    for id in [i32::MIN + 1, -17, -1] {
        spec.query_id = id;
        let wire = literal(&before, &spec);
        let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
        assert_eq!(intent.native_query_id(), id);
        assert_eq!(intent.source_native_id(), 7);
        assert_eq!(intent.source_definition_page(), 7);
        assert_eq!(intent.before_length(), before.len() as u64);
        assert_eq!(intent.captured_at().to_bits(), date().to_bits());
        let declaration = intent.declaration();
        assert_eq!(declaration.name(), "CreatedUpdate");
        assert_eq!(declaration.table(), "Items");
        assert_eq!(declaration.source_alias(), Some("P"));
        assert_eq!(declaration.parameters().len(), 13);
        assert_eq!(declaration.selection(), spec.selection);
        for (actual, expected) in declaration.assignments().iter().zip(&assignments) {
            assert_eq!(actual.target(), expected.target);
            assert_eq!(actual.expression(), expected.expression);
        }
        assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
        intent
            .verify_before(&before, &mut budget(), &|| false)
            .unwrap();
        assert!(NativeQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err());
        assert!(
            NativeLocalSelectQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err()
        );
        assert!(NativeSelectQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err());
        assert!(
            NativeSelectQueryReplacementIntent::decode(&wire, &mut budget(), &|| false).is_err()
        );
        assert!(NativeQueryExpressionIntent::decode(&wire, &mut budget(), &|| false).is_err());
        assert!(NativeQueryExpressionEditsIntent::decode(&wire, &mut budget(), &|| false).is_err());
    }
}

#[test]
fn malformed_late_assignment_is_rejected_before_owned_allocation() {
    let before = vec![0; 12 * 4096];
    let assignments = [
        Assignment {
            target: "[Id]",
            expression: "1",
        },
        Assignment {
            target: "[Score]",
            expression: "[Score] + 7",
        },
    ];
    let wire = literal(&before, &basic(&assignments));
    for end in 0..wire.len() {
        assert!(
            Intent::decode(&wire[..end], &mut budget(), &|| false).is_err(),
            "truncation {end}"
        );
    }
    for offset in [0, 8, 12, 14, 76, 80, 84, 88, 90, 92, 94] {
        let mut bad = wire.clone();
        bad[offset] ^= 0x80;
        assert!(
            Intent::decode(&bad, &mut budget(), &|| false).is_err(),
            "offset {offset}"
        );
    }
    let second = 96 + "CreatedUpdate".len() + "Items".len() + 8 + "[Id]".len() + 1;
    for offset in [second + 2, second + 8, wire.len() - 1] {
        let mut bad = wire.clone();
        bad[offset] = if offset == second + 2 { 1 } else { 255 };
        assert!(matches!(
            Intent::decode(
                &bad,
                &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                &|| false
            ),
            Err(Error::InvalidRecord)
        ));
    }
    for id in [i32::MIN, 0, i32::MAX] {
        let mut spec = basic(&assignments);
        spec.query_id = id;
        assert!(Intent::decode(&literal(&before, &spec), &mut budget(), &|| false).is_err());
    }
    for version in [b'1', b'2', b'3', b'9'] {
        let mut bad = wire.clone();
        bad[7] = version;
        assert!(matches!(
            Intent::decode(&bad, &mut budget(), &|| false),
            Err(Error::UnsupportedVersion)
        ));
    }
    for bits in [f64::NAN.to_bits(), f64::INFINITY.to_bits()] {
        let mut bad = wire.clone();
        bad[68..76].copy_from_slice(&bits.to_le_bytes());
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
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
    let binary_length = [Parameter {
        name: "B",
        tag: 9,
        length: Some(7),
    }];
    let zero_text = [Parameter {
        name: "T",
        tag: 10,
        length: Some(0),
    }];
    for parameters in [&duplicate[..], &binary_length, &zero_text] {
        let mut spec = basic(&assignments);
        spec.parameters = parameters;
        assert!(matches!(
            Intent::decode(
                &literal(&before, &spec),
                &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
                &|| false
            ),
            Err(Error::InvalidRecord)
        ));
    }
    for (target, expression) in [("", "1"), ("[Id]", ""), ("A\0B", "1"), ("[Id]", "1\0")] {
        let invalid = [Assignment { target, expression }];
        assert!(
            Intent::decode(&literal(&before, &basic(&invalid)), &mut budget(), &|| {
                false
            })
            .is_err()
        );
    }
    let long_target = "新".repeat(256);
    let invalid = [Assignment {
        target: &long_target,
        expression: "1",
    }];
    assert!(
        Intent::decode(&literal(&before, &basic(&invalid)), &mut budget(), &|| {
            false
        })
        .is_err()
    );
    assert!(matches!(
        Intent::decode(
            &wire,
            &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
            &|| false,
        ),
        Err(Error::Inspect(InspectError::Limit(error))) if error.resource == Resource::Bytes
    ));
    assert!(matches!(
        Intent::decode(&wire, &mut budget(), &|| true),
        Err(Error::Inspect(InspectError::Cancelled))
    ));
}

#[test]
fn unicode_prompt_and_name2_retain_utf16_geometry_and_full_before_binding() {
    let before = vec![0; 12 * 4096];
    let prompt = "新".repeat(255);
    let assignments = [Assignment {
        target: &prompt,
        expression: "[Unresolved].[Value]",
    }];
    let parameters = [Parameter {
        name: &prompt,
        tag: 4,
        length: None,
    }];
    let mut spec = basic(&assignments);
    spec.parameters = &parameters;
    let wire = literal(&before, &spec);
    let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    assert_eq!(intent.declaration().parameters()[0].name(), prompt);
    assert_eq!(intent.declaration().assignments()[0].target(), prompt);
    assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
    let mut changed = before;
    changed[3 * 4096 + 3000] ^= 1;
    assert!(matches!(
        intent.verify_before(&changed, &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
}

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_update_data_never_qualifies_a_native_write() {
    let case = raw::source(
        Case::MissingStorage,
        raw::Request {
            destination: "CreatedUpdate",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: &[raw::Assignment {
                target: "[Score]",
                expression: "99",
            }],
            selection: None,
            captured_at: date(),
        },
    );
    let assignments = [Assignment {
        target: "[Score]",
        expression: "99",
    }];
    let mut spec = basic(&assignments);
    spec.query_id = case.native_query_id;
    let wire = literal(&case.before, &spec);
    let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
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
    let writes = (target.writes, file.writes);
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    assert!(matches!(
        intent
            .qualify_retained_recovery(checked, CatalogScope::new(55400), &mut budget(), &|| false),
        Err(Error::UnsupportedSource)
    ));
    assert_eq!((target.writes, file.writes), writes);
    assert_eq!(target.bytes.get_ref(), &case.before);
}
