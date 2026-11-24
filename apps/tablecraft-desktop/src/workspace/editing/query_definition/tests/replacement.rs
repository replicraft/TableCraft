//! Real same-ID Save changes definition family; Save itself never changes rows.
mod body;
mod relational;
use crate::workspace::{
    Desktop,
    test_support::{finish_reads, finish_schema_save, query_clock},
};
use egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::Queryable};
use std::{fs, path::Path};
use tablecraft_core::values::{ExtendedDateTime, LegacyDateTime};
use tablecraft_expressions::functions::dates::clock::ClockReading;
use tablecraft_runtime::{SavedQueryBodyKind, journal_path};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    local_select::Case, replacement::definition as replacement, select, update,
};
use tablecraft_ui::{ObjectKind, ObjectTarget, SavedQuerySqlEligibility};

const READ: &str = " select [Id]+2 as [After] from [Items];\n";
const UPDATE: &str = " update [Items] set [Items].[Id] = 77; -- authored\n";
const PROJECTIONS: &[select::Projection<'_>] = &[select::Projection {
    expression: "([Id] + 2)",
    alias: Some("After"),
}];
const ASSIGNMENTS: &[update::Assignment<'_>] = &[update::Assignment {
    target: "[Items].[Id]",
    expression: "77",
}];

fn body<'a>(update_body: bool) -> replacement::Body<'a> {
    let captured_at = LegacyDateTime::from_ole_days(-2.5).unwrap();
    if update_body {
        replacement::Body::Update(update::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: ASSIGNMENTS,
            selection: None,
            captured_at,
        })
    } else {
        replacement::Body::Select(select::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &[],
            projections: PROJECTIONS,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at,
        })
    }
}

fn image(path: &Path, expected: &[u8]) {
    let actual = fs::read(path).unwrap();
    assert_eq!(actual.len(), expected.len(), "complete image length");
    let first = actual.iter().zip(expected).position(|(a, b)| a != b);
    assert!(first.is_none(), "first differing full-image byte {first:?}");
}

fn edit(harness: &mut Harness<'_, Desktop>, text: &str) {
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "SQL query")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(text.into()));
    harness.run_steps(2);
    assert_eq!(harness.state().state.saved_query_sql().unwrap().1, text);
}

fn journey(old_update: bool, new_update: bool) {
    // Different old syntax makes UPDATE→UPDATE a genuine changed definition.
    let old_assignments = [update::Assignment {
        target: "[Items].[Id]",
        expression: "2",
    }];
    let old_projections = [select::Projection {
        expression: "[Id]",
        alias: Some("Before"),
    }];
    let previous = if old_update {
        let replacement::Body::Update(mut request) = body(true) else {
            unreachable!()
        };
        request.assignments = &old_assignments;
        replacement::Body::Update(request)
    } else {
        let replacement::Body::Select(mut request) = body(false) else {
            unreachable!()
        };
        request.projections = &old_projections;
        replacement::Body::Select(request)
    };
    let source = replacement::source(
        Case::Ordinary,
        previous,
        body(new_update),
        LegacyDateTime::from_ole_days(45000.5).unwrap(),
    );
    save_journey(
        &source.before,
        &source.expected,
        if new_update { UPDATE } else { READ },
        new_update,
        None,
    );
}

fn save_journey(
    before: &[u8],
    expected: &[u8],
    authored: &str,
    action_body: bool,
    witnessed_body: Option<(i32, SavedQueryBodyKind)>,
) {
    let reading =
        ClockReading::new(ExtendedDateTime::new(2023, 3, 15, 12, 0, 0, 0).unwrap()).unwrap();
    let (_directory, path, clock, mut harness) = query_clock::opened(before, reading);
    let revision = harness
        .state()
        .state
        .database
        .as_ref()
        .unwrap()
        .document_revision;
    // Keep a genuine independent dirty SQL owner while the selected QueryDef
    // publishes its accepted native metadata and document revision.
    harness.state_mut().open_object(ObjectTarget {
        document_revision: revision,
        kind: ObjectKind::Sql,
    });
    harness.run_steps(2);
    harness
        .get_by_role_and_label(Role::MultilineTextInput, "SQL query")
        .focus();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.event(Event::Paste(
        " select 99 as [Parked]; -- keep this dirty\n".into(),
    ));
    harness.run_steps(2);
    let query = harness
        .state()
        .state
        .database
        .as_ref()
        .unwrap()
        .queries
        .iter()
        .find(|query| query.name == "Target")
        .unwrap();
    let target = ObjectTarget {
        document_revision: revision,
        kind: ObjectKind::SavedQuery {
            object_id: query.object_id,
            name: "Target".into(),
        },
    };
    harness.state_mut().open_saved_query_sql(target);
    finish_reads(&mut harness);
    assert!(harness.state().state.can_edit_saved_query_sql());
    let original_tab = harness.state().state.active_object().unwrap();
    edit(&mut harness, authored);
    let epoch = harness.state().state.saved_query_sql().unwrap().2;
    if let Some((native_id, body_kind)) = witnessed_body {
        let request = harness
            .state()
            .state
            .saved_query_sql_review_request()
            .unwrap();
        harness.state_mut().save_query_definition(request);
        let (generation, review, capability) = super::take_review_response(&harness);
        assert_eq!(review.native_id, native_id);
        assert_eq!(review.proposed_sql, authored);
        let witness = capability.reopen_witness();
        assert_eq!(witness.native_id(), native_id);
        assert_eq!(witness.body_kind(), body_kind);
        image(&path, before);
        assert_eq!(clock.calls(), 1);
        assert!(!harness.state().state.query_action_dialog_open());
        harness
            .state_mut()
            .start_reviewed_query_definition(generation, review, capability);
    } else {
        harness.key_press_modifiers(Modifiers::COMMAND, Key::S);
        harness.run_steps(1);
    }
    finish_schema_save(&mut harness);
    image(&path, expected);
    assert_eq!(clock.calls(), 1);
    assert!(!journal_path(&path).exists());
    assert!(!harness.state().editing.has_save());
    let current = harness.state().state.active_object().unwrap();
    assert_eq!(current.id, original_tab.id);
    assert_eq!(current.target.kind, original_tab.target.kind);
    assert!(current.target.document_revision > revision);
    assert!(!harness.state().state.can_activate_object(&original_tab));
    let (baseline, proposed, accepted_epoch, eligibility) =
        harness.state().state.saved_query_sql().unwrap();
    assert_eq!(
        (baseline, proposed, accepted_epoch),
        (authored, authored, epoch + 1)
    );
    assert!(matches!(
        eligibility,
        SavedQuerySqlEligibility::QualifiedQueryBody
            | SavedQuerySqlEligibility::QualifiedExpressionSelect
    ));
    assert!(harness.state().state.can_edit_saved_query_sql());
    let target = harness.state().state.selected_saved_target().unwrap();
    assert_eq!(
        harness
            .state()
            .state
            .saved_query_uses_inert_sql_view(target),
        action_body
    );
    assert_eq!(
        harness
            .state()
            .state
            .saved_query_sql_action_origin()
            .is_some(),
        action_body
    );
    assert!(!harness.state().state.saved_query_sql_pending());
    assert!(!harness.state().state.parameter_prompt_open());
    assert!(!harness.state().state.query_action_dialog_open());
    if action_body && witnessed_body.is_none() {
        // Explicit Run acquires a separate actual row-action review. Declining
        // it must not replay the definition Save or authorize a queued Yes.
        harness
            .get_by_role_and_label(Role::Button, "Run saved query")
            .click_accesskit();
        harness.run_steps(1);
        finish_reads(&mut harness);
        assert!(harness.state().state.query_action_dialog_open());
        let declined = harness
            .state()
            .editing
            .query_action_review
            .as_ref()
            .unwrap()
            .0;
        harness
            .get_by_role_and_label(Role::Button, "No")
            .click_accesskit();
        harness.run_steps(2);
        harness.state_mut().apply_query_action(declined);
        assert!(!harness.state().state.query_action_dialog_open());
        assert!(!harness.state().editing.has_save());
        image(&path, expected);
        assert_eq!(clock.calls(), 1);
        assert_eq!(
            harness.state().state.saved_query_sql().unwrap().2,
            epoch + 1
        );
    }
    // A parked dirty owner is moved, never replaced by the target's baseline.
    let parked = harness
        .state()
        .state
        .object_tabs()
        .into_iter()
        .find(|tab| matches!(tab.target.kind, ObjectKind::Sql))
        .unwrap();
    harness.state_mut().activate_object(parked);
    finish_reads(&mut harness);
    assert_eq!(
        harness.state().state.sql,
        " select 99 as [Parked]; -- keep this dirty\n"
    );
    image(&path, expected);
    assert_eq!(clock.calls(), 1);
}

#[test]
fn ordinary_update_save_keeps_identity_and_parked_authored_owner() {
    journey(true, true);
}

#[test]
fn ordinary_read_to_update_save_publishes_only_witnessed_action_kind() {
    journey(false, true);
}

#[test]
fn ordinary_update_to_read_save_reacquires_retrieval_without_action_origin() {
    journey(true, false);
}
