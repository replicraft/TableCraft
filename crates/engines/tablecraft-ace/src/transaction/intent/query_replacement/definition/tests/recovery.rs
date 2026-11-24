//! Cross-family existing identity and genuine checked-V3 native reconstruction.
use super::{Assignment, Intent, Literal, Projection, basic, budget, date, literal};
use crate::{
    NativeImage, QueryDefinitionReplacementDefinition as Definition, SelectQueryDistinct,
    SelectQueryPredicate, SelectQueryProjection, SelectQuerySource, SelectQuerySpec,
    UpdateQueryAssignment, UpdateQuerySpec,
};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_core::values::LegacyDateTime;
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{
        local_select::Case, replacement, replacement::definition as raw, select, update,
    },
    support::io::journal::MemoryStorage,
};

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(59430),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn read_request<'a>(projections: &'a [select::Projection<'a>]) -> select::Request<'a> {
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
        captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
    }
}

fn update_request<'a>(assignments: &'a [update::Assignment<'a>]) -> update::Request<'a> {
    update::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        parameters: &[],
        assignments,
        selection: None,
        captured_at: LegacyDateTime::from_ole_days(45000.5).unwrap(),
    }
}

fn case(transition: usize) -> (replacement::Source, Vec<u8>, Definition) {
    let old_read = [select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let old_update = [update::Assignment {
        target: "[Score]",
        expression: "77",
    }];
    let next_expression = if transition == 2 {
        format!("'{}'", "R".repeat(2100))
    } else {
        String::from("([Score] + 3)")
    };
    let next_read = [select::Projection {
        expression: &next_expression,
        alias: Some("After"),
    }];
    let next_update = [update::Assignment {
        target: "[Score]",
        expression: &next_expression,
    }];
    let previous = if transition == 0 {
        raw::Body::Select(read_request(&old_read))
    } else {
        raw::Body::Update(update_request(&old_update))
    };
    let next = if transition == 1 {
        raw::Body::Select(read_request(&next_read))
    } else {
        raw::Body::Update(update_request(&next_update))
    };
    let source = raw::source(Case::Ordinary, previous, next, date());
    let typed_read = [SelectQueryProjection::Expression {
        expression: &next_expression,
        alias: Some("After"),
    }];
    let typed_update = [UpdateQueryAssignment {
        target: "[Score]",
        expression: &next_expression,
    }];
    let definition = if transition == 1 {
        Definition::capture_select(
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
                projections: &typed_read,
                selection: None,
                group_by: &[],
                having: None,
                order_by: &[],
            },
            date(),
            &mut budget(),
            &|| false,
        )
    } else {
        Definition::capture_update(
            "Target",
            UpdateQuerySpec {
                table: "Items",
                source_alias: None,
                parameters: &[],
                assignments: &typed_update,
                selection: None,
            },
            date(),
            &mut budget(),
            &|| false,
        )
    }
    .unwrap();
    let projections = [Projection {
        kind: 2,
        number: 0,
        body: &next_expression,
        qualifier: None,
        alias: Some("After"),
    }];
    let assignments = [Assignment {
        target: "[Score]",
        expression: &next_expression,
    }];
    let mut spec: Literal<'_> = basic(if transition == 1 { &projections } else { &[] });
    spec.query_id = source.native_query_id;
    if transition != 1 {
        spec.assignments = Some(&assignments);
    }
    let wire = literal(&source.before, &spec);
    (source, wire, definition)
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete native length");
    let first = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(first.is_none(), "first differing byte: {first:?}");
}

fn catalog_row(bytes: &[u8], id: i32) -> usize {
    let page = 4 * 4096;
    let count = usize::from(u16::from_le_bytes(
        bytes[page + 12..page + 14].try_into().unwrap(),
    ));
    (0..count)
        .map(|slot| {
            let at = page + 14 + 2 * slot;
            page + usize::from(u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()))
        })
        .find(|row| i32::from_le_bytes(bytes[row + 2..row + 6].try_into().unwrap()) == id)
        .unwrap()
}

#[test]
fn cross_family_pending_committed_and_grown_mixed_recovery_keep_exact_existing_identity() {
    for transition in 0..3 {
        let (source, wire, definition) = case(transition);
        let plan = image(&source.before)
            .plan_recoverable_query_definition_replacement(definition, &mut budget(), &|| false)
            .unwrap();
        equal_image(plan.before_bytes(), &source.before);
        equal_image(plan.after_bytes(), &source.expected);
        assert_eq!(plan.native_query_id(), source.native_query_id);
        assert_eq!(
            plan.intent().encode(&mut budget(), &|| false).unwrap(),
            wire
        );

        let old = catalog_row(&source.before, source.native_query_id);
        let new = catalog_row(plan.after_bytes(), source.native_query_id);
        assert_eq!(
            &plan.after_bytes()[new + 12..new + 20],
            &source.before[old + 12..old + 20]
        );
        assert_eq!(
            &plan.after_bytes()[new + 20..new + 28],
            &date().to_bits().to_le_bytes()
        );
        assert_eq!(
            u32::from_le_bytes(plan.after_bytes()[new + 28..new + 32].try_into().unwrap()),
            if transition == 1 { 0 } else { 0x30 }
        );
        assert_eq!(source.expected.len() > source.before.len(), transition == 2);
        // Each protocol target owns mutable custody independently of the raw oracle.
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        let prepared = plan
            .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
            .unwrap();
        if transition == 1 {
            prepared.commit(&mut budget(), &|| false).unwrap();
        } else {
            drop(prepared);
            if transition == 2 {
                // Publish real appended Memo pages and a prefix of changed old
                // pages, leaving a genuinely mixed pending target at grown EOF.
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
                    .filter_map(|(offset, (a, b))| (a != b).then_some(offset))
                    .collect();
                assert!(differences.len() > 1);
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
            .qualify_retained_recovery(checked, CatalogScope::new(59431), &mut budget(), &|| false)
            .unwrap();
        assert_eq!(target.writes, writes.0);
        assert_eq!(
            qualified.state(),
            if transition == 1 {
                ResizableState::Committed
            } else {
                ResizableState::Pending
            }
        );
        // Release the checked journal borrow to observe that qualification had
        // no effects, then obtain the actual checked owner used for recovery.
        drop(qualified);
        assert_eq!((target.writes, file.writes), writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let qualified = Intent::decode(&wire, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(59431), &mut budget(), &|| false)
            .unwrap();
        let outcome = qualified
            .recover_retained(&mut target, &mut budget(), &|| false)
            .unwrap();
        assert_eq!(
            outcome,
            if transition == 1 {
                RecoveryOutcome::Committed
            } else {
                RecoveryOutcome::RolledBack
            }
        );

        let expected = if transition == 1 {
            &source.expected
        } else {
            &source.before
        };
        equal_image(target.bytes.get_ref(), expected);

        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        Intent::decode(&wire, &mut budget(), &|| false)
            .unwrap()
            .qualify_retained_recovery(checked, CatalogScope::new(59432), &mut budget(), &|| false)
            .unwrap()
            .confirm_completed(&mut target, &mut budget(), &|| false)
            .unwrap();
        assert_eq!((target.writes, file.writes), writes);
    }
}

#[test]
fn altered_binding_identity_or_update_body_cannot_recover_the_real_prepared_replacement() {
    for fault in 0..4 {
        let (source, mut wire, definition) = case(0);
        let plan = image(&source.before)
            .plan_recoverable_query_definition_replacement(definition, &mut budget(), &|| false)
            .unwrap();
        // Each protocol target owns mutable custody independently of the raw oracle.
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            plan.prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                .unwrap(),
        );
        match fault {
            0 => wire[24] ^= 1,
            1 => wire[56] ^= 1,
            2 => wire[68] ^= 1,
            3 => {
                let at = wire
                    .windows(b"([Score] + 3)".len())
                    .position(|bytes| bytes == b"([Score] + 3)")
                    .unwrap();
                wire[at + "([Score] + ".len()] = b'4';
            }
            _ => unreachable!(),
        }
        let altered = Intent::decode(&wire, &mut budget(), &|| false).unwrap();

        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        assert!(
            altered
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(59433),
                    &mut budget(),
                    &|| false,
                )
                .is_err()
        );
        assert_eq!((target.writes, file.writes), writes);
        equal_image(target.bytes.get_ref(), &source.before);
    }
}
