//! Inert input ownership tests; Desktop supplies actual native action evidence.
use super::{query_object, query_target, state};
use crate::SavedQuerySqlEligibility;
use crate::workspace::objects::MAX_RETAINED_BYTES;
use crate::workspace::{ObjectKind, ObjectTarget, State};

fn authored() -> State {
    let mut state = state();
    state.saved_query_sql_edit_available = true;
    state.prepare_object_open(query_object(7)).unwrap();
    let target = query_target(7);
    state.begin_saved_query_inspection(target.clone(), 1);
    assert!(state.set_saved_query_details(1, &target, vec![]));
    let request = state.begin_saved_query_sql_inspection(target, 10).unwrap();
    // This is a comparison-owner hint, not a native write capability.
    assert!(state.set_saved_query_sql_inspection(
        10,
        &request,
        Some("SELECT 42 AS Answer".into()),
        SavedQuerySqlEligibility::QualifiedSelect,
    ));
    assert!(state.set_saved_query_sql_text("UPDATE Items SET Score=Score+7".into()));
    state
}

#[test]
fn scratch_row_action_refresh_keeps_parked_saved_sql_without_restoring_eligibility() {
    let mut old = authored();
    let saved = old.active_object().unwrap();
    let epoch = old.saved_query_sql().unwrap().2;
    let scratch = old
        .prepare_object_open(ObjectTarget {
            document_revision: 7,
            kind: ObjectKind::Sql,
        })
        .unwrap()
        .tab;
    let layout = old.capture_workspace_layout_for_query_action().unwrap();
    let mut fresh = state();
    fresh.database.as_mut().unwrap().document_revision = 8;
    assert!(fresh.restore_workspace_layout_after_query_action(layout));
    let active = fresh.active_object().unwrap();
    assert_eq!(active.id, scratch.id);
    assert_eq!(active.target.document_revision, 8);
    assert!(!fresh.object_tab_is_current(&saved));
    let restored = fresh
        .object_tabs()
        .into_iter()
        .find(|tab| tab.id == saved.id)
        .unwrap();
    assert!(fresh.activate_object(&restored));
    let (original, proposed, revision, eligibility) = fresh.saved_query_sql().unwrap();
    assert_eq!(original, "SELECT 42 AS Answer");
    assert_eq!(proposed, "UPDATE Items SET Score=Score+7");
    assert_eq!(revision, epoch);
    assert_eq!(eligibility, SavedQuerySqlEligibility::Unavailable);
    assert!(!fresh.saved_query_sql_pending());
    assert!(fresh.saved_query_sql_dirty());
    assert!(!fresh.can_review_saved_query_sql());
    let request = fresh
        .begin_saved_query_sql_inspection(query_target(8), 11)
        .unwrap();
    assert!(fresh.set_saved_query_sql_inspection(
        11,
        &request,
        Some("SELECT 42 AS Answer".into()),
        SavedQuerySqlEligibility::Unavailable,
    ));
    assert_eq!(
        fresh.saved_query_sql().unwrap().1,
        "UPDATE Items SET Score=Score+7"
    );
}

#[test]
fn snapshot_capacity_refusal_keeps_live_input_and_exposes_a_memory_diagnosis() {
    let mut state = authored();
    let old = state.active_object().unwrap();
    let epoch = state.saved_query_sql().unwrap().2;
    let capacity = MAX_RETAINED_BYTES * 3 / 4;
    state
        .saved_query
        .sql
        .as_mut()
        .unwrap()
        .proposed
        .try_reserve_exact(capacity)
        .unwrap();
    assert!(state.object_bytes().unwrap() < MAX_RETAINED_BYTES);
    assert!(state.capture_workspace_layout_for_query_action().is_none());
    assert_eq!(state.active_object().as_ref(), Some(&old));
    assert_eq!(
        state.saved_query_sql().unwrap().1,
        "UPDATE Items SET Score=Score+7"
    );
    assert_eq!(state.saved_query_sql().unwrap().2, epoch);
    assert!(state.saved_query_sql_dirty());
    assert!(state.error.is_some());
}
