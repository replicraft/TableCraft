//! Existing identity, complete raw replacement and real checked-V3 custody.
use super::{Error, Intent, Literal, Parameter, Projection, Sort, basic, budget, date, literal};
use crate::{
    LocalSelectField, NativeImage, RecoverableNativeSelectQueryReplacementPlan,
    SelectQueryDistinct, SelectQueryParameter, SelectQueryParameterType, SelectQueryPredicate,
    SelectQueryProjection, SelectQueryReplacementDefinition, SelectQuerySort, SelectQuerySource,
    SelectQuerySpec, SelectQueryTop,
};
use std::io::{Cursor, Seek, SeekFrom, Write};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_io::journal::{self, RecoveryOutcome, ResizableState};
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{
        local_select::Case, replacement as raw, select as declarations,
    },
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
const SORTS: [Sort<'static>; 1] = [Sort {
    expression: "[Total]",
    descending: true,
}];

struct CaseData {
    raw: raw::Source,
    expression: String,
}

fn request<'a>(projections: &'a [declarations::Projection<'a>]) -> declarations::Request<'a> {
    declarations::Request {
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

fn source(case: Case, grown: bool) -> CaseData {
    let previous = [declarations::Projection {
        expression: "[Id]",
        alias: None,
    }];
    let expression = if grown {
        format!("'{}'", "R".repeat(2100))
    } else {
        String::from("Sum([P].[Score])")
    };
    let projections = [
        declarations::Projection {
            expression: "[P].[Id]",
            alias: Some("Bucket"),
        },
        declarations::Projection {
            expression: &expression,
            alias: Some("Total"),
        },
    ];
    let parameters = [
        declarations::Parameter {
            name: "Floor",
            native_type: 4,
            length: None,
        },
        declarations::Parameter {
            name: "[P!Q]",
            native_type: 10,
            length: Some(7),
        },
    ];
    let sorts = [declarations::Sort {
        expression: "[Total]",
        direction: Some("D"),
    }];
    let mut replacement = request(&projections);
    replacement.source_alias = Some("P");
    replacement.flags = 50;
    replacement.top = Some("25");
    replacement.parameters = &parameters;
    replacement.selection = Some("([P].[Score] >= [Floor])");
    replacement.group_by = &["[P].[Id]"];
    replacement.having = Some("(Sum([P].[Score]) > 0)");
    replacement.order_by = &sorts;
    let raw = raw::source(case, request(&previous), replacement, date());
    CaseData { raw, expression }
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(bytes),
        CatalogScope::new(59220),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn definition(case: &CaseData) -> SelectQueryReplacementDefinition {
    SelectQueryReplacementDefinition::capture(
        "Target",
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
                    expression: &case.expression,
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

fn plan(case: &CaseData) -> RecoverableNativeSelectQueryReplacementPlan {
    image(&case.raw.before)
        .plan_recoverable_select_query_replacement(definition(case), &mut budget(), &|| false)
        .unwrap()
}

fn wire(case: &CaseData) -> Vec<u8> {
    let projections = [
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
            body: &case.expression,
            qualifier: None,
            alias: Some("Total"),
        },
    ];
    let mut spec: Literal<'_> = basic(&projections);
    spec.query_id = case.raw.native_query_id;
    spec.source_alias = Some("P");
    spec.parameters = &PARAMETERS;
    spec.flags = 50;
    spec.top = 25;
    spec.selection = Some("([P].[Score] >= [Floor])");
    spec.groups = &["[P].[Id]"];
    spec.having = Some("(Sum([P].[Score]) > 0)");
    spec.sorts = &SORTS;
    literal(&case.raw.before, &spec)
}

fn original(case: &CaseData) -> Intent {
    Intent::decode(&wire(case), &mut budget(), &|| false).unwrap()
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len());
    let first = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(
        first.is_none(),
        "complete native image first differing byte: {first:?}"
    );
}

fn catalog_row(bytes: &[u8], native_id: i32) -> usize {
    let base = 4 * 4096;
    let count = u16::from_le_bytes(bytes[base + 12..base + 14].try_into().unwrap());
    let mut selected = None;
    for slot in 0..usize::from(count) {
        let at = base + 14 + 2 * slot;
        let row = base + usize::from(u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()));
        if i32::from_le_bytes(bytes[row + 2..row + 6].try_into().unwrap()) == native_id {
            assert!(selected.replace(row).is_none());
        }
    }
    selected.unwrap()
}

#[test]
fn actual_plan_matches_literal_original_and_complete_raw_after_in_every_source_cohort() {
    for kind in [
        Case::Ordinary,
        Case::Empty,
        Case::Nullable,
        Case::GeneratedPrimary,
        Case::RequiredText,
    ] {
        let case = source(kind, false);
        let captured = plan(&case);
        equal_image(captured.before_bytes(), &case.raw.before);
        equal_image(captured.after_bytes(), &case.raw.expected);
        assert_eq!(captured.native_query_id(), case.raw.native_query_id);
        let old_row = catalog_row(&case.raw.before, case.raw.native_query_id);
        let new_row = catalog_row(captured.after_bytes(), case.raw.native_query_id);
        assert_eq!(
            &captured.after_bytes()[new_row + 12..new_row + 20],
            &case.raw.before[old_row + 12..old_row + 20],
            "DateCreate retains the existing object's original bits"
        );
        assert_eq!(
            &captured.after_bytes()[new_row + 20..new_row + 28],
            &date().to_bits().to_le_bytes(),
            "only the explicit DateUpdate is replaced"
        );
        assert_eq!(
            captured.intent().captured_update().to_bits(),
            date().to_bits()
        );
        assert_eq!(
            captured.intent().encode(&mut budget(), &|| false).unwrap(),
            wire(&case)
        );
        assert_eq!(
            captured.intent().projected_native_numbers(),
            &[Some(0), None]
        );
        let shared = captured.after_shared_bytes();
        assert_eq!(shared.as_ptr(), captured.after_bytes().as_ptr());
        let rebuilt = captured
            .requalify_with_budgets(
                image(&case.raw.before),
                &mut budget(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        equal_image(rebuilt.after_bytes(), &case.raw.expected);
        drop(rebuilt);
        equal_image(shared.as_ref(), &case.raw.expected);
    }
}

#[test]
fn pending_mixed_grown_chained_publication_committed_and_settled_use_same_checked_v3() {
    for grown in [false, true] {
        let case = source(Case::Ordinary, grown);
        assert_eq!(case.raw.expected.len() > case.raw.before.len(), grown);
        for state in 0..3 {
            // NO_CLONE: Each real protocol target is independently mutable while
            // raw BEFORE/AFTER remain unchanged full-image recovery oracles.
            let mut target = MemoryStorage::new(case.raw.before.clone());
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
                        .raw
                        .before
                        .iter()
                        .zip(&case.raw.expected)
                        .enumerate()
                        .filter_map(|(offset, (a, b))| (a != b).then_some(offset))
                        .collect();
                    assert!(differences.len() > 1);
                    let split = differences[differences.len() / 2];
                    // Genuine append-first publication: allocated EOF pages may
                    // already exist before a prefix of catalog/storage edits.
                    if case.raw.expected.len() > case.raw.before.len() {
                        target
                            .seek(SeekFrom::Start(case.raw.before.len() as u64))
                            .unwrap();
                        target
                            .write_all(&case.raw.expected[case.raw.before.len()..])
                            .unwrap();
                    }
                    target.seek(SeekFrom::Start(0)).unwrap();
                    target.write_all(&case.raw.expected[..split]).unwrap();
                    assert_ne!(target.bytes.get_ref(), &case.raw.before);
                    assert_ne!(target.bytes.get_ref(), &case.raw.expected);
                    assert_eq!(target.bytes.get_ref().len(), case.raw.expected.len());
                }
            }
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            let qualified = original(&case)
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(59221),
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
                &case.raw.expected
            } else {
                &case.raw.before
            };
            equal_image(target.bytes.get_ref(), expected);
            assert_eq!(target.bytes.get_ref().len(), expected.len());
            let writes = (target.writes, file.writes);
            let checked = journal::inspect_v3(&mut file, &mut budget(), &|| false).unwrap();
            original(&case)
                .qualify_retained_recovery(
                    checked,
                    CatalogScope::new(59222),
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
    let case = source(Case::Ordinary, false);
    for offset in [24, 56, 60, 64, 68] {
        let mut wrong = wire(&case);
        wrong[offset] ^= 1;
        let intent = Intent::decode(&wrong, &mut budget(), &|| false).unwrap();
        // NO_CLONE: Mutable protocol state remains distinct from the full binding oracle.
        let mut target = MemoryStorage::new(case.raw.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            journal::prepare_resizable_v3_expected(
                &mut target,
                &mut file,
                &case.raw.before,
                &case.raw.expected,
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
                    CatalogScope::new(59223),
                    &mut budget(),
                    &|| false
                )
                .is_err(),
            "offset {offset}"
        );
        assert_eq!((target.writes, file.writes), (0, writes));
        assert_eq!(target.bytes.get_ref(), &case.raw.before);
    }
    for grown in [false, true] {
        let case = source(Case::Ordinary, grown);
        let creation_date = catalog_row(&case.raw.expected, case.raw.native_query_id) + 12;
        for offset in [3 * 4096 + 3000, case.raw.expected.len() - 20, creation_date] {
            // NO_CLONE: A foreign expected image must stay independent of the
            // valid full raw AFTER used by the semantic reconstruction owner.
            let mut foreign = case.raw.expected.clone();
            foreign[offset] ^= 1;
            // NO_CLONE: The mutable target retains its own source bytes.
            let mut target = MemoryStorage::new(case.raw.before.clone());
            let mut file = MemoryStorage::new(Vec::new());
            drop(
                journal::prepare_resizable_v3_expected(
                    &mut target,
                    &mut file,
                    &case.raw.before,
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
                        CatalogScope::new(59224),
                        &mut budget(),
                        &|| false
                    )
                    .is_err()
            );
            assert_eq!((target.writes, file.writes), (0, writes));
            assert_eq!(target.bytes.get_ref(), &case.raw.before);
        }
    }
}

#[test]
fn stale_targets_cancelled_qualification_and_old_protocols_remain_closed() {
    let case = source(Case::Ordinary, false);
    // NO_CLONE: A stale protected-byte image is independent of its original oracle.
    let mut stale = case.raw.before.clone();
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
        let mut target = MemoryStorage::new(case.raw.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        drop(
            journal::prepare_resizable_v3_expected(
                &mut target,
                &mut file,
                &case.raw.before,
                &case.raw.expected,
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
                .qualify_retained_recovery(checked, CatalogScope::new(59225), &mut pool, &|| {
                    cancelled
                })
                .is_err()
        );
        assert_eq!((target.writes, file.writes), (0, writes));
    }
    for v2 in [false, true] {
        // NO_CLONE: Old protocol controls own distinct mutable targets; neither
        // can be passed as a checked-V3 semantic recovery owner.
        let mut target = MemoryStorage::new(case.raw.before.clone());
        let mut file = MemoryStorage::new(Vec::new());
        if v2 {
            drop(
                journal::prepare_resizable_expected(
                    &mut target,
                    &mut file,
                    &case.raw.before,
                    &case.raw.expected,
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
                    &case.raw.before,
                    &case.raw.expected,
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
