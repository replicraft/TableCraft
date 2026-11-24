//! Native reconstruction and cold checked-V3 sessions use complete raw image oracles.
use super::{
    NativeRelationalSelectQueryCreationIntent as Intent,
    RelationalSelectQueryCreationIntentError as Error,
};
use crate::{
    LocalSelectField, NativeImage, RecoverableNativeRelationalSelectQueryCreationPlan,
    RelationalSelectJoinKind, RelationalSelectQueryCreationDefinition, RelationalSelectQueryNode,
    RelationalSelectQuerySpec, SelectQueryDistinct, SelectQueryPredicate, SelectQueryProjection,
    SelectQuerySource,
};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{relational_select as raw, select},
    support::io::journal::MemoryStorage,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(55030),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn expected(source: &raw::Source) -> Vec<u8> {
    raw::after(
        &source.before,
        source.native_query_id,
        raw::Request {
            destination: "Joined",
            tables: &[
                raw::Table {
                    name: source.tables[0],
                    alias: Some("l"),
                },
                raw::Table {
                    name: source.tables[1],
                    alias: Some("r"),
                },
            ],
            joins: &[raw::Join {
                left: "l",
                right: "r",
                kind: 1,
                condition: "([l].[Id] = [r].[Id])",
            }],
            flags: 0,
            top: None,
            parameters: &[],
            projections: &[
                select::Projection {
                    expression: "[l].[Id]",
                    alias: Some("Key"),
                },
                select::Projection {
                    expression: "[r].[Score]",
                    alias: Some("Amount"),
                },
            ],
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: date(),
        },
    )
}

fn plan(source: &raw::Source) -> RecoverableNativeRelationalSelectQueryCreationPlan {
    let definition = RelationalSelectQueryCreationDefinition::capture(
        "Joined",
        RelationalSelectQuerySpec {
            sources: &[
                SelectQuerySource {
                    table: source.tables[0],
                    alias: Some("l"),
                },
                SelectQuerySource {
                    table: source.tables[1],
                    alias: Some("r"),
                },
            ],
            nodes: &[
                RelationalSelectQueryNode::Source { occurrence: 0 },
                RelationalSelectQueryNode::Source { occurrence: 1 },
                RelationalSelectQueryNode::Join {
                    left_node: 0,
                    right_node: 1,
                    left_endpoint_occurrence: 0,
                    right_endpoint_occurrence: 1,
                    kind: RelationalSelectJoinKind::Inner,
                    condition: "([l].[Id] = [r].[Id])",
                },
            ],
            roots: &[2],
            predicate: SelectQueryPredicate {
                distinct: SelectQueryDistinct::All,
                top: None,
            },
            parameters: &[],
            projections: &[
                SelectQueryProjection::Field(LocalSelectField {
                    name: "Id",
                    qualifier: Some("l"),
                    alias: Some("Key"),
                }),
                SelectQueryProjection::Field(LocalSelectField {
                    name: "Score",
                    qualifier: Some("r"),
                    alias: Some("Amount"),
                }),
            ],
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
        },
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    image(&source.before)
        .plan_recoverable_relational_select_query_creation(definition, &mut budget(), &|| false)
        .unwrap()
}

#[test]
fn recoverable_creation_retains_all_occurrences_and_rebuilds_the_independent_image() {
    for case in [raw::Case::DistinctTables, raw::Case::SelfJoin] {
        let source = raw::source(case);
        let expected = expected(&source);
        let prepared = plan(&source);
        assert_eq!(prepared.before_bytes(), source.before);
        assert_eq!(prepared.after_bytes(), expected);
        for (actual, (native_id, definition)) in prepared
            .intent()
            .source_occurrences()
            .iter()
            .zip(source.identities)
        {
            assert_eq!(
                (actual.native_id(), actual.definition_page()),
                (native_id, definition)
            );
        }
        assert_eq!(prepared.intent().source_occurrences().len(), 2);
        let bytes = prepared.intent().encode(&mut budget(), &|| false).unwrap();
        assert_eq!(&bytes[..8], b"TCQC0006");
        let decoded = Intent::decode(&bytes, &mut budget(), &|| false).unwrap();
        assert_eq!(
            decoded.source_occurrences(),
            prepared.intent().source_occurrences()
        );
        assert_eq!(
            decoded.projected_native_bindings(),
            prepared.intent().projected_native_bindings()
        );
        let shared = prepared.after_shared_bytes();
        assert_eq!(shared.as_ptr(), prepared.after_bytes().as_ptr());
        let rebuilt = prepared
            .requalify_with_budgets(image(&source.before), &mut budget(), &mut budget(), &|| {
                false
            })
            .unwrap();
        assert_eq!(rebuilt.after_bytes(), expected);
        drop(rebuilt);
        assert_eq!(shared.as_ref(), expected);
    }
}

#[test]
fn pending_mixed_committed_and_settled_relational_creation_uses_the_same_checked_owner() {
    let source = raw::source(raw::Case::DistinctTables);
    let expected = expected(&source);
    let wire = plan(&source)
        .intent()
        .encode(&mut budget(), &|| false)
        .unwrap();
    for state in 0..3 {
        // The mutable protocol target is independent of the raw complete-image oracle.
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        let prepared = plan(&source)
            .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
            .unwrap();
        if state == 2 {
            prepared.commit(&mut budget(), &|| false).unwrap();
        } else {
            drop(prepared);
            if state == 1 {
                let difference = || {
                    source
                        .before
                        .iter()
                        .zip(&expected)
                        .enumerate()
                        .filter_map(|(offset, (a, b))| (a != b).then_some(offset))
                };
                let count = difference().count();
                assert!(count > 1);
                let split = difference().nth(count / 2).unwrap();
                if expected.len() > source.before.len() {
                    target
                        .seek(SeekFrom::Start(source.before.len() as u64))
                        .unwrap();
                    target.write_all(&expected[source.before.len()..]).unwrap();
                }
                target.seek(SeekFrom::Start(0)).unwrap();
                target.write_all(&expected[..split]).unwrap();
                assert_ne!(target.bytes.get_ref(), &source.before);
                assert_ne!(target.bytes.get_ref(), &expected);
            }
        }
        let writes = target.writes;
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let qualified = Intent::decode(&wire, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(55031), &mut budget(), &|| false)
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
        assert_eq!(
            target.bytes.get_ref(),
            if state == 2 {
                &expected
            } else {
                &source.before
            }
        );
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        Intent::decode(&wire, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(55032), &mut budget(), &|| false)
            .unwrap()
            .confirm_completed(&mut target, &mut budget(), &|| false)
            .unwrap();
        assert_eq!((target.writes, file.writes), writes);
    }
}

#[test]
fn wrong_second_source_observation_or_protected_after_refuses_before_target_effects() {
    let source = raw::source(raw::Case::DistinctTables);
    let expected = expected(&source);
    let wire = plan(&source)
        .intent()
        .encode(&mut budget(), &|| false)
        .unwrap();
    for forged_after in [false, true] {
        let mut wrong = wire.clone();
        let mut after = expected.clone();
        if forged_after {
            after[3 * 4096 + 3000] ^= 1;
        } else {
            // Literal TCQC6: header116 + name6 + source1(16+Items5+l1) + TDEF4.
            wrong[148] ^= 1;
        }
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            journal::prepare_resizable_v3_expected(
                &mut target,
                &mut file,
                &source.before,
                &after,
                &mut budget(),
                &|| false,
            )
            .unwrap(),
        );
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let result = Intent::decode(&wrong, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(55033), &mut budget(), &|| false);
        if forged_after {
            assert!(matches!(result, Err(Error::Proof(_))));
        } else {
            assert!(matches!(result, Err(Error::IdentityMismatch)));
        }
        assert_eq!((target.writes, file.writes), writes);
        assert_eq!(target.bytes.get_ref(), &source.before);
    }
}
