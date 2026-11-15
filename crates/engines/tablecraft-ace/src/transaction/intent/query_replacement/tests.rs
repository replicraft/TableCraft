//! Independent TCQR1 bytes; no production encoder supplies the wire oracle.
#[cfg(feature = "ace16-create")]
mod recovery;

use super::{
    NativeSelectQueryReplacementIntent as Intent, SelectQueryReplacementIntentError as Error,
};
use crate::{
    InspectError, NativeLocalSelectQueryCreationIntent, NativeQueryCreationIntent,
    NativeQueryExpressionEditsIntent, NativeQueryExpressionIntent, NativeSelectQueryCreationIntent,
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
    fixtures::access::saved_queries::creation::{
        local_select::Case, replacement as raw, select as declarations,
    },
    support::io::journal::MemoryStorage,
};

struct Parameter<'a> {
    name: &'a str,
    tag: u16,
    length: Option<u32>,
}

struct Projection<'a> {
    kind: u8,
    number: u16,
    body: &'a str,
    qualifier: Option<&'a str>,
    alias: Option<&'a str>,
}

struct Sort<'a> {
    expression: &'a str,
    descending: bool,
}

struct Literal<'a> {
    name: &'a str,
    table: &'a str,
    source_alias: Option<&'a str>,
    query_id: i32,
    source_id: i32,
    definition: u32,
    flags: u16,
    top: u32,
    parameters: &'a [Parameter<'a>],
    projections: &'a [Projection<'a>],
    selection: Option<&'a str>,
    groups: &'a [&'a str],
    having: Option<&'a str>,
    sorts: &'a [Sort<'a>],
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
    let mut bytes = b"TCQR0001".to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    let presence = u16::from(spec.source_alias.is_some())
        | (u16::from(spec.selection.is_some()) << 1)
        | (u16::from(spec.having.is_some()) << 2);
    bytes.extend(presence.to_le_bytes());
    bytes.extend((before.len() as u64).to_le_bytes());
    bytes.extend(digest.finalize());
    bytes.extend(spec.query_id.to_le_bytes());
    bytes.extend(spec.source_id.to_le_bytes());
    bytes.extend(spec.definition.to_le_bytes());
    bytes.extend(date().to_bits().to_le_bytes());
    bytes.extend(spec.flags.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(spec.top.to_le_bytes());
    for count in [
        spec.parameters.len(),
        spec.projections.len(),
        spec.groups.len(),
        spec.sorts.len(),
    ] {
        bytes.extend(u32::try_from(count).unwrap().to_le_bytes());
    }
    for text in [spec.selection, spec.having] {
        bytes.extend(
            u32::try_from(text.map_or(0, str::len))
                .unwrap()
                .to_le_bytes(),
        );
    }
    for text in [Some(spec.name), Some(spec.table), spec.source_alias] {
        bytes.extend(length16(text));
    }
    bytes.extend(0_u16.to_le_bytes());
    assert_eq!(bytes.len(), 116);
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
    for projection in spec.projections {
        bytes.extend(projection.number.to_le_bytes());
        bytes.push(projection.kind);
        bytes.push(
            u8::from(projection.qualifier.is_some()) | (u8::from(projection.alias.is_some()) << 1),
        );
        bytes.extend(u32::try_from(projection.body.len()).unwrap().to_le_bytes());
        bytes.extend(length16(projection.qualifier));
        bytes.extend(length16(projection.alias));
        bytes.extend(0_u32.to_le_bytes());
        for text in [
            Some(projection.body),
            projection.qualifier,
            projection.alias,
        ]
        .into_iter()
        .flatten()
        {
            bytes.extend(text.as_bytes());
        }
    }
    if let Some(text) = spec.selection {
        bytes.extend(text.as_bytes());
    }
    for expression in spec.groups {
        bytes.extend(u32::try_from(expression.len()).unwrap().to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend(expression.as_bytes());
    }
    if let Some(text) = spec.having {
        bytes.extend(text.as_bytes());
    }
    for sort in spec.sorts {
        bytes.extend(u32::try_from(sort.expression.len()).unwrap().to_le_bytes());
        bytes.extend(u16::from(sort.descending).to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
        bytes.extend(sort.expression.as_bytes());
    }
    let total = u32::try_from(bytes.len()).unwrap().to_le_bytes();
    bytes[8..12].copy_from_slice(&total);
    bytes
}

fn basic<'a>(projections: &'a [Projection<'a>]) -> Literal<'a> {
    Literal {
        name: "Target",
        table: "Items",
        source_alias: None,
        query_id: -17,
        source_id: 7,
        definition: 7,
        flags: 0,
        top: 0,
        parameters: &[],
        projections,
        selection: None,
        groups: &[],
        having: None,
        sorts: &[],
    }
}

#[test]
fn literal_all_role_headers_parameters_and_projection_kinds_retain_exact_data() {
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
    let projections = [
        Projection {
            kind: 0,
            number: 0,
            body: "Id",
            qualifier: Some("P"),
            alias: Some("Key"),
        },
        Projection {
            kind: 1,
            number: 0,
            body: "",
            qualifier: Some("p"),
            alias: None,
        },
        Projection {
            kind: 2,
            number: 0,
            body: "Sum([P].[Score])",
            qualifier: None,
            alias: Some("Total"),
        },
    ];
    let sorts = [Sort {
        expression: "[Total]",
        descending: true,
    }];
    let mut spec = basic(&projections);
    spec.name = "Résumé 新";
    spec.source_alias = Some("P");
    spec.parameters = &parameters;
    spec.flags = 50;
    spec.top = 25;
    spec.selection = Some("([P].[Score] >= [Long])");
    spec.groups = &["[P].[Id]"];
    spec.having = Some("(Sum([P].[Score]) > 0)");
    spec.sorts = &sorts;
    for query_id in [i32::MIN, i32::MIN + 1, -17, -1, 0, 17, i32::MAX] {
        spec.query_id = query_id;
        let wire = literal(&before, &spec);
        let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
        assert_eq!(intent.name(), spec.name);
        assert_eq!(intent.native_query_id(), query_id);
        assert_eq!(intent.source_native_id(), 7);
        assert_eq!(intent.source_definition_page(), 7);
        assert_eq!(intent.captured_update().to_bits(), date().to_bits());
        assert_eq!(intent.projected_native_numbers(), &[Some(0), None, None]);
        let declaration = intent.declaration();
        assert_eq!(declaration.source_alias(), Some("P"));
        assert_eq!(declaration.parameters().len(), 13);
        assert_eq!(declaration.selection(), spec.selection);
        assert!(
            declaration
                .group_by()
                .iter()
                .map(String::as_str)
                .eq(spec.groups.iter().copied())
        );
        assert_eq!(declaration.having(), spec.having);
        assert_eq!(declaration.order_by()[0].expression(), "[Total]");
        assert!(declaration.order_by()[0].descending());
        assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
        intent
            .verify_before(&before, &mut budget(), &|| false)
            .unwrap();
        assert!(NativeSelectQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err());
        assert!(NativeQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err());
        assert!(
            NativeLocalSelectQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err()
        );
        assert!(NativeQueryExpressionIntent::decode(&wire, &mut budget(), &|| false).is_err());
        assert!(NativeQueryExpressionEditsIntent::decode(&wire, &mut budget(), &|| false).is_err());
    }
}

#[test]
fn late_sort_corruption_and_header_body_controls_preflight_before_owned_allocation() {
    let before = vec![0; 12 * 4096];
    let projections = [Projection {
        kind: 0,
        number: 0,
        body: "Id",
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
    for offset in [
        0, 8, 12, 14, 76, 78, 84, 88, 92, 96, 100, 104, 108, 110, 114,
    ] {
        // NO_CLONE: Each malformed fixture owns its mutation independently of the literal golden.
        let mut bad = wire.clone();
        bad[offset] ^= 0x80;
        assert!(
            Intent::decode(&bad, &mut budget(), &|| false).is_err(),
            "offset {offset}"
        );
    }
    // NO_CLONE: A future replacement family is an independent version control,
    // not a truncated TCQR1 record or an excuse to retry an older decoder.
    let mut future = wire.clone();
    future[7] = b'9';
    assert!(matches!(
        Intent::decode(&future, &mut budget(), &|| false),
        Err(Error::UnsupportedVersion)
    ));
    let first = 116 + "Target".len() + "Items".len();
    for offset in [
        first + 2,
        first + 3,
        first + 4,
        first + 8,
        first + 10,
        first + 12,
    ] {
        // NO_CLONE: Each invalid projection keeps an untouched source golden for the next control.
        let mut bad = wire.clone();
        bad[offset] = 255;
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
    }
    for bits in [f64::NAN.to_bits(), f64::INFINITY.to_bits()] {
        // NO_CLONE: Each invalid DATE fixture retains the complete valid original separately.
        let mut bad = wire.clone();
        bad[68..76].copy_from_slice(&bits.to_le_bytes());
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
    }
    for flags in [1, 4, 10, 32] {
        let mut spec = basic(&projections);
        spec.flags = flags;
        assert!(Intent::decode(&literal(&before, &spec), &mut budget(), &|| false).is_err());
    }
    let duplicate = [
        Parameter {
            name: "Floor",
            tag: 4,
            length: None,
        },
        Parameter {
            name: "floor",
            tag: 7,
            length: None,
        },
    ];
    let binary_length = [Parameter {
        name: "Bytes",
        tag: 9,
        length: Some(7),
    }];
    let zero_text = [Parameter {
        name: "Text",
        tag: 10,
        length: Some(0),
    }];
    for parameters in [&duplicate[..], &binary_length, &zero_text] {
        let mut spec = basic(&projections);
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
    for byte in [0, 255] {
        // NO_CLONE: Invalid control/UTF8 payloads are independent literal mutations.
        let mut bad = wire.clone();
        bad[116] = byte;
        assert!(Intent::decode(&bad, &mut budget(), &|| false).is_err());
    }
    let sorts = [Sort {
        expression: "[Id]",
        descending: false,
    }];
    let mut spec = basic(&projections);
    spec.sorts = &sorts;
    let mut late = literal(&before, &spec);
    let sort = late.len() - "[Id]".len() - 8;
    late[sort + 6] = 1;
    assert!(matches!(
        Intent::decode(
            &late,
            &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
            &|| false
        ),
        Err(Error::InvalidRecord)
    ));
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
fn large_ordered_metadata_and_long_literal_prompt_keep_only_representation_limits() {
    let before = vec![0; 12 * 4096];
    let projections: Vec<_> = (0..300)
        .map(|_| Projection {
            kind: 0,
            number: 0,
            body: "Id",
            qualifier: None,
            alias: None,
        })
        .collect();
    let prompt = format!("{}!Prompt", "p".repeat(80));
    let parameters = [Parameter {
        name: &prompt,
        tag: 10,
        length: None,
    }];
    let mut spec = basic(&projections);
    spec.parameters = &parameters;
    let wire = literal(&before, &spec);
    let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    assert_eq!(intent.declaration().projections().len(), 300);
    assert_eq!(intent.declaration().parameters()[0].name(), prompt);
    let mut changed = before;
    changed[3 * 4096 + 3000] ^= 1;
    assert!(matches!(
        intent.verify_before(&changed, &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
}

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_decodes_replacement_data_but_never_obtains_recovery_effects() {
    let projections = [declarations::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let request = declarations::Request {
        destination: "Target",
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
        captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
    };
    let case = raw::source(Case::Ordinary, request, request, date());
    let projections = [Projection {
        kind: 0,
        number: 0,
        body: "Id",
        qualifier: None,
        alias: None,
    }];
    let mut spec = basic(&projections);
    spec.query_id = case.native_query_id;
    let wire = literal(&case.before, &spec);
    let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
    // NO_CLONE: Mutable protocol custody must not alias the independent BEFORE.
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
    let qualified =
        intent
            .qualify_retained_recovery(checked, CatalogScope::new(59210), &mut budget(), &|| false);
    assert!(matches!(qualified, Err(Error::UnsupportedSource)));
    assert_eq!((target.writes, file.writes), (0, writes));
    assert_eq!(target.bytes.get_ref(), &case.before);
}
