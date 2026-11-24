//! Actual normal relational plans use the same retained offline target and V3.
use super::*;
use crate::{
    SavedQueryCreationOptions, SavedQueryCreationPlan,
    editing::offline::{
        CompletionKind, plan::MutationIntent, test_support::retained_schema_recovery::cold_case,
    },
    prepare_saved_query_creation,
};
use std::{fs, io::Cursor};
use tablecraft_ace::{InspectError, NativeImage, NativeRecoveryQualificationError};
use tablecraft_io::journal::RecoveryOutcome;
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, parse_query};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    relational_select as raw, select,
};

const SCOPE: CatalogScope = CatalogScope::new(63901);

struct Source {
    before: Vec<u8>,
    expected: Vec<u8>,
    native_id: i32,
    sql: String,
}

fn budget() -> ResourceBudget {
    ResourceBudget::new(512 * 1024 * 1024, 2_000_000, 500_000_000)
}

fn at() -> LegacyDateTime {
    LegacyDateTime::from_ole_days(45000.5).unwrap()
}

fn source(memo: bool) -> Source {
    let source = raw::source(raw::Case::DistinctTables);
    let tables = [
        raw::Table {
            name: "Items",
            alias: Some("l"),
        },
        raw::Table {
            name: "Changes",
            alias: Some("r"),
        },
    ];
    let joins = [raw::Join {
        left: "l",
        right: "r",
        kind: 1,
        condition: "([l].[Id] = [r].[Id])",
    }];
    let literal = memo.then(|| format!("'{}'", "retained text ".repeat(400)));
    let mut projections = vec![
        select::Projection {
            expression: "[l].[Id]",
            alias: Some("LeftId"),
        },
        select::Projection {
            expression: "[r].[Score]",
            alias: Some("RightScore"),
        },
    ];
    if let Some(literal) = &literal {
        projections.push(select::Projection {
            expression: literal,
            alias: Some("Memo"),
        });
    }
    let expected = raw::after(
        &source.before,
        source.native_query_id,
        raw::Request {
            destination: "Created",
            tables: &tables,
            joins: &joins,
            flags: 0,
            top: None,
            parameters: &[],
            projections: &projections,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: at(),
        },
    );
    let memo_projection = literal
        .as_ref()
        .map(|literal| format!(", {literal} AS [Memo]"))
        .unwrap_or_default();
    let sql = format!(
        "SELECT [l].[Id] AS [LeftId], [r].[Score] AS [RightScore]{memo_projection} \
        FROM [Items] AS [l] INNER JOIN [Changes] AS [r] ON [l].[Id] = [r].[Id];"
    );
    Source {
        before: source.before,
        expected,
        native_id: source.native_query_id,
        sql,
    }
}

fn plan(source: &Source) -> RecoverableNativeRelationalSelectQueryCreationPlan {
    let image = NativeImage::capture_retained(
        &mut Cursor::new(&source.before),
        SCOPE,
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let parsed = parse_query(&source.sql, ParseLimits::default()).unwrap();
    let selected = prepare_saved_query_creation(
        image,
        parsed.query(),
        SavedQueryCreationOptions {
            destination: "Created",
            captured_at: at(),
            limits: ParseLimits::default(),
        },
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    let SavedQueryCreationPlan::Relational(plan) = selected else {
        panic!("written joined shape must positively select the relational original");
    };
    assert_eq!(plan.before_bytes(), source.before);
    assert_eq!(plan.after_bytes(), source.expected);
    assert_eq!(plan.native_query_id(), source.native_id);
    plan
}

fn open(path: &Path) -> OfflineWriteSession {
    OfflineWriteSession::open(path, SCOPE, &mut budget(), &|| false).unwrap()
}

#[test]
fn normal_relational_stage_discard_and_commit_keep_real_query_only_facts() {
    let source = source(false);
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("relational.accdb");
    let bundle = directory.path().join("journal");
    fs::write(&path, &source.before).unwrap();
    let staged = open(&path)
        .stage_reviewed_relational_select_query_creation_with_budgets(
            plan(&source),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap();
    assert_eq!(staged.name(), "Created");
    assert_eq!(staged.captured_at(), at());
    assert_eq!(staged.native_query_id(), source.native_id);
    staged.into_session().release().unwrap();
    assert_eq!(fs::read(&path).unwrap(), source.before);
    assert!(!bundle.exists());

    let staged = open(&path)
        .stage_reviewed_relational_select_query_creation_with_budgets(
            plan(&source),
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
    assert!(wire.starts_with(b"TCQC0006"));
    assert!(matches!(
        MutationIntent::decode(&wire, &mut budget(), &|| false),
        Ok(MutationIntent::RelationalSelectQueryCreation(_))
    ));
    let (owner, receipt) = staged.apply(&bundle, &mut budget(), &|| false).unwrap();
    assert_eq!(receipt.kind(), CompletionKind::Applied);
    assert_eq!(receipt.query_change(), Some(QueryChange::Created));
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

#[test]
fn memo_growing_relational_original_replays_pending_committed_and_retired_same_v3() {
    let source = source(true);
    assert!(source.expected.len() > source.before.len());
    for committed in [false, true] {
        for retired in [false, true] {
            let original = plan(&source);
            let wire = original.intent().encode(&mut budget(), &|| false).unwrap();
            cold_case(
                &source.before,
                &source.expected,
                wire,
                committed,
                retired,
                QueryChange::Created,
                |pair, committed, retired| {
                    let (mut target, mut journal) = pair.resizable_storage().unwrap();
                    let prepared = original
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

#[test]
fn second_source_drift_cancellation_and_separate_pools_refuse_before_namespace_creation() {
    let source = source(false);
    for case in 0..4 {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("relational.accdb");
        // NO_CLONE: Keep an independent drifted file image while the retained
        // reviewed original and its complete raw oracle remain unchanged.
        let mut changed = source.before.clone();
        // The independent fixture's second DATA page is the final page. Mutate
        // only that source's bytes, outside either query system role.
        *changed.last_mut().unwrap() ^= 1;
        let actual = if case == 0 { &changed } else { &source.before };
        fs::write(&path, actual).unwrap();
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
        let result = open(&path).stage_reviewed_relational_select_query_creation_with_budgets(
            plan(&source),
            &mut native,
            &mut proof,
            &|| case == 1,
        );
        let Err(failure) = result else {
            panic!("changed/cancelled/exhausted original must refuse");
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
                Cause::RelationalSelectQueryCreationIntent(
                    RelationalSelectQueryCreationIntentError::Proof(
                        NativeRecoveryQualificationError::Inspect(InspectError::Limit(_))
                    )
                )
            )),
            _ => unreachable!(),
        }
        failure.into_session().release().unwrap();
        assert_eq!(fs::read(path).unwrap(), *actual);
        assert!(!directory.path().join("journal").exists());
    }
}
