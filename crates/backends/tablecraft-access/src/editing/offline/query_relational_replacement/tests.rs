//! Actual normal all-body plans retain the same offline source and query-only V3.
use super::*;
use crate::{
    editing::offline::{
        CompletionKind, plan::MutationIntent, test_support::retained_schema_recovery::cold_case,
    },
    inspect_saved_query_relational_replacement_source, prepare_saved_query_relational_replacement,
};
use std::{fs, io::Cursor};
use tablecraft_ace::{InspectError, NativeImage, NativeRecoveryQualificationError};
use tablecraft_io::journal::RecoveryOutcome;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    self as creation, delete,
    local_select::Case,
    relational_select as relations,
    replacement::{self, bystanders, definition as raw},
    select, update,
};

const SCOPE: CatalogScope = CatalogScope::new(63907);
const ORIGINAL: &str = "SELECT [l].[Id] AS [Key], [r].[Score] AS [Amount] FROM [Items] AS [l] INNER JOIN [Changes] AS [r] ON [l].[Id] = [r].[Id]";
const FIELDS: &[select::Projection<'_>] = &[
    select::Projection {
        expression: "[l].[Id]",
        alias: Some("Key"),
    },
    select::Projection {
        expression: "[r].[Score]",
        alias: Some("Amount"),
    },
];
const TABLES: &[relations::Table<'_>] = &[
    relations::Table {
        name: "Items",
        alias: Some("l"),
    },
    relations::Table {
        name: "Changes",
        alias: Some("r"),
    },
];
const JOINS: &[relations::Join<'_>] = &[relations::Join {
    left: "l",
    right: "r",
    kind: 1,
    condition: "([l].[Id] = [r].[Id])",
}];

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn date(days: f64) -> LegacyDateTime {
    LegacyDateTime::from_ole_days(days).unwrap()
}

fn at() -> LegacyDateTime {
    date(45000.5)
}

fn image(bytes: &[u8]) -> NativeImage {
    NativeImage::capture_retained(&mut Cursor::new(bytes), SCOPE, &mut budget(), &|| false).unwrap()
}

fn relation(selection: Option<&str>) -> relations::Request<'_> {
    relations::Request {
        destination: "Target",
        tables: TABLES,
        joins: JOINS,
        flags: 0,
        top: None,
        parameters: &[],
        projections: FIELDS,
        selection,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: date(-2.5),
    }
}

fn fixture(kind: usize, memo: Option<&str>) -> (replacement::Source, String) {
    let base = relations::source(relations::Case::DistinctTables);
    let before = relations::after(&base.before, base.native_query_id, relation(None));
    let columns = [select::Projection {
        expression: "88",
        alias: Some("After"),
    }];
    let assignments = [update::Assignment {
        target: "[Score]",
        expression: "88",
    }];
    let condition = memo.map_or_else(
        || "([l].[Id] >= 2)".to_owned(),
        |literal| format!("(Len('{literal}') > 0)"),
    );
    let body = match kind {
        0 => raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: at(),
        },
        1 => raw::Body::Select(select::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &columns,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: at(),
        }),
        2 => raw::Body::Update(update::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: &assignments,
            selection: None,
            captured_at: at(),
        }),
        3 => raw::Body::Delete(delete::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: None,
            distinct_row: false,
            selection: Some("([Id] >= 2)"),
            captured_at: at(),
        }),
        4 => raw::Body::RelationalSelect(relation(Some(&condition))),
        _ => unreachable!(),
    };
    let expected = raw::after(&before, base.native_query_id, body, at());
    let sql = match kind {
        0 => "SELECT -17 AS [Answer]".to_owned(),
        1 => "SELECT 88 AS [After] FROM [Items]".to_owned(),
        2 => "UPDATE [Items] SET [Score] = 88".to_owned(),
        3 => "DELETE FROM [Items] WHERE [Id] >= 2".to_owned(),
        4 => format!("{ORIGINAL} WHERE {condition}"),
        _ => unreachable!(),
    };
    (
        replacement::Source {
            before,
            expected,
            native_query_id: base.native_query_id,
        },
        sql,
    )
}

fn plan(
    source: &replacement::Source,
    original: &str,
    proposed: &str,
) -> RecoverableNativeQueryRelationalReplacementPlan {
    let original = parse_query(original, ParseLimits::default()).unwrap();
    let proposed = parse_query(proposed, ParseLimits::default()).unwrap();
    let observed = image(&source.before);
    assert_eq!(
        inspect_saved_query_relational_replacement_source(
            &observed,
            "Target",
            original.query(),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap(),
        source.native_query_id
    );
    let plan = prepare_saved_query_relational_replacement(
        observed,
        "Target",
        &original,
        &proposed,
        at(),
        ParseLimits::default(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    assert_eq!(plan.before_bytes(), source.before);
    assert_eq!(plan.after_bytes(), source.expected);
    assert_eq!(plan.native_query_id(), source.native_query_id);
    plan
}

fn open(path: &Path) -> OfflineWriteSession {
    OfflineWriteSession::open(path, SCOPE, &mut budget(), &|| false).unwrap()
}

#[test]
fn joined_selected_normal_stages_all_families_discard_then_commit_query_only_receipts() {
    for kind in 0..5 {
        let (source, proposed) = fixture(kind, None);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("replacement.accdb");
        let bundle = directory.path().join("journal");
        fs::write(&path, &source.before).unwrap();
        let staged = open(&path)
            .stage_reviewed_query_relational_replacement_with_budgets(
                plan(&source, ORIGINAL, &proposed),
                &mut budget(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        assert_eq!(staged.name(), "Target");
        assert_eq!(staged.native_query_id(), source.native_query_id);
        assert_eq!(staged.captured_update(), at());
        staged.into_session().release().unwrap();
        assert_eq!(fs::read(&path).unwrap(), source.before);
        assert!(!bundle.exists());

        let staged = open(&path)
            .stage_reviewed_query_relational_replacement_with_budgets(
                plan(&source, ORIGINAL, &proposed),
                &mut budget(),
                &mut budget(),
                &|| false,
            )
            .unwrap();
        let wire = staged
            .plan
            .intent()
            .encode(&mut budget(), &|| false)
            .unwrap();
        assert!(wire.starts_with(b"TCQR0004"));
        assert!(matches!(
            MutationIntent::decode(&wire, &mut budget(), &|| false),
            Ok(MutationIntent::QueryRelationalReplacement(_))
        ));
        let (owner, receipt) = staged.apply(&bundle, &mut budget(), &|| false).unwrap();
        assert_eq!(receipt.kind(), CompletionKind::Applied);
        assert_eq!(receipt.query_change(), Some(QueryChange::ExpressionSaved));
        assert_eq!(
            (
                receipt.matched_rows(),
                receipt.changed_rows(),
                receipt.schema_change()
            ),
            (None, None, None)
        );
        assert_eq!(receipt.outcome(), Some(RecoveryOutcome::Committed));
        owner.release().unwrap();
        assert_eq!(fs::read(&path).unwrap(), source.expected);
        assert!(!bundle.exists());
    }
}

#[test]
fn source_free_single_source_missing_storage_and_known_bystanders_retain_normal_qualification() {
    let original = creation::source("Target", "Before", 42, date(-2.5));
    let next = raw::Body::Constant {
        destination: "Target",
        alias: "Answer",
        value: -17,
        captured_at: at(),
    };
    let source = replacement::Source {
        expected: raw::after(&original.expected, original.native_query_id, next, at()),
        before: original.expected,
        native_query_id: original.native_query_id,
    };
    plan(&source, "SELECT 42 AS [Before]", "SELECT -17 AS [Answer]");
    let columns = [select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    for case in [Case::Ordinary, Case::MissingStorage] {
        let source = raw::source(
            case,
            raw::Body::Select(select::Request {
                destination: "Target",
                table: "Items",
                source_alias: None,
                flags: 0,
                top: None,
                parameters: &[],
                projections: &columns,
                selection: None,
                group_by: &[],
                having: None,
                order_by: &[],
                captured_at: date(-2.5),
            }),
            next,
            at(),
        );
        plan(
            &source,
            "SELECT [Id] AS [Before] FROM [Items]",
            "SELECT -17 AS [Answer]",
        );
    }
    let (mut source, proposed) = fixture(4, None);
    source.before = bystanders::known_cohort(
        &source.before,
        source.native_query_id + 1,
        "opaque preserved expression",
    );
    source.expected = raw::after(
        &source.before,
        source.native_query_id,
        raw::Body::RelationalSelect(relation(Some("([l].[Id] >= 2)"))),
        at(),
    );
    plan(&source, ORIGINAL, &proposed);
}

#[test]
fn memo_and_source_free_body_cold_pending_committed_and_retired_use_the_same_v3() {
    let literal = "retained text ".repeat(400);
    let (grown, sql) = fixture(4, Some(&literal));
    assert!(grown.expected.len() > grown.before.len());
    let shrink = replacement::Source {
        expected: raw::after(
            &grown.expected,
            grown.native_query_id,
            raw::Body::Constant {
                destination: "Target",
                alias: "Answer",
                value: -17,
                captured_at: at(),
            },
            at(),
        ),
        before: grown.expected.clone(),
        native_query_id: grown.native_query_id,
    };
    for (source, original, proposed) in [
        (&grown, ORIGINAL, sql.as_str()),
        (&shrink, sql.as_str(), "SELECT -17 AS [Answer]"),
    ] {
        for committed in [false, true] {
            for retired in [false, true] {
                let original_plan = plan(source, original, proposed);
                let wire = original_plan
                    .intent()
                    .encode(&mut budget(), &|| false)
                    .unwrap();
                cold_case(
                    &source.before,
                    &source.expected,
                    wire,
                    committed,
                    retired,
                    QueryChange::ExpressionSaved,
                    |pair, committed, retired| {
                        let (mut target, mut journal) = pair.resizable_storage().unwrap();
                        let prepared = original_plan
                            .prepare_retained(&mut target, &mut journal, &mut budget(), &|| false)
                            .unwrap();
                        if committed {
                            prepared.commit(&mut budget(), &|| false).unwrap();
                        } else if retired {
                            prepared.rollback(&mut budget(), &|| false).unwrap();
                        }
                    },
                );
            }
        }
    }
}

#[test]
fn stale_source_cancel_and_independent_pools_retain_the_same_session_without_a_namespace() {
    let (source, proposed) = fixture(4, None);
    for case in 0..4 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("replacement.accdb");
        let mut actual = source.before.clone();
        if case == 0 {
            *actual.last_mut().unwrap() ^= 1;
        }
        fs::write(&path, &actual).unwrap();
        let mut native = if case == 2 {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let mut proof = if case == 3 {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let result = open(&path).stage_reviewed_query_relational_replacement_with_budgets(
            plan(&source, ORIGINAL, &proposed),
            &mut native,
            &mut proof,
            &|| case == 1,
        );
        let Err(failure) = result else {
            panic!("changed/cancelled/exhausted review must refuse");
        };
        match case {
            0 => assert!(matches!(failure.cause(), Cause::SourceChanged)),
            1 => assert!(matches!(
                failure.cause(),
                Cause::Native(InspectError::Cancelled)
            )),
            2 => assert!(matches!(
                failure.cause(),
                Cause::Native(InspectError::Limit(_))
            )),
            3 => assert!(matches!(
                failure.cause(),
                Cause::QueryRelationalReplacementIntent(
                    QueryRelationalReplacementIntentError::Proof(
                        NativeRecoveryQualificationError::Inspect(InspectError::Limit(_))
                    )
                )
            )),
            _ => unreachable!(),
        }
        failure.into_session().release().unwrap();
        assert_eq!(fs::read(&path).unwrap(), actual);
        assert!(!directory.path().join("journal").exists());
    }
}
