//! Cold checked-V3 reconstruction uses actual four-body originals and raw images.
use super::{Intent, budget, date, literal};
use crate::{
    DeleteQuerySpec, DeleteQueryTargets, NativeImage,
    QueryDefinitionReplacementDefinition as Definition, SelectQueryDistinct, SelectQueryPredicate,
    SelectQueryProjection, SelectQuerySource, SelectQuerySpec, UpdateQueryAssignment,
    UpdateQuerySpec,
};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{
        delete, local_select::Case, replacement, replacement::definition as raw, select, update,
    },
    support::io::journal::MemoryStorage,
};

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62701),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn read<'a>(projections: &'a [select::Projection<'a>]) -> select::Request<'a> {
    select::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: date(),
    }
}

fn case(kind: u16) -> (replacement::Source, Vec<u8>, Definition) {
    let old = [select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let expression = if kind == 3 {
        format!("NeverRunMe('{}')", "Memo".repeat(700))
    } else {
        String::from("88")
    };
    let projections = [select::Projection {
        expression: &expression,
        alias: Some("After"),
    }];
    let assignments = [update::Assignment {
        target: "[Score]",
        expression: &expression,
    }];
    let body = match kind {
        1 => raw::Body::Select(read(&projections)),
        2 => raw::Body::Update(update::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: &assignments,
            selection: None,
            captured_at: date(),
        }),
        3 => raw::Body::Delete(delete::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: None,
            distinct_row: false,
            selection: Some(&expression),
            captured_at: date(),
        }),
        4 => raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: date(),
        },
        _ => unreachable!(),
    };
    let source = raw::source(Case::Ordinary, raw::Body::Select(read(&old)), body, date());
    let definition = match kind {
        1 => Definition::capture_select(
            "Target",
            SelectQuerySpec {
                source: SelectQuerySource {
                    table: "Items",
                    alias: None,
                },
                predicate: SelectQueryPredicate {
                    distinct: SelectQueryDistinct::All,
                    top: None,
                },
                parameters: &[],
                projections: &[SelectQueryProjection::Expression {
                    expression: &expression,
                    alias: Some("After"),
                }],
                selection: None,
                group_by: &[],
                having: None,
                order_by: &[],
            },
            date(),
            &mut budget(),
            &|| false,
        ),
        2 => Definition::capture_update(
            "Target",
            UpdateQuerySpec {
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: &[UpdateQueryAssignment {
                    target: "[Score]",
                    expression: &expression,
                }],
                selection: None,
            },
            date(),
            &mut budget(),
            &|| false,
        ),
        3 => Definition::capture_delete(
            "Target",
            DeleteQuerySpec {
                table: "Items",
                source_alias: None,
                parameters: &[],
                targets: DeleteQueryTargets::All,
                distinct_row: false,
                selection: Some(&expression),
            },
            date(),
            &mut budget(),
            &|| false,
        ),
        4 => {
            Definition::capture_constant("Target", "Answer", -17, date(), &mut budget(), &|| false)
        }
        _ => unreachable!(),
    }
    .unwrap();
    let wire = literal(&source.before, kind, source.native_query_id, &expression);
    (source, wire, definition)
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len());
    let first = actual
        .iter()
        .zip(expected)
        .position(|(left, right)| left != right);
    assert!(first.is_none(), "first differing image byte: {first:?}");
}

#[test]
fn actual_four_body_plans_and_cold_pending_committed_settled_recovery_match_full_raw_images() {
    for kind in 1..=4 {
        for committed in [false, true] {
            let (source, wire, definition) = case(kind);
            let plan = image(&source.before)
                .plan_recoverable_query_body_replacement(definition, &mut budget(), &|| false)
                .unwrap();
            equal_image(plan.before_bytes(), &source.before);
            equal_image(plan.after_bytes(), &source.expected);
            assert_eq!(plan.native_query_id(), source.native_query_id);
            assert_eq!(
                plan.intent().encode(&mut budget(), &|| false).unwrap(),
                wire
            );
            let plan = plan
                .requalify_with_budgets(
                    image(&source.before),
                    &mut budget(),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            let mut target = MemoryStorage::new(source.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            let prepared = plan
                .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                .unwrap();
            if committed {
                prepared.commit(&mut budget(), &|| false).unwrap();
            } else {
                drop(prepared);
                if kind == 3 {
                    assert!(source.expected.len() > source.before.len());
                    target
                        .seek(SeekFrom::Start(source.before.len() as u64))
                        .unwrap();
                    target
                        .write_all(&source.expected[source.before.len()..])
                        .unwrap();
                    let differences: Vec<_> = source
                        .before
                        .iter()
                        .zip(&source.expected)
                        .enumerate()
                        .filter_map(|(offset, (left, right))| (left != right).then_some(offset))
                        .collect();
                    let split = differences[differences.len() / 2];
                    target.seek(SeekFrom::Start(0)).unwrap();
                    target.write_all(&source.expected[..split]).unwrap();
                    assert_ne!(target.bytes.get_ref(), &source.before);
                    assert_ne!(target.bytes.get_ref(), &source.expected);
                }
            }
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let qualified = Intent::decode(&wire, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62702),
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
            let outcome = Intent::decode(&wire, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62702),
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
            equal_image(
                target.bytes.get_ref(),
                if committed {
                    &source.expected
                } else {
                    &source.before
                },
            );
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            Intent::decode(&wire, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62703),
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
fn wrong_binding_identity_source_date_or_body_cannot_qualify_real_checked_journal() {
    for kind in 1..=4 {
        for fault in 0..6 {
            if kind == 4 && matches!(fault, 2 | 3) {
                continue;
            }
            let (source, mut wire, definition) = case(kind);
            let plan = image(&source.before)
                .plan_recoverable_query_body_replacement(definition, &mut budget(), &|| false)
                .unwrap();
            let mut target = MemoryStorage::new(source.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            drop(
                plan.prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                    .unwrap(),
            );
            let offset = match fault {
                0 => 24,
                1 => 56,
                2 => 60,
                3 => 64,
                4 => 68,
                5 => wire.len() - 1,
                _ => unreachable!(),
            };
            wire[offset] ^= 1;
            let altered = Intent::decode(&wire, &mut budget(), &|| false).unwrap();
            let writes = (target.writes, file.writes);
            let bytes = file.bytes.get_ref().clone();
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            assert!(
                altered
                    .qualify_retained_recovery(
                        checked,
                        CatalogScope::new(62704),
                        &mut budget(),
                        &|| false
                    )
                    .is_err()
            );
            assert_eq!((target.writes, file.writes), writes);
            equal_image(target.bytes.get_ref(), &source.before);
            equal_image(file.bytes.get_ref(), &bytes);
        }
    }
}

#[test]
fn genuine_source_free_before_reconstructs_and_rolls_back_with_absent_source_identity() {
    use tablecraft_testkit::fixtures::access::saved_queries::creation;

    let source = creation::source("Target", "Before", 42, date());
    let expected = raw::after(
        &source.expected,
        source.native_query_id,
        raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: date(),
        },
        date(),
    );
    let definition =
        Definition::capture_constant("Target", "Answer", -17, date(), &mut budget(), &|| false)
            .unwrap();
    let plan = image(&source.expected)
        .plan_recoverable_query_body_replacement(definition, &mut budget(), &|| false)
        .unwrap();
    let wire = literal(&source.expected, 4, source.native_query_id, "unused");
    assert_eq!(
        plan.intent().encode(&mut budget(), &|| false).unwrap(),
        wire
    );
    assert_eq!(plan.intent().source_native_id(), None);
    assert_eq!(plan.intent().source_definition_page(), None);
    equal_image(plan.after_bytes(), &expected);
    let mut target = MemoryStorage::new(source.expected.clone());
    let mut file = MemoryStorage::new(Vec::new());
    drop(
        plan.prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
            .unwrap(),
    );
    let writes = (target.writes, file.writes);
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    let qualified = Intent::decode(&wire, &mut budget(), &|| false)
        .unwrap()
        .qualify_retained_recovery(checked, CatalogScope::new(62706), &mut budget(), &|| false)
        .unwrap();
    assert_eq!(qualified.state(), ResizableState::Pending);
    drop(qualified);
    assert_eq!((target.writes, file.writes), writes);
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    let outcome = Intent::decode(&wire, &mut budget(), &|| false)
        .unwrap()
        .qualify_retained_recovery(checked, CatalogScope::new(62706), &mut budget(), &|| false)
        .unwrap()
        .recover_retained(&mut target, &mut budget(), &|| false)
        .unwrap();
    assert_eq!(outcome, RecoveryOutcome::RolledBack);
    equal_image(target.bytes.get_ref(), &source.expected);
}
