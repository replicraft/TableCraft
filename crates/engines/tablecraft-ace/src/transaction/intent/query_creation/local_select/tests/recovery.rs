//! Fresh semantic reconstruction, actual full images and same-owner V3 recovery.
use super::{Error, Intent, Literal, Projection, basic, budget, date, literal};
use crate::{
    LocalSelectField, LocalSelectProjection, LocalSelectQueryCreationDefinition, NativeImage,
    NativeQueryCreationIntent, QueryCreationDefinition, QueryCreationIntentError,
    RecoverableNativeLocalSelectQueryCreationPlan,
    queries::creation::effect::{NativeLocalSelectQueryCreationParts, NativeQueryCreationParts},
};
use std::io::Cursor;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::local_select as raw,
    support::io::journal::MemoryStorage,
};

const PROJECTIONS: [Projection<'static>; 3] = [
    Projection {
        number: Some(1),
        name: Some("Score"),
        qualifier: Some("P"),
        alias: Some("Amount"),
    },
    Projection {
        number: None,
        name: None,
        qualifier: Some("p"),
        alias: None,
    },
    Projection {
        number: Some(0),
        name: Some("Id"),
        qualifier: None,
        alias: None,
    },
];

fn source(kind: raw::Case) -> raw::Source {
    raw::source(
        kind,
        raw::Request {
            destination: "Created",
            table: "Items",
            source_alias: Some("P"),
            projections: &[
                raw::Projection {
                    expression: "[P].[Score]",
                    alias: Some("Amount"),
                },
                raw::Projection {
                    expression: "[p].*",
                    alias: None,
                },
                raw::Projection {
                    expression: "[Id]",
                    alias: None,
                },
            ],
            captured_at: date(),
        },
    )
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(32020),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn plan(case: &raw::Source) -> RecoverableNativeLocalSelectQueryCreationPlan {
    let definition = LocalSelectQueryCreationDefinition::capture(
        "Created",
        "Items",
        Some("P"),
        &[
            LocalSelectProjection::Field(LocalSelectField {
                name: "Score",
                qualifier: Some("P"),
                alias: Some("Amount"),
            }),
            LocalSelectProjection::Wildcard {
                qualifier: Some("p"),
            },
            LocalSelectProjection::Field(LocalSelectField {
                name: "Id",
                qualifier: None,
                alias: None,
            }),
        ],
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    image(&case.before)
        .plan_recoverable_local_select_query_creation(definition, &mut budget(), &|| false)
        .unwrap()
}

fn spec<'a>(case: &raw::Source) -> Literal<'a> {
    let mut spec = basic(&PROJECTIONS);
    spec.query_id = case.native_query_id;
    spec.source_id = case.source_native_id;
    spec.definition = case.source_definition_page;
    spec.source_alias = Some("P");
    spec
}

fn wire(case: &raw::Source) -> Vec<u8> {
    literal(&case.before, &spec(case))
}

fn original(case: &raw::Source) -> Intent {
    Intent::decode(&wire(case), &mut budget(), &|| false).unwrap()
}

#[test]
fn actual_local_original_matches_literal_and_complete_existing_or_resized_raw_after() {
    for kind in [
        raw::Case::Ordinary,
        raw::Case::Empty,
        raw::Case::Nullable,
        raw::Case::GeneratedPrimary,
        raw::Case::MissingStorage,
    ] {
        let case = source(kind);
        let captured = plan(&case);
        assert_eq!(captured.before_bytes(), case.before);
        assert_eq!(captured.after_bytes(), case.expected, "{kind:?}");
        assert_eq!(captured.native_query_id(), case.native_query_id);
        assert_eq!(
            captured.intent().encode(&mut budget(), &|| false).unwrap(),
            wire(&case)
        );
        let shared = captured.after_shared_bytes();
        assert_eq!(shared.as_ptr(), captured.after_bytes().as_ptr());
        let rebuilt = captured
            .requalify_with_budgets(image(&case.before), &mut budget(), &mut budget(), &|| false)
            .unwrap();
        assert_eq!(rebuilt.after_bytes(), case.expected);
        drop(rebuilt);
        assert_eq!(shared.as_ref(), case.expected);
        if matches!(kind, raw::Case::MissingStorage) {
            assert!(case.expected.len() > case.before.len());
        } else {
            assert_eq!(case.expected.len(), case.before.len());
        }
    }
}

#[test]
fn pending_genuine_mixed_grown_eof_committed_and_settled_rebuild_before_effects() {
    for kind in [raw::Case::Ordinary, raw::Case::MissingStorage] {
        let case = source(kind);
        for state in 0..3 {
            // NO_CLONE: Each protocol target mutates independently of the raw
            // complete BEFORE retained for reconstruction and rollback assertions.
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
                        .filter_map(|(offset, (before, after))| (before != after).then_some(offset))
                        .collect();
                    assert!(differences.len() > 1);
                    let end = differences[differences.len() / 2];
                    target.bytes.get_mut().resize(case.expected.len(), 0);
                    target.bytes.get_mut()[case.before.len()..]
                        .copy_from_slice(&case.expected[case.before.len()..]);
                    target.bytes.get_mut()[..end].copy_from_slice(&case.expected[..end]);
                    assert_ne!(target.bytes.get_ref(), &case.before);
                    assert_ne!(target.bytes.get_ref(), &case.expected);
                }
            }
            let writes = target.writes;
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let qualified = original(&case)
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(32021),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            assert_eq!(target.writes, writes);
            assert_eq!(
                qualified.state(),
                if state == 2 {
                    ResizableState::Committed
                } else {
                    ResizableState::Pending
                }
            );
            assert_eq!(
                qualified
                    .recover_retained(&mut target, &mut budget(), &|| false)
                    .unwrap(),
                if state == 2 {
                    RecoveryOutcome::Committed
                } else {
                    RecoveryOutcome::RolledBack
                }
            );
            assert_eq!(
                target.bytes.get_ref(),
                if state == 2 {
                    &case.expected
                } else {
                    &case.before
                }
            );

            let writes = target.writes;
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            original(&case)
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(32022),
                    &mut budget(),
                    &|| false,
                )
                .unwrap()
                .confirm_completed(&mut target, &mut budget(), &|| false)
                .unwrap();
            assert_eq!(target.writes, writes);
        }
    }
}

#[test]
fn forged_source_and_field_identities_order_dates_or_foreign_after_never_publish() {
    let case = source(raw::Case::Ordinary);
    for offset in [24, 56, 60, 64, 68, 88, 101] {
        let mut wrong = wire(&case);
        wrong[offset] ^= 1;
        let intent = Intent::decode(&wrong, &mut budget(), &|| false).unwrap();
        // NO_CLONE: Each checked protocol uses an independent mutable target;
        // raw images remain immutable binding and AFTER proof oracles.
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
                    CatalogScope::new(32023),
                    &mut budget(),
                    &|| false
                )
                .is_err(),
            "literal offset {offset}"
        );
        assert_eq!((target.writes, file.writes), (0, writes));
        assert_eq!(target.bytes.get_ref(), &case.before);
    }
    let reordered = [
        Projection {
            number: Some(0),
            name: Some("Id"),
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
            name: Some("Score"),
            qualifier: Some("P"),
            alias: Some("Amount"),
        },
    ];
    let mut changed = spec(&case);
    changed.projections = &reordered;
    let wrong_order = literal(&case.before, &changed);
    // NO_CLONE: The protocol target owns independent mutable state; expected bytes
    // remain an independently authored complete-image reconstruction oracle.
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
        Intent::decode(&wrong_order, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(32024), &mut budget(), &|| false)
            .is_err()
    );
    assert_eq!((target.writes, file.writes), (0, writes));

    for kind in [raw::Case::Ordinary, raw::Case::MissingStorage] {
        let case = source(kind);
        for offset in [3 * 4096 + 3000, case.expected.len() - 20] {
            // NO_CLONE: The forged complete AFTER is independent of the valid raw
            // golden, including new EOF bytes on the initialized-storage path.
            let mut forged = case.expected.clone();
            forged[offset] ^= 1;
            // NO_CLONE: This mutable protocol target remains separate from its
            // immutable full source and foreign AFTER qualification inputs.
            let mut target = MemoryStorage::new(case.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            drop(
                journal::prepare_resizable_v3_expected(
                    &mut target,
                    &mut file,
                    &case.before,
                    &forged,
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
                        CatalogScope::new(32025),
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
fn stale_source_cancellation_and_actual_v1_v2_framing_do_not_acquire_v3_authority() {
    let case = source(raw::Case::Ordinary);
    // NO_CLONE: The stale image changes one protected byte while retaining the
    // original full source for independent plan construction.
    let mut stale = case.before.clone();
    stale[3 * 4096 + 3000] ^= 1;
    assert!(matches!(
        plan(&case).requalify_with_budgets(image(&stale), &mut budget(), &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
    // NO_CLONE: The mutable stale target remains separate from its assertion oracle.
    let mut target = MemoryStorage::new(stale.clone());
    let mut file = MemoryStorage::new(Vec::new());
    assert!(
        plan(&case)
            .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
            .is_err()
    );
    assert_eq!((target.writes, file.writes), (0, 0));
    assert_eq!(target.bytes.get_ref(), &stale);

    for cancelled in [false, true] {
        // NO_CLONE: The mutable protocol target is independent of the full BEFORE
        // used to construct and qualify the journal under failure controls.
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
                .qualify_retained_recovery(checked, CatalogScope::new(32026), &mut pool, &|| {
                    cancelled
                })
                .is_err()
        );
        assert_eq!((target.writes, file.writes), (0, writes));
    }
    for v2 in [false, true] {
        // NO_CLONE: Real old protocol controls require independent mutable targets;
        // neither framing is retried as the new checked V3 operation.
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
fn actual_local_effect_cannot_be_rewrapped_as_an_old_constant_original() {
    let case = source(raw::Case::Ordinary);
    let definition = LocalSelectQueryCreationDefinition::capture(
        "Created",
        "Items",
        None,
        &[LocalSelectProjection::Field(LocalSelectField {
            name: "Id",
            qualifier: None,
            alias: None,
        })],
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let (_, effect, _) = NativeLocalSelectQueryCreationParts::prepare(
        image(&case.before),
        definition,
        &mut budget(),
        &|| false,
    )
    .unwrap()
    .into_parts();
    assert!(effect.is_local_select());
    assert!(!effect.is_constant());
    let definition =
        QueryCreationDefinition::capture("Created", "Answer", 43, date(), &mut budget(), &|| false)
            .unwrap();
    let wrong = NativeQueryCreationParts { definition, effect };
    assert!(matches!(
        NativeQueryCreationIntent::capture(wrong, &mut budget(), &|| false),
        Err(QueryCreationIntentError::IdentityMismatch)
    ));
}
