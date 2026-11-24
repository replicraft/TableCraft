//! Real native UPDATE reconstruction and V3 custody, using independent full images.
use super::{Assignment, Error, Intent, Parameter, basic, budget, date, literal};
use crate::queries::creation::effect::{NativeQueryCreationParts, NativeUpdateQueryCreationParts};
use crate::{
    NativeImage, NativeQueryCreationIntent, QueryCreationDefinition, QueryCreationIntentError,
    RecoverableNativeUpdateQueryCreationPlan, SelectQueryParameter, SelectQueryParameterType,
    UpdateQueryAssignment, UpdateQueryCreationDefinition, UpdateQuerySpec,
};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{local_select::Case, update as raw},
    support::io::journal::MemoryStorage,
};

fn long_expression() -> String {
    // The UTF16 payload requires chained external Memo, not a giant inline row.
    format!("\"{}\"", "x".repeat(2200))
}

fn source(case: Case) -> raw::Source {
    let expression = long_expression();
    raw::source(
        case,
        raw::Request {
            destination: "CreatedUpdate",
            table: "Items",
            source_alias: Some("P"),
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
            assignments: &[
                raw::Assignment {
                    target: "[P].[Score]",
                    expression: "[Table2].[col3]",
                },
                raw::Assignment {
                    target: "[Table2].[col1]",
                    expression: &expression,
                },
            ],
            selection: Some("([P].[Id] >= [Floor])"),
            captured_at: date(),
        },
    )
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(55401),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn definition() -> UpdateQueryCreationDefinition {
    let expression = long_expression();
    UpdateQueryCreationDefinition::capture(
        "CreatedUpdate",
        UpdateQuerySpec {
            table: "Items",
            source_alias: Some("P"),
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
            assignments: &[
                UpdateQueryAssignment {
                    target: "[P].[Score]",
                    expression: "[Table2].[col3]",
                },
                UpdateQueryAssignment {
                    target: "[Table2].[col1]",
                    expression: &expression,
                },
            ],
            selection: Some("([P].[Id] >= [Floor])"),
        },
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn plan(case: &raw::Source) -> RecoverableNativeUpdateQueryCreationPlan {
    image(&case.before)
        .plan_recoverable_update_query_creation(definition(), &mut budget(), &|| false)
        .unwrap()
}

fn original_bytes(case: &raw::Source) -> Vec<u8> {
    let expression = long_expression();
    let assignments = [
        Assignment {
            target: "[P].[Score]",
            expression: "[Table2].[col3]",
        },
        Assignment {
            target: "[Table2].[col1]",
            expression: &expression,
        },
    ];
    let parameters = [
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
    let mut spec = basic(&assignments);
    spec.query_id = case.native_query_id;
    spec.source_id = case.source_native_id;
    spec.definition = case.source_definition_page;
    spec.source_alias = Some("P");
    spec.parameters = &parameters;
    spec.selection = Some("([P].[Id] >= [Floor])");
    literal(&case.before, &spec)
}

fn original(case: &raw::Source) -> Intent {
    Intent::decode(&original_bytes(case), &mut budget(), &|| false).unwrap()
}

#[test]
fn actual_update_plan_matches_literal_and_full_raw_unbound_chained_body() {
    for kind in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::GeneratedPrimary,
        Case::MissingStorage,
    ] {
        let case = source(kind);
        let captured = plan(&case);
        assert!(captured.before_bytes() == case.before);
        assert!(
            captured.after_bytes() == case.expected,
            "full raw AFTER: {kind:?}"
        );
        assert!(
            captured.intent().encode(&mut budget(), &|| false).unwrap() == original_bytes(&case)
        );
        assert_eq!(
            captured.intent().declaration().assignments()[1].target(),
            "[Table2].[col1]"
        );
        assert!(case.expected.len() >= case.before.len() + 2 * 4096);
        let shared = captured.after_shared_bytes();
        assert_eq!(shared.as_ptr(), captured.after_bytes().as_ptr());
        let rebuilt = captured
            .requalify_with_budgets(image(&case.before), &mut budget(), &mut budget(), &|| false)
            .unwrap();
        assert!(rebuilt.after_bytes() == case.expected);
        drop(rebuilt);
        assert!(shared.as_ref() == case.expected);
    }
}

#[test]
fn pending_grown_memo_mix_rolls_back_and_committed_update_settles_without_replay() {
    for kind in [Case::Ordinary, Case::MissingStorage] {
        let case = source(kind);
        for state in 0..3 {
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
                    // Genuine append-first torn publication includes the grown
                    // external Expression chunks before a catalog/storage prefix.
                    target
                        .seek(SeekFrom::Start(case.before.len() as u64))
                        .unwrap();
                    target
                        .write_all(&case.expected[case.before.len()..])
                        .unwrap();
                    target.seek(SeekFrom::Start(0)).unwrap();
                    target.write_all(&case.expected[..split]).unwrap();
                    assert!(target.bytes.get_ref() != &case.before);
                    assert!(target.bytes.get_ref() != &case.expected);
                    assert_eq!(target.bytes.get_ref().len(), case.expected.len());
                }
            }
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let qualified = original(&case)
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(55402),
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
            // Recovery consumes the checked journal borrow. Inspection,
            // qualification and recovery must all leave its bytes unwritten.
            assert_eq!(file.writes, writes.1);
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
            assert!(target.bytes.get_ref() == expected);
            assert_eq!(target.bytes.get_ref().len(), expected.len());
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            original(&case)
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(55403),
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
fn foreign_update_rhs_binding_source_date_or_after_never_gain_cold_authority() {
    let case = source(Case::Ordinary);
    let wire = original_bytes(&case);
    // A different valid inert RHS must not inherit the journal's original UPDATE.
    let rhs = wire
        .windows(b"[Table2].[col3]".len())
        .position(|bytes| bytes == b"[Table2].[col3]")
        .unwrap();
    for offset in [24, 56, 60, 64, 68, rhs + 12] {
        let mut wrong = wire.clone();
        wrong[offset] ^= 1;
        let intent = Intent::decode(&wrong, &mut budget(), &|| false).unwrap();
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
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        assert!(
            intent
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(55404),
                    &mut budget(),
                    &|| false
                )
                .is_err(),
            "offset {offset}"
        );
        assert_eq!((target.writes, file.writes), writes);
        assert!(target.bytes.get_ref() == &case.before);
    }
    // A journal with a physically different protected image cannot be justified
    // by an otherwise valid UPDATE declaration and BEFORE digest.
    let mut foreign = case.expected.clone();
    foreign[3 * 4096 + 3000] ^= 1;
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
    let writes = (target.writes, file.writes);
    let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
    assert!(
        original(&case)
            .qualify_retained_recovery(checked, CatalogScope::new(55405), &mut budget(), &|| false)
            .is_err()
    );
    assert_eq!((target.writes, file.writes), writes);
}

#[test]
fn stale_before_and_unpaid_or_cancelled_reconstruction_keep_resources_untouched() {
    let case = source(Case::Ordinary);
    let mut stale = case.before.clone();
    stale[3 * 4096 + 3000] ^= 1;
    assert!(matches!(
        plan(&case).requalify_with_budgets(image(&stale), &mut budget(), &mut budget(), &|| false),
        Err(Error::BeforeMismatch)
    ));
    let mut target = MemoryStorage::new(stale);
    let mut file = MemoryStorage::new(Vec::new());
    assert!(
        plan(&case)
            .prepare_retained(&mut target, &mut file, &mut budget(), &|| false)
            .is_err()
    );
    assert_eq!((target.writes, file.writes), (0, 0));
    for cancelled in [false, true] {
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
        let writes = (target.writes, file.writes);
        let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
        let mut pool = if cancelled {
            budget()
        } else {
            ResourceBudget::new(0, 0, 0)
        };
        assert!(
            original(&case)
                .qualify_retained_recovery(checked, CatalogScope::new(55406), &mut pool, &|| {
                    cancelled
                })
                .is_err()
        );
        assert_eq!((target.writes, file.writes), writes);
    }
}

#[test]
fn actual_update_effect_cannot_mint_an_old_constant_original() {
    let case = source(Case::Ordinary);
    let (_, effect, _) = NativeUpdateQueryCreationParts::prepare(
        image(&case.before),
        definition(),
        &mut budget(),
        &|| false,
    )
    .unwrap()
    .into_parts();
    assert!(effect.is_update());
    assert!(!effect.is_constant());
    assert!(!effect.is_select());
    let definition = QueryCreationDefinition::capture(
        "CreatedUpdate",
        "Answer",
        99,
        date(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert!(matches!(
        NativeQueryCreationIntent::capture(
            NativeQueryCreationParts { definition, effect },
            &mut budget(),
            &|| false
        ),
        Err(QueryCreationIntentError::IdentityMismatch)
    ));
}
