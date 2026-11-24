//! Five real TCQC originals retain ordinary actions and known opaque bystanders.
use super::budget;
use crate::{
    DeleteQueryCreationDefinition, DeleteQuerySpec, DeleteQueryTargets, LocalSelectField,
    LocalSelectProjection, LocalSelectQueryCreationDefinition, NativeDeleteQueryCreationIntent,
    NativeImage, NativeLocalSelectQueryCreationIntent, NativeQueryCreationIntent,
    NativeQueryStorageChange, NativeSelectQueryCreationIntent, NativeUpdateQueryCreationIntent,
    QueryCreationDefinition, SelectQueryCreationDefinition, SelectQueryDistinct,
    SelectQueryPredicate, SelectQueryProjection, SelectQuerySource, SelectQuerySpec,
    UpdateQueryAssignment, UpdateQueryCreationDefinition, UpdateQuerySpec,
};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::{
        EMPTY_ID, creation,
        creation::{delete, local_select, replacement::bystanders, select, update},
        writable,
    },
    support::io::journal::MemoryStorage,
};

fn date() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62800),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

struct Case {
    before: Vec<u8>,
    expected: Vec<u8>,
    id: i32,
    kind: u16,
    known: bool,
}

fn source(kind: u16, known: bool, memo: &str) -> Case {
    let base = writable::source().before;
    let first = EMPTY_ID + 1;
    let before = if known {
        let opaque = "SELECT [Id] FROM [Items] /* literal-only */ ".repeat(130);
        bystanders::known_cohort(&base, first, &opaque)
    } else {
        let assignments = [update::Assignment {
            target: "[Score]",
            expression: "1",
        }];
        let after_update = update::after(
            &base,
            first,
            update::Request {
                destination: "UpdateBystander",
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: &assignments,
                selection: None,
                captured_at: date(),
            },
        );
        delete::after(
            &after_update,
            first + 1,
            delete::Request {
                destination: "DeleteBystander",
                table: "Items",
                source_alias: None,
                parameters: &[],
                targets: None,
                distinct_row: false,
                selection: None,
                captured_at: date(),
            },
        )
    };
    let id = first + if known { 7 } else { 2 };
    let expected = match kind {
        1 => creation::after_retained(&before, id, "Created", "Answer", -17, date()),
        2 => local_select::after_retained(
            &before,
            id,
            local_select::Request {
                destination: "Created",
                table: "Items",
                source_alias: None,
                projections: &[local_select::Projection {
                    expression: "[Id]",
                    alias: None,
                }],
                captured_at: date(),
            },
        ),
        3 => select::after(
            &before,
            id,
            select::Request {
                destination: "Created",
                table: "Items",
                source_alias: None,
                flags: 0,
                top: None,
                parameters: &[],
                projections: &[select::Projection {
                    expression: "([Id] + 1)",
                    alias: Some("After"),
                }],
                selection: Some(memo),
                group_by: &[],
                having: None,
                order_by: &[],
                captured_at: date(),
            },
        ),
        4 => update::after(
            &before,
            id,
            update::Request {
                destination: "Created",
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: &[update::Assignment {
                    target: "[Score]",
                    expression: "77",
                }],
                selection: None,
                captured_at: date(),
            },
        ),
        5 => delete::after(
            &before,
            id,
            delete::Request {
                destination: "Created",
                table: "Items",
                source_alias: None,
                parameters: &[],
                targets: None,
                distinct_row: false,
                selection: None,
                captured_at: date(),
            },
        ),
        _ => unreachable!(),
    };
    Case {
        before,
        expected,
        id,
        kind,
        known,
    }
}

fn put16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn put32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

// Only these five fixed literal requests are encoded here. Existing general
// parameter/modifier/original goldens remain their independent unchanged owners.
fn wire(source: &Case, memo: &str) -> Vec<u8> {
    let (magic, header) = match source.kind {
        1 => (b"TCQC0001", 80),
        2 => (b"TCQC0002", 88),
        3 => (b"TCQC0003", 116),
        4 => (b"TCQC0004", 96),
        5 => (b"TCQC0005", 100),
        _ => unreachable!(),
    };
    let mut bytes = vec![0; header];
    bytes[..8].copy_from_slice(magic);
    put16(&mut bytes, 12, source.kind);
    bytes[16..24].copy_from_slice(&(source.before.len() as u64).to_le_bytes());
    let mut digest = Sha256::new();
    digest.update(b"TCNI0001:BEFORE\0");
    digest.update((source.before.len() as u64).to_le_bytes());
    digest.update(&source.before);
    bytes[24..56].copy_from_slice(&digest.finalize());
    bytes[56..60].copy_from_slice(&source.id.to_le_bytes());
    if source.kind == 1 {
        bytes[60..64].copy_from_slice(&(-17_i32).to_le_bytes());
        bytes[64..72].copy_from_slice(&date().to_bits().to_le_bytes());
        put16(&mut bytes, 72, 7);
        put16(&mut bytes, 74, 6);
        bytes.extend(b"CreatedAnswer");
    } else {
        bytes[60..64].copy_from_slice(&7_i32.to_le_bytes());
        put32(&mut bytes, 64, 7);
        bytes[68..76].copy_from_slice(&date().to_bits().to_le_bytes());
        match source.kind {
            2 => {
                put32(&mut bytes, 76, 1);
                put16(&mut bytes, 80, 7);
                put16(&mut bytes, 82, 5);
                bytes.extend(b"CreatedItems");
                bytes.extend([0; 4]);
                bytes.extend(2_u16.to_le_bytes());
                bytes.extend([0; 6]);
                bytes.extend(b"Id");
            }
            3 => {
                put16(&mut bytes, 14, 2);
                put32(&mut bytes, 88, 1);
                put32(&mut bytes, 100, u32::try_from(memo.len()).unwrap());
                put16(&mut bytes, 108, 7);
                put16(&mut bytes, 110, 5);
                bytes.extend(b"CreatedItems");
                bytes.extend(0_u16.to_le_bytes());
                bytes.extend([2, 2]);
                bytes.extend(10_u32.to_le_bytes());
                bytes.extend(0_u16.to_le_bytes());
                bytes.extend(5_u16.to_le_bytes());
                bytes.extend(0_u32.to_le_bytes());
                bytes.extend(b"([Id] + 1)After");
                bytes.extend(memo.as_bytes());
            }
            4 => {
                put32(&mut bytes, 80, 1);
                put16(&mut bytes, 88, 7);
                put16(&mut bytes, 90, 5);
                bytes.extend(b"CreatedItems");
                bytes.extend(7_u16.to_le_bytes());
                bytes.extend(0_u16.to_le_bytes());
                bytes.extend(2_u32.to_le_bytes());
                bytes.extend(b"[Score]77");
            }
            5 => {
                put16(&mut bytes, 76, 1);
                put16(&mut bytes, 92, 7);
                put16(&mut bytes, 94, 5);
                bytes.extend(b"CreatedItems");
            }
            _ => unreachable!(),
        }
    }
    let length = u32::try_from(bytes.len()).unwrap();
    put32(&mut bytes, 8, length);
    bytes
}

fn equal(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len());
    assert!(
        actual
            .iter()
            .zip(expected)
            .all(|(left, right)| left == right)
    );
}

// Private native type glue shares one actual checked-V3 journey across five
// distinct typed originals; no application-like provider or fake capability.
macro_rules! exercise {
    ($case:expr, $memo:expr, $capture:expr, $candidate:ident, $planner:ident, $intent:ty) => {{
        let source = &$case;
        let captured = $capture;
        let literal = wire(source, $memo);
        let old = image(&source.before).$candidate(captured(), &mut budget(), &|| false);
        if source.known || source.kind != 5 {
            assert!(old.is_err());
        } else {
            equal(old.unwrap().candidate_bytes(), &source.expected);
        }

        let plan = image(&source.before)
            .$planner(captured(), &mut budget(), &|| false)
            .unwrap();
        assert_eq!(plan.storage_change(), NativeQueryStorageChange::Existing);
        assert_eq!(plan.native_query_id(), source.id);
        equal(plan.before_bytes(), &source.before);
        equal(plan.after_bytes(), &source.expected);
        assert_eq!(
            plan.intent().encode(&mut budget(), &|| false).unwrap(),
            literal
        );
        let plan = plan
            .requalify_with_budgets(image(&source.before), &mut budget(), &mut budget(), &|| {
                false
            })
            .unwrap();

        if source.known {
            let mut target = MemoryStorage::new(source.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            let prepared = plan
                .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                .unwrap();
            let committed = source.kind.is_multiple_of(2);
            if committed {
                prepared.commit(&mut budget(), &|| false).unwrap();
            } else {
                drop(prepared);
                if source.kind == 3 {
                    assert!(source.expected.len() > source.before.len());
                    target
                        .seek(SeekFrom::Start(source.before.len() as u64))
                        .unwrap();
                    target
                        .write_all(&source.expected[source.before.len()..])
                        .unwrap();
                    let split = source
                        .before
                        .iter()
                        .zip(&source.expected)
                        .enumerate()
                        .filter_map(|(offset, (left, right))| (left != right).then_some(offset))
                        .nth(1)
                        .unwrap();
                    target.seek(SeekFrom::Start(0)).unwrap();
                    target.write_all(&source.expected[..=split]).unwrap();
                    assert_ne!(target.bytes.get_ref(), &source.before);
                    assert_ne!(target.bytes.get_ref(), &source.expected);
                }
            }

            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let qualified = <$intent>::decode(&literal, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62801),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            assert_eq!(
                qualified.state(),
                if committed {
                    ResizableState::Committed
                } else {
                    ResizableState::Pending
                }
            );
            assert_eq!(target.writes, writes.0);
            drop(qualified);
            assert_eq!((target.writes, file.writes), writes);

            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let outcome = <$intent>::decode(&literal, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62802),
                    &mut budget(),
                    &|| false,
                )
                .unwrap()
                .recover_retained(&mut target, &mut budget(), &|| false)
                .unwrap();
            assert_eq!(
                outcome,
                if committed {
                    RecoveryOutcome::Committed
                } else {
                    RecoveryOutcome::RolledBack
                }
            );
            equal(
                target.bytes.get_ref(),
                if committed {
                    &source.expected
                } else {
                    &source.before
                },
            );

            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            <$intent>::decode(&literal, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62803),
                    &mut budget(),
                    &|| false,
                )
                .unwrap()
                .confirm_completed(&mut target, &mut budget(), &|| false)
                .unwrap();
            assert_eq!((target.writes, file.writes), writes);
        }
    }};
}

#[test]
fn all_five_normal_creation_plans_preserve_action_only_and_known_opaque_cohorts() {
    let memo = format!("NeverRunMe('{}')", "Memo".repeat(700));
    for known in [false, true] {
        for kind in 1..=5 {
            let source = source(kind, known, &memo);
            match kind {
                1 => exercise!(
                    source,
                    &memo,
                    || QueryCreationDefinition::capture(
                        "Created",
                        "Answer",
                        -17,
                        date(),
                        &mut budget(),
                        &|| false
                    )
                    .unwrap(),
                    prepare_query_creation,
                    plan_recoverable_query_creation,
                    NativeQueryCreationIntent
                ),
                2 => exercise!(
                    source,
                    &memo,
                    || LocalSelectQueryCreationDefinition::capture(
                        "Created",
                        "Items",
                        None,
                        &[LocalSelectProjection::Field(LocalSelectField {
                            name: "Id",
                            qualifier: None,
                            alias: None
                        })],
                        date(),
                        &mut budget(),
                        &|| false
                    )
                    .unwrap(),
                    prepare_local_select_query_creation,
                    plan_recoverable_local_select_query_creation,
                    NativeLocalSelectQueryCreationIntent
                ),
                3 => exercise!(
                    source,
                    &memo,
                    || SelectQueryCreationDefinition::capture(
                        "Created",
                        SelectQuerySpec {
                            source: SelectQuerySource {
                                table: "Items",
                                alias: None
                            },
                            predicate: SelectQueryPredicate {
                                distinct: SelectQueryDistinct::All,
                                top: None
                            },
                            parameters: &[],
                            projections: &[SelectQueryProjection::Expression {
                                expression: "([Id] + 1)",
                                alias: Some("After")
                            }],
                            selection: Some(&memo),
                            group_by: &[],
                            having: None,
                            order_by: &[],
                        },
                        date(),
                        &mut budget(),
                        &|| false
                    )
                    .unwrap(),
                    prepare_select_query_creation,
                    plan_recoverable_select_query_creation,
                    NativeSelectQueryCreationIntent
                ),
                4 => exercise!(
                    source,
                    &memo,
                    || UpdateQueryCreationDefinition::capture(
                        "Created",
                        UpdateQuerySpec {
                            table: "Items",
                            source_alias: None,
                            parameters: &[],
                            assignments: &[UpdateQueryAssignment {
                                target: "[Score]",
                                expression: "77"
                            }],
                            selection: None,
                        },
                        date(),
                        &mut budget(),
                        &|| false
                    )
                    .unwrap(),
                    prepare_update_query_creation,
                    plan_recoverable_update_query_creation,
                    NativeUpdateQueryCreationIntent
                ),
                5 => exercise!(
                    source,
                    &memo,
                    || DeleteQueryCreationDefinition::capture(
                        "Created",
                        DeleteQuerySpec {
                            table: "Items",
                            source_alias: None,
                            parameters: &[],
                            targets: DeleteQueryTargets::All,
                            distinct_row: false,
                            selection: None,
                        },
                        date(),
                        &mut budget(),
                        &|| false
                    )
                    .unwrap(),
                    prepare_delete_query_creation,
                    plan_recoverable_delete_query_creation,
                    NativeDeleteQueryCreationIntent
                ),
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn altered_bound_before_or_checksummed_after_refuses_before_any_creation_target_effect() {
    let memo = "unused";
    let source = source(1, true, memo);
    let literal = wire(&source, memo);
    for changed_before in [false, true] {
        let mut before = source.before.clone();
        let mut after = source.expected.clone();
        let pass_id = EMPTY_ID + 5;
        creation::replacement::metadata::override_role(
            if changed_before {
                &mut before
            } else {
                &mut after
            },
            pass_id,
            1,
            creation::replacement::metadata::Cells {
                name1: Some(Some("ODBC;DRIVER=DifferentUnopenedProvider;")),
                ..Default::default()
            },
        );
        let mut target = MemoryStorage::new(before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            journal::prepare_resizable_v3_expected(
                &mut target,
                &mut file,
                &before,
                &after,
                &mut budget(),
                &|| false,
            )
            .unwrap(),
        );
        let original = file.bytes.get_ref().clone();
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        assert!(
            NativeQueryCreationIntent::decode(&literal, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62804),
                    &mut budget(),
                    &|| false
                )
                .is_err()
        );
        assert_eq!((target.writes, file.writes), writes);
        equal(target.bytes.get_ref(), &before);
        equal(file.bytes.get_ref(), &original);
    }
}
