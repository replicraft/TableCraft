//! Actual DELETE plans and cold V3 recovery retain independent full-image ownership.
use super::{Intent, Literal, Parameter, basic, budget, date, literal};
use crate::{
    DeleteQueryCreationDefinition, DeleteQuerySpec, DeleteQueryTargets, NativeImage,
    RecoverableNativeDeleteQueryCreationPlan, SelectQueryParameter, SelectQueryParameterType,
};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{delete as raw, local_select::Case, select},
    support::io::journal::MemoryStorage,
};

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(62501),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn case(kind: Case, all: bool) -> (raw::Source, DeleteQueryCreationDefinition, Vec<u8>) {
    let selection = format!("NeverRunMe('{}') IS NOT NULL", "long新".repeat(600));
    let targets = ["[P].[Id]", "[Elsewhere].[Unbound]"];
    let parameters = [Parameter {
        name: "Floor",
        tag: 4,
        length: None,
    }];
    let raw_parameters = [select::Parameter {
        name: "Floor",
        native_type: 4,
        length: None,
    }];
    let typed_parameters = [SelectQueryParameter {
        name: "Floor",
        data_type: SelectQueryParameterType::Int32,
    }];
    let source = raw::source(
        kind,
        raw::Request {
            destination: "CreatedDelete",
            table: "Items",
            source_alias: Some("P"),
            parameters: &raw_parameters,
            targets: (!all).then_some(&targets[..]),
            distinct_row: true,
            selection: Some(&selection),
            captured_at: date(),
        },
    );
    let definition = DeleteQueryCreationDefinition::capture(
        "CreatedDelete",
        DeleteQuerySpec {
            table: "Items",
            source_alias: Some("P"),
            parameters: &typed_parameters,
            targets: if all {
                DeleteQueryTargets::All
            } else {
                DeleteQueryTargets::Expressions(&targets)
            },
            distinct_row: true,
            selection: Some(&selection),
        },
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let mut spec: Literal<'_> = basic((!all).then_some(&targets[..]));
    spec.id = source.native_query_id;
    spec.source = source.source_native_id;
    spec.definition = source.source_definition_page;
    spec.alias = Some("P");
    spec.parameters = &parameters;
    spec.distinct_row = true;
    spec.selection = Some(&selection);
    let wire = literal(&source.before, &spec);
    (source, definition, wire)
}

fn plan(
    source: &raw::Source,
    definition: DeleteQueryCreationDefinition,
) -> RecoverableNativeDeleteQueryCreationPlan {
    image(&source.before)
        .plan_recoverable_delete_query_creation(definition, &mut budget(), &|| false)
        .unwrap()
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete native length");
    let first = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(
        first.is_none(),
        "first differing complete-image byte {first:?}"
    );
}

#[test]
fn actual_delete_plan_matches_literal_requalifies_and_retains_shared_complete_after() {
    for kind in [Case::Ordinary, Case::MissingStorage] {
        for all in [false, true] {
            let (source, definition, wire) = case(kind, all);
            let captured = plan(&source, definition);
            equal_image(captured.before_bytes(), &source.before);
            equal_image(captured.after_bytes(), &source.expected);
            assert_eq!(
                captured.intent().encode(&mut budget(), &|| false).unwrap(),
                wire
            );
            assert_eq!(captured.native_query_id(), source.native_query_id);
            assert_eq!(captured.intent().declaration().targets().is_none(), all);
            assert!(captured.intent().declaration().distinct_row());
            assert!(source.expected.len() > source.before.len());
            let shared = captured.after_shared_bytes();
            assert_eq!(shared.as_ptr(), captured.after_bytes().as_ptr());
            let rebuilt = captured
                .requalify_with_budgets(
                    image(&source.before),
                    &mut budget(),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
            equal_image(rebuilt.after_bytes(), &source.expected);
            drop(rebuilt);
            equal_image(&shared, &source.expected);
        }
    }
}

#[test]
fn pending_grown_mixed_and_committed_delete_creation_use_same_checked_owner_and_settle() {
    for kind in [Case::Ordinary, Case::MissingStorage] {
        for state in 0..3 {
            let (source, definition, wire) = case(kind, state == 0);
            let mut target = MemoryStorage::new(source.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            let prepared = plan(&source, definition)
                .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                .unwrap();
            if state == 2 {
                prepared.commit(&mut budget(), &|| false).unwrap();
            } else {
                drop(prepared);
                if state == 1 {
                    let differences: Vec<_> = source
                        .before
                        .iter()
                        .zip(&source.expected)
                        .enumerate()
                        .filter_map(|(offset, (a, b))| (a != b).then_some(offset))
                        .collect();
                    assert!(differences.len() > 1);
                    let split = differences[differences.len() / 2];
                    target
                        .seek(SeekFrom::Start(source.before.len() as u64))
                        .unwrap();
                    target
                        .write_all(&source.expected[source.before.len()..])
                        .unwrap();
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
                    CatalogScope::new(62502),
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
            drop(qualified);
            assert_eq!((target.writes, file.writes), writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let qualified = Intent::decode(&wire, &mut budget(), &|| false)
                .unwrap()
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(62505),
                    &mut budget(),
                    &|| false,
                )
                .unwrap();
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
            equal_image(
                target.bytes.get_ref(),
                if state == 2 {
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
                    CatalogScope::new(62503),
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
fn altered_binding_creation_identity_date_or_body_cannot_authorize_prepared_delete_publication() {
    for fault in 0..6 {
        let (source, definition, mut wire) = case(Case::Ordinary, false);
        let mut target = MemoryStorage::new(source.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            plan(&source, definition)
                .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
                .unwrap(),
        );
        match fault {
            0 => wire[24] ^= 1,
            1 => wire[56] ^= 1,
            2 => wire[68] ^= 1,
            4 => wire[60] ^= 1,
            5 => wire[64] ^= 1,
            3 => {
                let at = wire
                    .windows(b"[P].[Id]".len())
                    .position(|bytes| bytes == b"[P].[Id]")
                    .unwrap();
                wire[at + 5] = b'X';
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
                    CatalogScope::new(62504),
                    &mut budget(),
                    &|| false
                )
                .is_err()
        );
        assert_eq!((target.writes, file.writes), writes);
        equal_image(target.bytes.get_ref(), &source.before);
    }
}
