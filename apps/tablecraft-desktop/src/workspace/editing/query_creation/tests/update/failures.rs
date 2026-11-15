//! Source drift retains the actual UPDATE save actor and authored owner.
use super::{AUTHORED, source, unchanged_file};
use crate::workspace::{
    editing::query_creation::tests::{
        failures::{begin_review, report, review},
        name, opened_source, saved, scratch, sql,
    },
    test_support::finish_save,
};
use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use std::time::{Duration, Instant};
use tablecraft_runtime::{QueryCreatedBodyKind, SaveFailureKind, SaveOutcome};
use tablecraft_testkit::fixtures::access::saved_queries::creation::local_select::Case;

#[test]
fn actual_update_review_then_source_drift_keeps_failure_custody_and_never_publishes() {
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, true));
    saved(&mut harness, "Saved");
    let parked = harness.state().state.active_object().unwrap();
    scratch(&mut harness);
    sql(&mut harness, AUTHORED);
    let tab = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    begin_review(&mut harness);
    let (generation, review, capability) = review(&harness);
    assert_eq!(review.body_kind, QueryCreatedBodyKind::Update);
    assert_eq!(review.native_id, source.native_query_id);
    assert_eq!(
        capability.reopen_witness().body_kind(),
        QueryCreatedBodyKind::Update
    );
    assert_eq!(
        capability.reopen_witness().native_query_id(),
        source.native_query_id
    );
    let mut changed = source.before;
    *changed.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &changed).unwrap();
    harness
        .state_mut()
        .start_reviewed_query_creation(generation, review, capability);
    let report = finish_save(&mut harness);
    let SaveOutcome::Failed(failure) = report.outcome else {
        panic!("actual exclusive UPDATE source drift must fail: {report:?}");
    };
    assert_eq!(failure.kind, SaveFailureKind::SourceChanged);
    assert!(failure.can_release);
    assert!(!failure.can_recover);
    assert!(harness.state().editing.has_save());
    harness.state_mut().activate_object(parked);
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&tab));
    assert_eq!(harness.state().state.sql, AUTHORED);
    assert!(!harness.state().state.query_action_dialog_open());
    assert!(!harness.state().state.parameter_prompt_open());
    assert_eq!(clock.calls(), 1);
    unchanged_file(&path, &changed);

    let release = harness.state().state.localizer.text("editing-release");
    harness
        .get_by_role_and_label(Role::Button, &release)
        .click_accesskit();
    harness.run_steps(1);
    assert!(matches!(
        finish_save(&mut harness).outcome,
        SaveOutcome::Released { .. }
    ));
    let close = harness.state().state.localizer.text("backstage-close");
    harness
        .get_by_role_and_label(Role::Button, &close)
        .click_accesskit();
    harness.run_steps(2);
    assert!(!harness.state().editing.has_save());
    assert_eq!(harness.state().state.sql, AUTHORED);
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&tab));
    assert!(
        !harness
            .state()
            .state
            .database
            .as_ref()
            .unwrap()
            .queries
            .iter()
            .any(|query| query.name == "Created")
    );
    assert_eq!(clock.calls(), 1);
    unchanged_file(&path, &changed);
}

#[test]
fn stale_name_action_cannot_save_newer_update_authoring_text() {
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, true));
    scratch(&mut harness);
    sql(&mut harness, AUTHORED);
    name(&mut harness, false);
    let Some(tablecraft_ui::Action::ReviewQueryCreation { request }) =
        harness.state_mut().state.submit_query_creation_name()
    else {
        panic!("actual dialog must issue its scoped request");
    };
    // Present the actual post-dialog editor before focusing it; the old modal
    // AccessKit tree does not represent the newly active field yet.
    harness.run_steps(2);
    let newer = "UPDATE [Items] SET [Items].[Id] = 88;";
    sql(&mut harness, newer);
    assert_eq!(harness.state().state.sql, newer);
    assert!(
        !harness
            .state()
            .state
            .query_creation_request_current(&request)
    );
    let generation = harness.state().generation;
    harness.state_mut().save_query_creation(request);
    assert_eq!(harness.state().generation, generation);
    assert!(!harness.state().editing.has_save());
    assert!(!harness.state().state.busy);
    assert_eq!(harness.state().state.sql, newer);
    assert_eq!(clock.calls(), 0);
    unchanged_file(&path, &source.before);
}

#[test]
fn acknowledged_update_with_foreign_after_keeps_draft_until_real_read_retry() {
    let (_directory, path, source, clock, mut harness) =
        opened_source(source(Case::Ordinary, true));
    scratch(&mut harness);
    sql(&mut harness, AUTHORED);
    let tab = harness.state().state.active_object().unwrap();
    name(&mut harness, false);
    begin_review(&mut harness);
    let (generation, reviewed, capability) = review(&harness);
    assert_eq!(
        capability.reopen_witness().native_query_id(),
        source.native_query_id
    );
    assert_eq!(
        capability.reopen_witness().body_kind(),
        QueryCreatedBodyKind::Update
    );
    harness
        .state_mut()
        .start_reviewed_query_creation(generation, reviewed, capability);
    let completed = report(&harness);
    assert!(
        completed
            .outcome
            .query_creation_reopen_facts()
            .unwrap()
            .replacement
    );
    assert!(std::fs::read(&path).unwrap() == source.expected);
    // NO_CLONE: The simulated external writer owns a mutated image while the
    // independent full AFTER remains available for explicit restoration.
    let mut foreign = source.expected.clone();
    *foreign.last_mut().unwrap() ^= 1;
    std::fs::write(&path, &foreign).unwrap();
    harness.state_mut().poll_saves();
    let (identity, _) = harness.state().state.query_creation_save_status().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while harness
        .state()
        .state
        .query_creation_reopen_error(identity)
        .is_none()
    {
        assert!(
            Instant::now() < deadline,
            "UPDATE guarded reopen must refuse foreign AFTER"
        );
        harness.run_steps(1);
        std::thread::yield_now();
    }
    assert!(harness.state().editing.has_save());
    assert!(harness.state().editing.save.is_none());
    assert_eq!(harness.state().state.active_object().as_ref(), Some(&tab));
    assert_eq!(harness.state().state.sql, AUTHORED);
    assert!(
        !harness
            .state()
            .state
            .database
            .as_ref()
            .unwrap()
            .queries
            .iter()
            .any(|query| query.name == "Created")
    );
    assert_eq!(clock.calls(), 1);
    unchanged_file(&path, &foreign);

    // The test explicitly restores disk bytes. Retry is only the existing
    // guarded read witness; it cannot replay or resample the native save.
    std::fs::write(&path, &source.expected).unwrap();
    let retry = harness
        .state()
        .state
        .localizer
        .text("saved-query-save-retry-reopen");
    harness
        .get_by_role_and_label(Role::Button, &retry)
        .click_accesskit();
    harness.run_steps(1);
    crate::workspace::test_support::finish_schema_save(&mut harness);
    let created = super::assert_inert(&mut harness, AUTHORED);
    assert_eq!(created.id, tab.id);
    assert_eq!(clock.calls(), 1);
    unchanged_file(&path, &source.expected);
}
