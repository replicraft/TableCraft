//! Actual fresh native reconstruction qualifies the same complete checked V3.
use super::{Error, Intent, binding, budget, date, fixture, ordinary};
use crate::{
    LocalSelectField, NativeImage, NativeRecoveryQualificationError,
    QueryRelationalReplacementDefinition as Definition,
    RecoverableNativeQueryRelationalReplacementPlan as Plan, RelationalSelectJoinKind,
    RelationalSelectQueryNode, RelationalSelectQuerySpec, SelectQueryDistinct,
    SelectQueryPredicate, SelectQueryProjection, SelectQuerySource,
};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{
        delete, relational_select as relations,
        replacement::definition::{self as definition, Body},
        replacement::original::{self as raw, OrdinaryKind},
        select, update,
    },
    support::io::journal::MemoryStorage,
};

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62821),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn expected_ordinary(source: &relations::Source, kind: OrdinaryKind) -> Vec<u8> {
    let assignments = [update::Assignment {
        target: "[Score]",
        expression: "88",
    }];
    let projections = [select::Projection {
        expression: "88",
        alias: Some("After"),
    }];
    let body = match kind {
        OrdinaryKind::Select => Body::Select(select::Request {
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
            captured_at: date(),
        }),
        OrdinaryKind::Update => Body::Update(update::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: &assignments,
            selection: None,
            captured_at: date(),
        }),
        OrdinaryKind::Delete => Body::Delete(delete::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: None,
            distinct_row: false,
            selection: Some("88"),
            captured_at: date(),
        }),
        OrdinaryKind::Constant => Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: date(),
        },
    };
    definition::after(&source.before, source.native_query_id, body, date())
}

fn with_join<T>(
    source: &relations::Source,
    extra: Option<&str>,
    consume: impl FnOnce(relations::Request<'_>, RelationalSelectQuerySpec<'_>) -> T,
) -> T {
    let tables = [
        relations::Table {
            name: source.tables[0],
            alias: Some("l"),
        },
        relations::Table {
            name: source.tables[1],
            alias: Some("r"),
        },
    ];
    let joins = [relations::Join {
        left: "l",
        right: "r",
        kind: 1,
        condition: "([l].[Id] = [r].[Id])",
    }];
    let mut columns = vec![
        select::Projection {
            expression: "[l].[Id]",
            alias: Some("Key"),
        },
        select::Projection {
            expression: "[r].[Score]",
            alias: Some("Amount"),
        },
    ];
    let mut projections = vec![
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
    ];
    if let Some(extra) = extra {
        columns.push(select::Projection {
            expression: extra,
            alias: Some("Memo"),
        });
        projections.push(SelectQueryProjection::Expression {
            expression: extra,
            alias: Some("Memo"),
        });
    }
    let sources = [
        SelectQuerySource {
            table: source.tables[0],
            alias: Some("l"),
        },
        SelectQuerySource {
            table: source.tables[1],
            alias: Some("r"),
        },
    ];
    let nodes = [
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
    ];
    consume(
        relations::Request {
            destination: "Target",
            tables: &tables,
            joins: &joins,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &columns,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: date(),
        },
        RelationalSelectQuerySpec {
            sources: &sources,
            nodes: &nodes,
            roots: &[2],
            predicate: SelectQueryPredicate {
                distinct: SelectQueryDistinct::All,
                top: None,
            },
            parameters: &[],
            projections: &projections,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
        },
    )
}

fn joined_expected(source: &relations::Source) -> Vec<u8> {
    with_join(source, None, |request, _| {
        definition::after(
            &source.before,
            source.native_query_id,
            Body::RelationalSelect(request),
            date(),
        )
    })
}

fn plan(source: &relations::Source, extra: &str) -> (Plan, Vec<u8>) {
    with_join(source, Some(extra), |request, spec| {
        let expected = definition::after(
            &source.before,
            source.native_query_id,
            Body::RelationalSelect(request),
            date(),
        );
        let definition =
            Definition::capture_relational_select("Target", spec, date(), &mut budget(), &|| false)
                .unwrap();
        let plan = image(&source.before)
            .plan_recoverable_query_relational_replacement(definition, &mut budget(), &|| false)
            .unwrap();
        (plan, expected)
    })
}

#[test]
fn all_five_original_families_reconstruct_the_independent_complete_after_before_effects() {
    let source = fixture();
    let mut cases: Vec<_> = [
        OrdinaryKind::Select,
        OrdinaryKind::Update,
        OrdinaryKind::Delete,
        OrdinaryKind::Constant,
    ]
    .into_iter()
    .map(|kind| (ordinary(&source, kind), expected_ordinary(&source, kind)))
    .collect();
    cases.push((
        raw::relational(&source, date(), binding(&source.before)),
        joined_expected(&source),
    ));
    for (wire, expected) in cases {
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            journal::prepare_resizable_v3_expected(
                &mut target,
                &mut file,
                &source.before,
                &expected,
                &mut budget(),
                &|| false,
            )
            .unwrap(),
        );
        let journal_bytes = file.bytes.get_ref().clone();
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let qualified = Intent::decode(&wire, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(62822), &mut budget(), &|| false)
            .unwrap();
        assert_eq!(qualified.state(), ResizableState::Pending);
        assert_eq!(target.writes, writes.0);
        drop(qualified);
        assert_eq!((target.writes, file.writes), writes);
        assert_eq!(target.bytes.get_ref(), &source.before);
        assert_eq!(file.bytes.get_ref(), &journal_bytes);
    }
}

#[test]
fn genuine_joined_memo_plan_handles_pending_mixed_committed_and_settled_cold_states() {
    let source = fixture();
    let extra = format!("'{}'", "retained payload ".repeat(800));
    for (committed, mixed) in [(false, false), (false, true), (true, false)] {
        let (plan, expected) = plan(&source, &extra);
        assert_eq!(plan.before_bytes(), source.before);
        assert_eq!(plan.after_bytes(), expected);
        assert_eq!(plan.native_query_id(), source.native_query_id);
        assert!(expected.len() > source.before.len());
        let shared = plan.after_shared_bytes();
        assert_eq!(shared.as_ptr(), plan.after_bytes().as_ptr());
        let wire = plan.intent().encode(&mut budget(), &|| false).unwrap();
        let plan = plan
            .requalify_with_budgets(image(&source.before), &mut budget(), &mut budget(), &|| {
                false
            })
            .unwrap();
        assert_eq!(plan.after_bytes(), shared.as_ref());
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        let prepared = plan
            .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
            .unwrap();
        if committed {
            prepared.commit(&mut budget(), &|| false).unwrap();
        } else {
            drop(prepared);
            if mixed {
                target
                    .seek(SeekFrom::Start(source.before.len() as u64))
                    .unwrap();
                target.write_all(&expected[source.before.len()..]).unwrap();
                let changed = source
                    .before
                    .iter()
                    .zip(&expected)
                    .position(|(before, after)| before != after)
                    .unwrap();
                target.seek(SeekFrom::Start(changed as u64)).unwrap();
                target.write_all(&expected[changed..changed + 1]).unwrap();
                assert_ne!(target.bytes.get_ref(), &source.before);
                assert_ne!(target.bytes.get_ref(), &expected);
            }
        }
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let qualified = Intent::decode(&wire, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(62823), &mut budget(), &|| false)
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
            .qualify_retained_recovery(checked, CatalogScope::new(62823), &mut budget(), &|| false)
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
        assert_eq!(
            target.bytes.get_ref(),
            if committed { &expected } else { &source.before }
        );
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        Intent::decode(&wire, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(62824), &mut budget(), &|| false)
            .unwrap()
            .confirm_completed(&mut target, &mut budget(), &|| false)
            .unwrap();
        assert_eq!((target.writes, file.writes), writes);
    }
}

#[test]
fn wrong_source_facts_and_complete_before_after_pairs_refuse_before_storage_writes() {
    let source = fixture();
    let valid_wire = raw::relational(&source, date(), binding(&source.before));
    let expected = joined_expected(&source);
    let source_at = 24 + 116 + "Target".len();
    let bindings_at = source_at
        + 16
        + "Items".len()
        + 1
        + 16
        + "Changes".len()
        + 1
        + 2 * 28
        + 28
        + "([l].[Id] = [r].[Id])".len()
        + 4;
    enum Refusal {
        Identity,
        Before,
        After,
    }
    let mut cases = Vec::new();
    for (offset, value) in [(source_at, 8_u32), (source_at + 4, 8)] {
        let mut altered = valid_wire.clone();
        altered[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        cases.push((
            altered,
            source.before.clone(),
            expected.clone(),
            Refusal::Identity,
        ));
    }
    let mut wrong_number = valid_wire.clone();
    wrong_number[bindings_at + 8..bindings_at + 10].copy_from_slice(&1_u16.to_le_bytes());
    cases.push((
        wrong_number,
        source.before.clone(),
        expected.clone(),
        Refusal::Identity,
    ));
    let mut wrong_before = source.before.clone();
    *wrong_before.last_mut().unwrap() ^= 1;
    cases.push((
        valid_wire.clone(),
        wrong_before,
        expected.clone(),
        Refusal::Before,
    ));
    let mut wrong_after = expected;
    *wrong_after.last_mut().unwrap() ^= 1;
    cases.push((valid_wire, source.before, wrong_after, Refusal::After));
    for (wire, before, after, refusal) in cases {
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
        let journal_bytes = file.bytes.get_ref().clone();
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let error = match Intent::decode(&wire, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(62825), &mut budget(), &|| false)
        {
            Err(error) => error,
            Ok(_) => panic!("wrong facts or complete image cannot qualify"),
        };
        match refusal {
            Refusal::Identity => assert!(matches!(&error, Error::IdentityMismatch), "{error:?}"),
            Refusal::Before => assert!(matches!(&error, Error::BeforeMismatch), "{error:?}"),
            Refusal::After => assert!(
                matches!(
                    &error,
                    Error::Proof(NativeRecoveryQualificationError::ImageMismatch)
                ),
                "{error:?}"
            ),
        }
        assert_eq!((target.writes, file.writes), writes);
        assert_eq!(target.bytes.get_ref(), &before);
        assert_eq!(file.bytes.get_ref(), &journal_bytes);
    }
}
