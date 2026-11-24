//! Real original/replay custody uses the same cold journey as retained TCNI28.
use super::{Cell, Group, Kind, budget, literal, owned};
use crate::{
    EditError, NativeImage, NativeIntentError, NativeRecoveryQualificationError,
    NativeUpdateIntent, RecoverableNativeEditPlan, WriteBlocker,
};
use std::io::Cursor;
use tablecraft_core::values::{Currency, Value};
use tablecraft_io::journal;
use tablecraft_model::CatalogScope;
use tablecraft_testkit::{
    fixtures::access::canonical_retained_add_table::multi_column_updates::{
        self as raw, Assignment, Change,
    },
    support::io::journal::MemoryStorage,
};

fn image(before: &[u8]) -> NativeImage {
    NativeImage::capture_retained(
        &mut Cursor::new(before),
        CatalogScope::new(8198),
        &mut budget(),
        &|| false,
    )
    .unwrap()
}

fn groups(case: usize) -> Vec<Group<'static>> {
    let score = match case {
        0 => vec![],
        1 => vec![Cell {
            row: 0,
            expected: Value::Int32(17),
            value: Value::Int32(18),
        }],
        _ => vec![
            Cell {
                row: 0,
                expected: Value::Int32(17),
                value: Value::Int32(18),
            },
            Cell {
                row: 2,
                expected: Value::Int32(20),
                value: Value::Int32(21),
            },
        ],
    };
    let amount = if case < 2 {
        vec![]
    } else {
        vec![Cell {
            row: 0,
            expected: Value::Currency(Currency::from_scaled(250_000)),
            value: Value::Currency(Currency::from_scaled(170_000)),
        }]
    };
    vec![
        Group {
            name: "Score",
            descriptor: 4,
            kind: Kind::Int32,
            cells: score,
        },
        Group {
            name: "Amount",
            descriptor: 5,
            kind: Kind::Currency,
            cells: amount,
        },
    ]
}

fn expected(source: &raw::Source, case: usize) -> Vec<u8> {
    let changes = match case {
        0 => vec![],
        1 => vec![Change {
            root: 0,
            score: Assignment::Set(Some(18)),
            amount: Assignment::Keep,
        }],
        _ => vec![
            Change {
                root: 0,
                score: Assignment::Set(Some(18)),
                amount: Assignment::Set(Some(170_000)),
            },
            Change {
                root: 2,
                score: Assignment::Set(Some(21)),
                amount: Assignment::Keep,
            },
        ],
    };
    raw::after(source, &changes)
}

fn plan(source: &raw::Source, groups: &[Group<'_>]) -> RecoverableNativeEditPlan {
    let plan = image(&source.before)
        .plan_recoverable_retained_multi_column_updates(
            "Table1",
            owned(groups),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    plan.requalify(image(&source.before), &mut budget(), &|| false)
        .unwrap()
}

#[test]
fn mixed_empty_singleton_and_varying_groups_rebuild_in_pending_mixed_committed_and_settled_states()
{
    let source = raw::source();
    for case in 0..3 {
        let groups = groups(case);
        let expected = expected(&source, case);
        let bytes = literal(&source.before, "Table1", &groups);
        let current = plan(&source, &groups);
        assert_eq!(current.before_bytes(), source.before);
        assert_eq!(current.after_bytes(), expected);
        assert_eq!(current.changed_rows(), [0, 1, 2][case]);
        assert_eq!(
            current.intent().encode(&mut budget(), &|| false).unwrap(),
            bytes
        );
        super::super::cold_update_tests::run(&source.before, &expected, &bytes, || {
            plan(&source, &groups)
        });
    }
}

#[derive(Clone, Copy)]
enum Refusal {
    Descriptor,
    Expected,
    Before,
    After,
}

fn refuse(source: &raw::Source, original: &[u8], after: &[u8], expected: Refusal) {
    let mut target = MemoryStorage::new(source.before.to_vec());
    let mut journal_file = MemoryStorage::new(Vec::new());
    drop(
        journal::prepare_resizable_v3_expected(
            &mut target,
            &mut journal_file,
            &source.before,
            after,
            &mut budget(),
            &|| false,
        )
        .unwrap(),
    );
    let journal_before = journal_file.bytes.get_ref().to_vec();
    let writes = journal_file.writes;
    let checked = journal::inspect_v3(&mut journal_file, &mut budget(), &|| false).unwrap();
    let original = NativeUpdateIntent::decode(original, &mut budget(), &|| false).unwrap();
    let Err(error) = original.qualify_retained_recovery(
        checked,
        CatalogScope::new(8199),
        &mut budget(),
        &|| false,
    ) else {
        panic!("altered original or effect must not grant recovery authority");
    };
    assert!(matches!(
        (expected, error),
        (
            Refusal::Descriptor,
            NativeRecoveryQualificationError::Edit(EditError::Unsupported(WriteBlocker::Column))
        ) | (
            Refusal::Expected,
            NativeRecoveryQualificationError::Edit(EditError::Conflict)
        ) | (
            Refusal::Before,
            NativeRecoveryQualificationError::Intent(NativeIntentError::BeforeMismatch)
        ) | (
            Refusal::After,
            NativeRecoveryQualificationError::Edit(EditError::Preservation)
        )
    ));
    assert_eq!((target.writes, journal_file.writes), (0, writes));
    assert_eq!(target.bytes.get_ref(), &source.before);
    assert_eq!(journal_file.bytes.get_ref(), &journal_before);
}

#[test]
fn wrong_group_descriptor_expected_value_binding_and_protected_after_grant_no_effects() {
    let source = raw::source();
    let expected = expected(&source, 2);
    let mut wrong = groups(2);
    wrong[1].descriptor = 4;
    wrong[1].kind = Kind::Int32;
    wrong[1].cells = vec![Cell {
        row: 0,
        expected: Value::Int32(25),
        value: Value::Int32(17),
    }];
    refuse(
        &source,
        &literal(&source.before, "Table1", &wrong),
        &expected,
        Refusal::Descriptor,
    );
    let mut wrong = groups(2);
    wrong[1].cells[0].expected = Value::Currency(Currency::from_scaled(250_001));
    refuse(
        &source,
        &literal(&source.before, "Table1", &wrong),
        &expected,
        Refusal::Expected,
    );
    let mut wrong = literal(&source.before, "Table1", &groups(2));
    wrong[24] ^= 1;
    refuse(&source, &wrong, &expected, Refusal::Before);
    let original = literal(&source.before, "Table1", &groups(2));
    let mut protected = expected.clone();
    *protected.last_mut().unwrap() ^= 1;
    refuse(&source, &original, &protected, Refusal::After);
    let wrong_effect = raw::after(
        &source,
        &[
            Change {
                root: 0,
                score: Assignment::Set(Some(19)),
                amount: Assignment::Set(Some(170_000)),
            },
            Change {
                root: 2,
                score: Assignment::Set(Some(21)),
                amount: Assignment::Keep,
            },
        ],
    );
    refuse(&source, &original, &wrong_effect, Refusal::After);
}
