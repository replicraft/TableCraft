//! Independent TCQR2 framing and effect-free journal-only qualification.
#[cfg(feature = "ace16-create")]
mod recovery;

use super::{
    NativeQueryDefinitionReplacementIntent as Intent,
    QueryDefinitionReplacementIntentError as Error,
};
use crate::{
    InspectError, NativeLocalSelectQueryCreationIntent, NativeQueryCreationIntent,
    NativeQueryExpressionEditsIntent, NativeQueryExpressionIntent, NativeSelectQueryCreationIntent,
    NativeSelectQueryReplacementIntent, NativeUpdateQueryCreationIntent,
    QueryDefinitionReplacementBody,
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
        local_select::Case, replacement::definition as raw, update,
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

struct Assignment<'a> {
    target: &'a str,
    expression: &'a str,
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
    assignments: Option<&'a [Assignment<'a>]>,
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
    let mut bytes = b"TCQR0002".to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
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
    bytes.extend(
        if spec.assignments.is_some() {
            2_u16
        } else {
            1_u16
        }
        .to_le_bytes(),
    );
    bytes.extend(spec.top.to_le_bytes());
    for count in [
        spec.parameters.len(),
        spec.assignments
            .map_or(spec.projections.len(), |values| values.len()),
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
    if let Some(assignments) = spec.assignments {
        for assignment in assignments {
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
        query_id: -2147483640,
        source_id: 7,
        definition: 7,
        flags: 0,
        top: 0,
        parameters: &[],
        projections,
        assignments: None,
        selection: None,
        groups: &[],
        having: None,
        sorts: &[],
    }
}

#[test]
fn explicit_body_kind_and_full_signed_retained_identity_are_independent_literal_facts() {
    let before = vec![0; 10 * 4096];
    let projections = [Projection {
        kind: 0,
        number: 0,
        body: "Id",
        qualifier: None,
        alias: Some("Key"),
    }];
    let assignments = [Assignment {
        target: "[Table2].[col1]",
        expression: "[Table2].[col3] + [Floor]",
    }];
    let parameters = [Parameter {
        name: "Floor",
        tag: 4,
        length: None,
    }];
    for query_id in [i32::MIN, -1, 0, 1, i32::MAX] {
        for update_body in [false, true] {
            let mut spec = basic(if update_body { &[] } else { &projections });
            spec.query_id = query_id;
            spec.parameters = &parameters;
            spec.selection = Some("[Items].[Id] >= [Floor]");
            if update_body {
                spec.assignments = Some(&assignments);
            }
            let wire = literal(&before, &spec);
            assert_eq!(&wire[..8], b"TCQR0002");
            assert_eq!(
                &wire[78..80],
                &(if update_body { 2_u16 } else { 1_u16 }).to_le_bytes()
            );
            let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
            assert_eq!(intent.native_query_id(), query_id);
            assert_eq!(intent.name(), "Target");
            assert_eq!(intent.captured_update(), date());
            intent
                .verify_before(&before, &mut budget(), &|| false)
                .unwrap();
            match intent.body() {
                QueryDefinitionReplacementBody::Constant(_)
                | QueryDefinitionReplacementBody::Delete(_) => {
                    panic!("TCQR2 decoded a body outside its closed language")
                }
                QueryDefinitionReplacementBody::Select(body) => {
                    assert!(!update_body);
                    assert_eq!(body.parameters()[0].name(), "Floor");
                    assert_eq!(intent.projected_native_numbers(), &[Some(0)]);
                }
                QueryDefinitionReplacementBody::Update(body) => {
                    assert!(update_body);
                    assert_eq!(body.assignments()[0].target(), "[Table2].[col1]");
                    assert_eq!(
                        body.assignments()[0].expression(),
                        "[Table2].[col3] + [Floor]"
                    );
                    assert!(intent.projected_native_numbers().is_empty());
                }
            }
            assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
            assert!(
                NativeSelectQueryReplacementIntent::decode(&wire, &mut budget(), &|| false)
                    .is_err()
            );
            assert!(NativeQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err());
            assert!(
                NativeLocalSelectQueryCreationIntent::decode(&wire, &mut budget(), &|| false)
                    .is_err()
            );
            assert!(
                NativeSelectQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err()
            );
            assert!(
                NativeUpdateQueryCreationIntent::decode(&wire, &mut budget(), &|| false).is_err()
            );
            assert!(NativeQueryExpressionIntent::decode(&wire, &mut budget(), &|| false).is_err());
            assert!(
                NativeQueryExpressionEditsIntent::decode(&wire, &mut budget(), &|| false).is_err()
            );
        }
    }
}

#[test]
fn late_assignment_and_foreign_select_metadata_refuse_before_payload_allocation() {
    let before = vec![0; 10 * 4096];
    let assignments = [
        Assignment {
            target: "[Score]",
            expression: "77",
        },
        Assignment {
            target: "[Table2].[col1]",
            expression: "[Table2].[col3]",
        },
    ];
    let mut spec = basic(&[]);
    spec.assignments = Some(&assignments);
    let wire = literal(&before, &spec);
    let first = 116 + "Target".len() + "Items".len();
    let last = first + 8 + "[Score]".len() + "77".len();
    for offset in [78, 92, 96, 104, 114, last + 2] {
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
            "offset {offset}"
        );
    }
    // The corresponding valid payload actually reaches paid materialization.
    assert!(matches!(
        Intent::decode(&wire, &mut ResourceBudget::new(0, 1_000_000, 500_000_000), &|| false),
        Err(Error::Inspect(InspectError::Limit(error))) if error.resource == Resource::Bytes
    ));
    for (offset, value) in [(76, 2), (80, 1), (14, 4)] {
        let mut bad = wire.clone();
        bad[offset] = value;
        assert!(matches!(
            Intent::decode(&bad, &mut budget(), &|| false),
            Err(Error::InvalidRecord)
        ));
    }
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

#[cfg(not(feature = "ace16-create"))]
#[test]
fn journal_only_update_original_remains_data_and_refuses_checked_v3_without_writes() {
    let previous = [update::Assignment {
        target: "[Score]",
        expression: "77",
    }];
    let changed = [update::Assignment {
        target: "[Score]",
        expression: "88",
    }];
    let request = |assignments| update::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
        captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
    };
    let case = raw::source(
        Case::Ordinary,
        raw::Body::Update(request(&previous)),
        raw::Body::Update(request(&changed)),
        date(),
    );
    let assignments = [Assignment {
        target: "[Score]",
        expression: "88",
    }];
    let mut spec = basic(&[]);
    spec.query_id = case.native_query_id;
    spec.assignments = Some(&assignments);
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
    let writes = file.writes;
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    assert!(matches!(
        intent
            .qualify_retained_recovery(checked, CatalogScope::new(59420), &mut budget(), &|| false),
        Err(Error::UnsupportedSource)
    ));
    assert_eq!((target.writes, file.writes), (0, writes));
    assert_eq!(target.bytes.get_ref(), &case.before);
}

#[test]
fn select_clause_records_and_all_parameter_tags_keep_their_actual_body_language() {
    let before = vec![0; 10 * 4096];
    let names: Vec<_> = (0..13).map(|index| format!("P{index}")).collect();
    let parameters: Vec<_> = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 15]
        .into_iter()
        .zip(&names)
        .map(|(tag, name)| Parameter {
            name,
            tag,
            length: (tag == 10).then_some(7),
        })
        .collect();
    let projections = [Projection {
        kind: 2,
        number: 0,
        body: "Sum([P].[Score])",
        qualifier: None,
        alias: Some("Total"),
    }];
    let groups = ["[P].[Id]"];
    let sorts = [Sort {
        expression: "[Total]",
        descending: true,
    }];
    let mut spec = basic(&projections);
    spec.parameters = &parameters;
    spec.source_alias = Some("P");
    spec.flags = 18;
    spec.top = 3;
    spec.selection = Some("[P].[Id] >= [P4]");
    spec.groups = &groups;
    spec.having = Some("Sum([P].[Score]) > 0");
    spec.sorts = &sorts;
    let wire = literal(&before, &spec);
    let intent = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
    let QueryDefinitionReplacementBody::Select(body) = intent.body() else {
        panic!("SELECT original changed family");
    };
    assert_eq!(body.parameters().len(), 13);
    assert_eq!(body.group_by()[0], "[P].[Id]");
    assert_eq!(body.having(), spec.having);
    assert_eq!(body.order_by()[0].expression(), "[Total]");
    assert_eq!(intent.encode(&mut budget(), &|| false).unwrap(), wire);
    let mut late = wire.clone();
    let sort_header = late.len() - "[Total]".len() - 8;
    late[sort_header + 6] = 1;
    assert!(matches!(
        Intent::decode(
            &late,
            &mut ResourceBudget::new(0, 1_000_000, 500_000_000),
            &|| false
        ),
        Err(Error::InvalidRecord)
    ));
}
