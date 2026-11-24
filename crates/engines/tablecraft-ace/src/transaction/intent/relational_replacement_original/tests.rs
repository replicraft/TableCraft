//! Literal five-body envelopes and invalid full frames exercise only data admission.
use super::{Data, Error, SourceData, SourceView, View, decode, encode, validate};
use crate::{
    InspectError, NativeQueryBodyReplacementIntent, NativeQueryDefinitionReplacementIntent,
    NativeRelationalSelectQueryCreationIntent, NativeSelectQueryReplacementIntent,
    QueryDefinitionReplacementBody as Ordinary, QueryRelationalReplacementBody as Body,
};
use sha2::{Digest, Sha256};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    relational_select as relations,
    replacement::original::{self as raw, FrameProfile, OrdinaryKind, OrdinaryRequest},
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(-2.5).unwrap()
}

fn binding(before: &[u8]) -> [u8; 32] {
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((before.len() as u64).to_le_bytes());
    digest.update(before);
    digest.finalize().into()
}

fn ordinary(source: &relations::Source, kind: OrdinaryKind) -> Vec<u8> {
    raw::envelope(
        kind.tag(),
        raw::ordinary(OrdinaryRequest {
            before_length: source.before.len() as u64,
            before_binding: binding(&source.before),
            query_id: source.native_query_id,
            kind,
            expression: "88",
            captured_at: date(),
            profile: FrameProfile::RelationalPayload,
        }),
    )
}

fn view(data: &Data) -> View<'_> {
    View {
        body: &data.body,
        source: data.source.borrowed(),
        native_id: data.native_id,
        before_length: data.before_length,
        before_binding: &data.before_binding,
    }
}

#[test]
fn literal_all_five_bodies_retain_signed_ids_exact_source_kinds_and_bytes() {
    let mut source = relations::source(relations::Case::DistinctTables);
    for query_id in [i32::MIN, 0, i32::MAX] {
        source.native_query_id = query_id;
        let mut frames: Vec<_> = [
            OrdinaryKind::Select,
            OrdinaryKind::Update,
            OrdinaryKind::Delete,
            OrdinaryKind::Constant,
        ]
        .into_iter()
        .map(|kind| ordinary(&source, kind))
        .collect();
        frames.push(raw::relational(&source, date(), binding(&source.before)));
        for (index, bytes) in frames.into_iter().enumerate() {
            let data = decode(&bytes, &mut budget(), &|| false).unwrap();
            assert_eq!(data.native_id, query_id);
            assert_eq!(data.before_length, source.before.len() as u64);
            assert_eq!(data.before_binding, binding(&source.before));
            assert_eq!(data.body.name(), "Target");
            assert_eq!(data.body.captured_update(), date());
            match (index, &data.body, &data.source) {
                (
                    0,
                    Body::Ordinary(Ordinary::Select(body)),
                    SourceData::Single {
                        native_id,
                        definition_page,
                        numbers,
                    },
                ) => {
                    assert_eq!((*native_id, *definition_page), (7, 7));
                    assert_eq!(numbers, &[None]);
                    assert_eq!(body.projections().len(), 1);
                }
                (
                    1,
                    Body::Ordinary(Ordinary::Update(body)),
                    SourceData::Single {
                        native_id,
                        definition_page,
                        numbers,
                    },
                ) => {
                    assert_eq!((*native_id, *definition_page), (7, 7));
                    assert!(numbers.is_empty());
                    assert_eq!(body.assignments()[0].expression(), "88");
                }
                (
                    2,
                    Body::Ordinary(Ordinary::Delete(body)),
                    SourceData::Single {
                        native_id,
                        definition_page,
                        numbers,
                    },
                ) => {
                    assert_eq!((*native_id, *definition_page), (7, 7));
                    assert!(numbers.is_empty());
                    assert_eq!(body.targets(), None);
                    assert_eq!(body.selection(), Some("88"));
                }
                (3, Body::Ordinary(Ordinary::Constant(body)), SourceData::SourceFree) => {
                    assert_eq!(body.value(), -17);
                    assert_eq!(body.alias(), "Answer");
                }
                (
                    4,
                    Body::RelationalSelect(body),
                    SourceData::Relational {
                        occurrences,
                        bindings,
                    },
                ) => {
                    assert_eq!(body.sources().len(), 2);
                    assert_eq!(body.roots(), &[2]);
                    let actual: Vec<_> = occurrences
                        .iter()
                        .map(|value| (value.native_id(), value.definition_page()))
                        .collect();
                    assert_eq!(actual, source.identities);
                    let actual: Vec<_> = bindings
                        .iter()
                        .map(|value| value.map(|value| (value.occurrence(), value.native_number())))
                        .collect();
                    assert_eq!(actual, [Some((0, 0)), Some((1, 1))]);
                }
                _ => panic!("body tag and source kind must remain a closed matching pair"),
            }
            validate(&view(&data), &mut budget(), &|| false).unwrap();
            assert_eq!(
                encode(view(&data), &mut budget(), &|| false).unwrap(),
                bytes
            );
            assert!(
                NativeQueryBodyReplacementIntent::decode(&bytes, &mut budget(), &|| false).is_err()
            );
            assert!(
                NativeQueryDefinitionReplacementIntent::decode(&bytes, &mut budget(), &|| false)
                    .is_err()
            );
            assert!(
                NativeSelectQueryReplacementIntent::decode(&bytes, &mut budget(), &|| false)
                    .is_err()
            );
            assert!(
                NativeRelationalSelectQueryCreationIntent::decode(&bytes, &mut budget(), &|| false)
                    .is_err()
            );
        }
    }
}

#[test]
fn complete_outer_and_late_inner_faults_refuse_before_any_owned_allocation() {
    let source = relations::source(relations::Case::SelfJoin);
    let wire = raw::relational(&source, date(), binding(&source.before));
    for end in 0..wire.len() {
        assert!(
            decode(&wire[..end], &mut budget(), &|| false).is_err(),
            "truncation {end}"
        );
    }
    let mut faults = Vec::new();
    for (at, replacement) in [
        (8, 0),
        (12, 3),
        (14, 0),
        (16, 0),
        (20, 1),
        (24 + 12, 1), // Outer relational tag cannot select the ordinary SELECT profile.
        (24 + 70, 1), // Relational inner reserved field remains reserved.
        (wire.len() - 1, 0xff),
    ] {
        let mut altered = wire.clone();
        altered[at] = replacement;
        faults.push(altered);
    }
    for kind in [
        OrdinaryKind::Select,
        OrdinaryKind::Update,
        OrdinaryKind::Delete,
        OrdinaryKind::Constant,
    ] {
        let valid = ordinary(&source, kind);
        let mut wrong_tag = valid.clone();
        wrong_tag[14..16].copy_from_slice(&5_u16.to_le_bytes());
        faults.push(wrong_tag);
        let mut late = valid;
        *late.last_mut().unwrap() = 0xff;
        faults.push(late);
    }
    let mut trailing = wire.clone();
    trailing.push(0);
    let total = trailing.len() as u32;
    let payload = total - 24;
    trailing[8..12].copy_from_slice(&total.to_le_bytes());
    trailing[16..20].copy_from_slice(&payload.to_le_bytes());
    faults.push(trailing);
    for altered in faults {
        assert!(matches!(
            decode(
                &altered,
                &mut ResourceBudget::new(0, 2_000_000, 500_000_000),
                &|| false
            ),
            Err(Error::InvalidRecord)
        ));
    }
    assert!(matches!(
        decode(
            &wire,
            &mut ResourceBudget::new(0, 2_000_000, 500_000_000),
            &|| false,
        ),
        Err(Error::Inspect(InspectError::Limit(error)))
            if error.resource == Resource::Bytes
    ));
    assert!(matches!(
        decode(&wire, &mut budget(), &|| true),
        Err(Error::Inspect(InspectError::Cancelled))
    ));
}

#[test]
fn source_kind_mismatches_do_not_gain_an_inner_grammar_or_encoding_authority() {
    let source = relations::source(relations::Case::SelfJoin);
    let constant = decode(
        &ordinary(&source, OrdinaryKind::Constant),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let wrong = View {
        source: SourceView::Single {
            native_id: 7,
            definition_page: 7,
            numbers: &[],
        },
        ..view(&constant)
    };
    assert!(matches!(
        validate(&wrong, &mut budget(), &|| false),
        Err(Error::InvalidRecord)
    ));
    assert!(matches!(
        encode(wrong, &mut budget(), &|| false),
        Err(Error::InvalidRecord)
    ));

    let selected = decode(
        &ordinary(&source, OrdinaryKind::Select),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        encode(
            View {
                source: SourceView::SourceFree,
                ..view(&selected)
            },
            &mut budget(),
            &|| false
        ),
        Err(Error::InvalidRecord)
    ));
    let relational = decode(
        &raw::relational(&source, date(), binding(&source.before)),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        encode(
            View {
                source: SourceView::SourceFree,
                ..view(&relational)
            },
            &mut budget(),
            &|| false
        ),
        Err(Error::InvalidRecord)
    ));
    assert!(matches!(
        encode(
            view(&constant),
            &mut ResourceBudget::new(0, 2_000_000, 500_000_000),
            &|| false,
        ),
        Err(Error::Inspect(InspectError::Limit(error)))
            if error.resource == Resource::Bytes
    ));
}
