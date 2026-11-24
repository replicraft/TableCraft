//! Actual source reconstruction and checked V3 custody against full raw images.
use super::{Error, Intent, Literal, Parameter, Projection, Sort, basic, budget, date, literal};
use crate::queries::creation::effect::{NativeQueryCreationParts, NativeSelectQueryCreationParts};
use crate::{
    LocalSelectField, NativeImage, NativeQueryCreationIntent, QueryCreationDefinition,
    QueryCreationIntentError, RecoverableNativeSelectQueryCreationPlan,
    SelectQueryCreationDefinition, SelectQueryDistinct, SelectQueryParameter,
    SelectQueryParameterType, SelectQueryPredicate, SelectQueryProjection, SelectQuerySort,
    SelectQuerySource, SelectQuerySpec, SelectQueryTop,
};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{local_select::Case, select as raw},
    support::io::journal::MemoryStorage,
};

const PARAMETERS: [Parameter<'static>; 2] = [
    Parameter {
        name: "Floor",
        tag: 4,
        length: None,
    },
    Parameter {
        name: "P!Q",
        tag: 10,
        length: Some(7),
    },
];
const PROJECTIONS: [Projection<'static>; 2] = [
    Projection {
        kind: 0,
        number: 0,
        body: "Id",
        qualifier: Some("P"),
        alias: Some("Bucket"),
    },
    Projection {
        kind: 2,
        number: 0,
        body: "Sum([P].[Score])",
        qualifier: None,
        alias: Some("Total"),
    },
];
const SORTS: [Sort<'static>; 1] = [Sort {
    expression: "[Total]",
    descending: true,
}];

fn source(case: Case) -> raw::Source {
    raw::source(
        case,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: Some("P"),
            flags: 50,
            top: Some("25"),
            parameters: &[
                raw::Parameter {
                    name: "Floor",
                    native_type: 4,
                    length: None,
                },
                raw::Parameter {
                    name: "[P!Q]",
                    native_type: 10,
                    length: Some(7),
                },
            ],
            projections: &[
                raw::Projection {
                    expression: "[P].[Id]",
                    alias: Some("Bucket"),
                },
                raw::Projection {
                    expression: "Sum([P].[Score])",
                    alias: Some("Total"),
                },
            ],
            selection: Some("([P].[Score] >= [Floor])"),
            group_by: &["[P].[Id]"],
            having: Some("(Sum([P].[Score]) > 0)"),
            order_by: &[raw::Sort {
                expression: "[Total]",
                direction: Some("D"),
            }],
            captured_at: date(),
        },
    )
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(55020),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn definition() -> SelectQueryCreationDefinition {
    SelectQueryCreationDefinition::capture(
        "Created",
        SelectQuerySpec {
            source: SelectQuerySource {
                table: "Items",
                alias: Some("P"),
            },
            predicate: SelectQueryPredicate {
                distinct: SelectQueryDistinct::Distinct,
                top: Some(SelectQueryTop {
                    count: 25,
                    percent: true,
                }),
            },
            parameters: &[
                SelectQueryParameter {
                    name: "Floor",
                    data_type: SelectQueryParameterType::Int32,
                },
                SelectQueryParameter {
                    name: "P!Q",
                    data_type: SelectQueryParameterType::Text { length: Some(7) },
                },
            ],
            projections: &[
                SelectQueryProjection::Field(LocalSelectField {
                    name: "Id",
                    qualifier: Some("P"),
                    alias: Some("Bucket"),
                }),
                SelectQueryProjection::Expression {
                    expression: "Sum([P].[Score])",
                    alias: Some("Total"),
                },
            ],
            selection: Some("([P].[Score] >= [Floor])"),
            group_by: &["[P].[Id]"],
            having: Some("(Sum([P].[Score]) > 0)"),
            order_by: &[SelectQuerySort {
                expression: "[Total]",
                descending: true,
            }],
        },
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn plan(case: &raw::Source) -> RecoverableNativeSelectQueryCreationPlan {
    image(&case.before)
        .plan_recoverable_select_query_creation(definition(), &mut budget(), &|| false)
        .unwrap()
}

fn spec(case: &raw::Source) -> Literal<'static> {
    let mut spec = basic(&PROJECTIONS);
    spec.query_id = case.native_query_id;
    spec.source_id = case.source_native_id;
    spec.definition = case.source_definition_page;
    spec.source_alias = Some("P");
    spec.flags = 50;
    spec.top = 25;
    spec.parameters = &PARAMETERS;
    spec.selection = Some("([P].[Score] >= [Floor])");
    spec.groups = &["[P].[Id]"];
    spec.having = Some("(Sum([P].[Score]) > 0)");
    spec.sorts = &SORTS;
    spec
}

fn original(case: &raw::Source) -> Intent {
    Intent::decode(&literal(&case.before, &spec(case)), &mut budget(), &|| {
        false
    })
    .unwrap()
}

#[test]
fn actual_plan_matches_literal_original_and_complete_raw_after_in_every_source_cohort() {
    for kind in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::GeneratedPrimary,
        Case::MissingStorage,
    ] {
        let case = source(kind);
        let captured = plan(&case);
        assert_eq!(captured.before_bytes(), case.before);
        assert_eq!(captured.after_bytes(), case.expected, "{kind:?}");
        assert_eq!(
            captured.intent().encode(&mut budget(), &|| false).unwrap(),
            literal(&case.before, &spec(&case))
        );
        assert_eq!(
            captured.intent().projected_native_numbers(),
            &[Some(0), None]
        );
        let shared = captured.after_shared_bytes();
        assert_eq!(shared.as_ptr(), captured.after_bytes().as_ptr());
        let rebuilt = captured
            .requalify_with_budgets(image(&case.before), &mut budget(), &mut budget(), &|| false)
            .unwrap();
        assert_eq!(rebuilt.after_bytes(), case.expected);
        drop(rebuilt);
        assert_eq!(shared.as_ref(), case.expected);
    }
}

#[test]
fn pending_partial_grown_publication_committed_and_settled_use_the_same_checked_v3_owner() {
    for kind in [Case::Ordinary, Case::MissingStorage] {
        let case = source(kind);
        for state in 0..3 {
            // NO_CLONE: Each real protocol target is independently mutable while
            // raw BEFORE/AFTER remain unchanged full-image recovery oracles.
            let mut target = MemoryStorage::new(case.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            let prepared = plan(&case)
                .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                .unwrap();
            if state == 2 {
                prepared.commit(&mut budget(), &|| false).unwrap();
            } else {
                drop(prepared);
                if state == 1 {
                    let differences: Vec<_> = case
                        .before
                        .iter()
                        .zip(&case.expected)
                        .enumerate()
                        .filter_map(|(offset, (a, b))| (a != b).then_some(offset))
                        .collect();
                    assert!(differences.len() > 1);
                    let split = differences[differences.len() / 2];
                    // Genuine append-first publication: allocated EOF pages may
                    // already exist before a prefix of catalog/storage edits.
                    if case.expected.len() > case.before.len() {
                        target
                            .seek(SeekFrom::Start(case.before.len() as u64))
                            .unwrap();
                        target
                            .write_all(&case.expected[case.before.len()..])
                            .unwrap();
                    }
                    target.seek(SeekFrom::Start(0)).unwrap();
                    target.write_all(&case.expected[..split]).unwrap();
                    assert_ne!(target.bytes.get_ref(), &case.before);
                    assert_ne!(target.bytes.get_ref(), &case.expected);
                    assert_eq!(target.bytes.get_ref().len(), case.expected.len());
                }
            }
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let qualified = original(&case)
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(55021),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            assert_eq!(target.writes, writes.0);
            assert_eq!(
                qualified.state(),
                if state == 2 {
                    ResizableState::Committed
                } else {
                    ResizableState::Pending
                }
            );
            let outcome = qualified
                .recover_retained(&mut target, &mut budget(), &|| false)
                .unwrap();
            assert_eq!(
                outcome,
                if state == 2 {
                    RecoveryOutcome::Committed
                } else {
                    RecoveryOutcome::RolledBack
                }
            );
            let expected = if state == 2 {
                &case.expected
            } else {
                &case.before
            };
            assert_eq!(target.bytes.get_ref(), expected);
            assert_eq!(target.bytes.get_ref().len(), expected.len());
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            original(&case)
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(55022),
                    &mut budget(),
                    &|| false,
                )
                .unwrap()
                .confirm_completed(&mut target, &mut budget(), &|| false)
                .unwrap();
            assert_eq!((target.writes, file.writes), writes);
        }
    }
}

#[test]
fn changed_id_binding_date_or_foreign_complete_after_never_gain_recovery_authority() {
    let case = source(Case::Ordinary);
    for offset in [24, 56, 60, 64, 68] {
        let mut wrong = literal(&case.before, &spec(&case));
        wrong[offset] ^= 1;
        let intent = Intent::decode(&wrong, &mut budget(), &|| false).unwrap();
        // NO_CLONE: Mutable protocol state remains distinct from the full binding oracle.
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
        assert!(
            intent
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(55023),
                    &mut budget(),
                    &|| false
                )
                .is_err(),
            "offset {offset}"
        );
        assert_eq!((target.writes, file.writes), (0, writes));
        assert_eq!(target.bytes.get_ref(), &case.before);
    }
    for kind in [Case::Ordinary, Case::MissingStorage] {
        let case = source(kind);
        for offset in [3 * 4096 + 3000, case.expected.len() - 20] {
            // NO_CLONE: A foreign expected image must stay independent of the
            // valid full raw AFTER used by the semantic reconstruction owner.
            let mut foreign = case.expected.clone();
            foreign[offset] ^= 1;
            // NO_CLONE: The mutable target retains its own source bytes.
            let mut target = MemoryStorage::new(case.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            drop(
                journal::prepare_resizable_v3_expected(
                    &mut target,
                    &mut file,
                    &case.before,
                    &foreign,
                    &mut budget(),
                    &|| false,
                )
                .unwrap(),
            );
            let writes = file.writes;
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            assert!(
                original(&case)
                    .qualify_retained_recovery(
                        checked,
                        CatalogScope::new(55024),
                        &mut budget(),
                        &|| false
                    )
                    .is_err()
            );
            assert_eq!((target.writes, file.writes), (0, writes));
            assert_eq!(target.bytes.get_ref(), &case.before);
        }
    }
}

#[test]
fn stale_targets_cancelled_qualification_and_old_protocols_remain_closed() {
    let case = source(Case::Ordinary);
    // NO_CLONE: A stale protected-byte image is independent of its original oracle.
    let mut stale = case.before.clone();
    stale[3 * 4096 + 3000] ^= 1;
    assert!(matches!(
        plan(&case).requalify_with_budgets(image(&stale), &mut budget(), &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
    // NO_CLONE: This independent mutable target exercises real prepare admission.
    let mut target = MemoryStorage::new(stale);
    let mut file = MemoryStorage::new(Vec::new());
    assert!(
        plan(&case)
            .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
            .is_err()
    );
    assert_eq!((target.writes, file.writes), (0, 0));
    for cancelled in [false, true] {
        // NO_CLONE: Every protocol case needs independent mutable target custody.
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
        let mut pool = if cancelled {
            budget()
        } else {
            ResourceBudget::new(0, 0, 0)
        };
        assert!(
            original(&case)
                .qualify_retained_recovery(checked, CatalogScope::new(55025), &mut pool, &|| {
                    cancelled
                })
                .is_err()
        );
        assert_eq!((target.writes, file.writes), (0, writes));
    }
    for v2 in [false, true] {
        // NO_CLONE: Old protocol controls own distinct mutable targets; neither
        // can be passed as a checked-V3 semantic recovery owner.
        let mut target = MemoryStorage::new(case.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        if v2 {
            drop(
                journal::prepare_resizable_expected(
                    &mut target,
                    &mut file,
                    &case.before,
                    &case.expected,
                    &mut budget(),
                    &|| false,
                )
                .unwrap(),
            );
        } else {
            drop(
                journal::prepare_expected(
                    &mut target,
                    &mut file,
                    &case.before,
                    &case.expected,
                    &mut budget(),
                    &|| false,
                )
                .unwrap(),
            );
        }
        let writes = file.writes;
        assert!(journal::inspect_v3(&mut file, &mut budget(), &|| false).is_err());
        assert_eq!((target.writes, file.writes), (0, writes));
    }
}

#[test]
fn actual_select_effect_cannot_be_rewrapped_as_the_old_constant_original() {
    let case = source(Case::Ordinary);
    let (_, effect, _) = NativeSelectQueryCreationParts::prepare(
        image(&case.before),
        definition(),
        &mut budget(),
        &|| false,
    )
    .unwrap()
    .into_parts();
    assert!(effect.is_select());
    assert!(!effect.is_constant());
    let definition =
        QueryCreationDefinition::capture("Created", "Answer", 99, date(), &mut budget(), &|| false)
            .unwrap();
    let wrong = NativeQueryCreationParts { definition, effect };
    assert!(matches!(
        NativeQueryCreationIntent::capture(wrong, &mut budget(), &|| false),
        Err(QueryCreationIntentError::IdentityMismatch)
    ));
}
