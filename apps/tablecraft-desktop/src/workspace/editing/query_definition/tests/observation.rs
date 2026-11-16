//! Actual normal SELECT saves need a new observation without rewriting authored SQL.
use super::{raw_save_report, start_reviewed_save};
use crate::workspace::{
    Desktop, PendingOperation, opening,
    test_support::{finish_reads, finish_schema_save, query_clock},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::{Response, SaveOutcome, journal_path};
use tablecraft_testkit::{
    fixtures::access::saved_queries::creation::{local_select::Case, replacement as raw, select},
    support::expressions::clock::CountingClock,
};
use tablecraft_ui::{
    Database, ObjectKind, ObjectTarget, SavedQuery, SavedQuerySqlEligibility, Table,
};

const FIRST: &str = " select [Id]+2 as [After] from [Items];\n";
const SECOND: &str = " SELECT [Id]+3 AS [Again] FROM [Items];\n";

fn request<'a>(columns: &'a [select::Projection<'a>]) -> select::Request<'a> {
    select::Request {
        destination: "Target",
        table: "Items",
        source_alias: None,
        flags: 0,
        top: None,
        parameters: &[],
        projections: columns,
        selection: None,
        group_by: &[],
        having: None,
        order_by: &[],
        captured_at: LegacyDateTime::from_ole_days(-2.5).unwrap(),
    }
}

fn opened() -> (
    tempfile::TempDir,
    PathBuf,
    raw::Source,
    Arc<CountingClock>,
    Harness<'static, Desktop>,
) {
    let previous = [select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let changed = [select::Projection {
        expression: "([Id] + 2)",
        alias: Some("After"),
    }];
    let source = raw::source(
        Case::Ordinary,
        request(&previous),
        request(&changed),
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let (directory, path, clock, mut harness) = query_clock::opened(&source.before, reading);
    let database = harness.state().state.database.as_ref().unwrap();
    let selected = database
        .queries
        .iter()
        .find(|query| query.name == "Target")
        .unwrap();
    let target = ObjectTarget {
        document_revision: database.document_revision,
        kind: ObjectKind::SavedQuery {
            object_id: selected.object_id,
            name: selected.name.clone(),
        },
    };
    harness.state_mut().open_object(target);
    finish_reads(&mut harness);
    assert_eq!(clock.calls(), 0);
    assert!(harness.state().state.can_edit_saved_query_sql());
    assert!(
        !harness
            .state()
            .state
            .saved_query_sql_needs_created_eligibility_inspection()
    );
    (directory, path, source, clock, harness)
}

fn edit(harness: &mut Harness<'_, Desktop>, sql: &str) {
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "SQL query")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(sql.into()));
    harness.run_steps(2);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, sql);
    assert!(harness.state().state.saved_query_sql_dirty());
}

fn response(harness: &Harness<'_, Desktop>) -> (u64, Response) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        assert!(
            Instant::now() < deadline,
            "actual native response timed out"
        );
        if let Some((generation, result)) = harness.state().worker.poll() {
            return (generation, result.unwrap());
        }
        std::thread::yield_now();
    }
}

fn equal_image(actual: &[u8], expected: &[u8]) {
    assert_eq!(actual.len(), expected.len(), "complete image length");
    let first = actual
        .iter()
        .zip(expected)
        .position(|(left, right)| left != right);
    assert!(first.is_none(), "first differing image byte: {first:?}");
}

#[test]
fn ordinary_select_replacement_inspection_and_second_save_keep_exact_authored_epochs() {
    let (_directory, path, source, clock, mut harness) = opened();
    let original_tab = harness.state().state.active_object().unwrap();
    edit(&mut harness, FIRST);
    let submitted_epoch = harness.state().state.saved_query_sql().unwrap().2;
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(1);
    finish_schema_save(&mut harness);
    assert_eq!(clock.calls(), 1);
    equal_image(&std::fs::read(&path).unwrap(), &source.expected);
    let fresh = harness.state().state.active_object().unwrap();
    assert_eq!(fresh.id, original_tab.id);
    assert!(fresh.target.document_revision > original_tab.target.document_revision);
    assert!(!harness.state().state.can_activate_object(&original_tab));
    let (original, proposed, epoch, eligibility) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(
        (original, proposed, epoch),
        (FIRST, FIRST, submitted_epoch + 1)
    );
    assert_eq!(
        eligibility,
        SavedQuerySqlEligibility::QualifiedExpressionSelect
    );
    assert!(
        !harness
            .state()
            .state
            .saved_query_sql_needs_created_eligibility_inspection()
    );

    // Actual metadata inspection must compare its separate canonical observation,
    // not reinterpret the accepted authored baseline as a new external edit.
    harness
        .get_by_role_and_label(Role::Button, "Inspect again")
        .click_accesskit();
    harness.run_steps(1);
    finish_reads(&mut harness);
    let target = harness
        .state()
        .state
        .selected_saved_target()
        .unwrap()
        .clone();
    harness.state_mut().inspect_saved_query_sql(target);
    finish_reads(&mut harness);
    let (original, proposed, epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(
        (original, proposed, epoch),
        (FIRST, FIRST, submitted_epoch + 1)
    );

    let next = [select::Projection {
        expression: "([Id] + 3)",
        alias: Some("Again"),
    }];
    let expected = raw::after(
        &source.expected,
        source.native_query_id,
        request(&next),
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    edit(&mut harness, SECOND);
    let second_epoch = harness.state().state.saved_query_sql().unwrap().2;
    harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
    harness.run_steps(1);
    finish_schema_save(&mut harness);
    equal_image(&std::fs::read(&path).unwrap(), &expected);
    let (original, proposed, epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(
        (original, proposed, epoch),
        (SECOND, SECOND, second_epoch + 1)
    );
    assert_eq!(clock.calls(), 2);
    assert_eq!(
        harness.state().state.active_object().unwrap().id,
        original_tab.id
    );
    assert!(!harness.state().editing.has_save());
    assert!(!journal_path(&path).exists());
}

#[test]
fn cancelled_first_post_save_observation_keeps_unavailable_authored_owner_until_real_retry() {
    let (_directory, path, source, clock, mut harness) = opened();
    edit(&mut harness, FIRST);
    let submitted_epoch = harness.state().state.saved_query_sql().unwrap().2;
    let request = harness
        .state()
        .state
        .saved_query_sql_review_request()
        .unwrap();
    harness.state_mut().save_query_definition(request);
    start_reviewed_save(&mut harness);
    let report = raw_save_report(&harness);
    harness.state_mut().poll_saves();
    assert!(harness.state().editing.save.is_none());
    let (generation, opened) = response(&harness);
    assert_eq!(generation, harness.state().generation);
    let PendingOperation::QueryDefinitionReopen { request_id } = harness.state().pending else {
        panic!("expected actual query-only guarded reopen");
    };
    let Response::Opened {
        document_revision,
        source_path,
        table_creation_available,
        table_design_available,
        title,
        format,
        tables,
        queries,
    } = opened
    else {
        panic!("expected the actual full-witness Opened response");
    };
    let database = Database {
        document_revision,
        title: opening::document_title(&source_path, &title, &format),
        title_path: Some(source_path.to_string_lossy().into_owned()),
        format,
        queries: queries
            .into_iter()
            .map(|query| SavedQuery {
                object_id: query.object_id,
                name: query.name,
                system: query.system,
            })
            .collect(),
        tables: tables
            .into_iter()
            .map(|table| Table {
                name: table.name,
                local: table.local,
                system: table.system,
                storage: table.storage,
            })
            .collect(),
    };
    // Publish only the genuine guarded response at the existing Desktop owner.
    harness.state_mut().finish_query_definition_reopen(
        request_id,
        database,
        table_creation_available,
        table_design_available,
    );
    assert!(!harness.state().editing.has_save());
    assert!(
        harness
            .state()
            .state
            .saved_query_sql_needs_created_eligibility_inspection()
    );
    assert_eq!(
        harness.state().state.saved_query_sql_eligibility(),
        Some(SavedQuerySqlEligibility::Unavailable)
    );
    equal_image(&std::fs::read(&path).unwrap(), &source.expected);
    let (generation, inspected) = response(&harness);
    let Response::SavedQuery { target, parameters } = inspected else {
        panic!("expected actual saved-query parameter metadata");
    };

    // Hold a genuine completed metadata reply before publication, then cancel
    // its still-issued UI owner. This makes cancellation deterministic without
    // fabricating an actor error or racing the immutable native snapshot.
    harness.state_mut().state.busy = false;
    harness
        .state_mut()
        .publish_saved_query(generation, target, parameters);
    assert!(matches!(
        harness.state().pending,
        PendingOperation::SavedSqlInspection { .. }
    ));
    let (sql_generation, reply) = response(&harness);
    let Response::QuerySqlDraft { draft } = reply else {
        panic!("expected actual native SQL observation");
    };
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click_accesskit();
    harness.run_steps(1);
    assert!(!harness.state().state.busy);
    assert!(harness.state().state.saved_query_sql_error().is_some());
    assert!(!harness.state().state.saved_query_sql_pending());
    assert!(
        harness
            .state()
            .state
            .saved_query_sql_needs_created_eligibility_inspection()
    );
    assert_eq!(
        harness.state().state.saved_query_sql_eligibility(),
        Some(SavedQuerySqlEligibility::Unavailable)
    );
    assert!(!harness.state().state.can_edit_saved_query_sql());
    let (original, proposed, epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(
        (original, proposed, epoch),
        (FIRST, FIRST, submitted_epoch + 1)
    );
    assert_eq!(clock.calls(), 1);
    assert!(!harness.state().editing.has_save());
    assert!(!journal_path(&path).exists());
    equal_image(&std::fs::read(&path).unwrap(), &source.expected);

    // Even the retained genuine late reply cannot publish after cancellation.
    harness
        .state_mut()
        .publish_saved_query_sql(sql_generation, draft);
    assert!(harness.state().state.saved_query_sql_error().is_some());
    assert!(
        harness
            .state()
            .state
            .saved_query_sql_needs_created_eligibility_inspection()
    );

    // An actual metadata retry cannot replay the accepted Save or sample
    // another clock. Authored bytes and epoch survive both attempts.
    let target = harness
        .state()
        .state
        .selected_saved_target()
        .unwrap()
        .clone();
    harness.state_mut().inspect_saved_query_sql(target);
    finish_reads(&mut harness);
    assert!(harness.state().state.saved_query_sql_error().is_none());
    assert!(harness.state().state.can_edit_saved_query_sql());
    let (original, proposed, epoch, _) = harness.state().state.saved_query_sql().unwrap();
    assert_eq!(
        (original, proposed, epoch),
        (FIRST, FIRST, submitted_epoch + 1)
    );
    assert_eq!(clock.calls(), 1);
    equal_image(&std::fs::read(path).unwrap(), &source.expected);
    assert!(matches!(report.outcome, SaveOutcome::Saved { .. }));
}
