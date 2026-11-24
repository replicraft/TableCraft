//! Inert input ownership tests; Desktop supplies actual native action evidence.
use super::{query_object, query_target, state};
use crate::workspace::objects::MAX_RETAINED_BYTES;
use crate::workspace::saved_query::sql::restoration::Inputs;
use crate::workspace::{ObjectKind, ObjectTarget, State};
use crate::{
    QueryActionEffect, QueryActionKind, QueryActionReview, QuerySchemaEffect,
    SavedQuerySqlEligibility,
};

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
        SavedQuerySqlEligibility::QualifiedQueryBody,
        None,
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
        None,
    ));
    assert_eq!(
        fresh.saved_query_sql().unwrap().1,
        "UPDATE Items SET Score=Score+7"
    );
}

#[test]
fn overreserved_short_input_fits_when_its_actual_snapshot_payload_fits() {
    let mut state = authored();
    let mut text = String::new();
    text.try_reserve_exact(12 * 1024 * 1024).unwrap();
    text.push_str("UPDATE Items SET Score=Score+8");
    let source_capacity = text.capacity();
    let source_pointer = text.as_ptr();
    assert!(state.set_saved_query_sql_text(text));
    let epoch = state.saved_query_sql().unwrap().2;

    // A separate public scratch input owns most remaining capacity. This makes
    // charging another copy of the saved source's 12 MiB spare capacity fail,
    // while copying its actual short text still fits in the live workspace.
    let available = MAX_RETAINED_BYTES - state.object_bytes().unwrap();
    let mut scratch = String::new();
    scratch.try_reserve_exact(available - 64 * 1024).unwrap();
    scratch.push_str("SELECT 7 AS OtherDraft");
    assert!(state.replace_query_sql(scratch));
    let resident = state.object_bytes().unwrap();
    let remaining = MAX_RETAINED_BYTES - resident;
    let copied_cost = Inputs::capture_bytes(&state.saved_query).unwrap();
    assert!(remaining < source_capacity);
    assert!(copied_cost <= remaining);
    assert!(state.capture_workspace_layout_for_query_action().is_some());
    assert_eq!(state.saved_query_sql().unwrap().1.as_ptr(), source_pointer);
    assert_eq!(
        state.saved_query_sql().unwrap().1,
        "UPDATE Items SET Score=Score+8"
    );
    assert_eq!(state.saved_query_sql().unwrap().2, epoch);
    assert!(state.saved_query_sql_dirty());
    assert!(state.error.is_none());
}

#[test]
fn snapshot_capacity_refusal_keeps_live_input_and_exposes_a_memory_diagnosis() {
    let mut state = authored();
    let old = state.active_object().unwrap();
    let previous_epoch = state.saved_query_sql().unwrap().2;
    let available = MAX_RETAINED_BYTES - state.object_bytes().unwrap();
    let mut text = String::new();
    text.try_reserve_exact(available).unwrap();
    text.push_str("UPDATE Items SET Score=Score+9");
    let source_pointer = text.as_ptr();
    assert!(text.capacity() <= available);
    assert!(state.set_saved_query_sql_text(text));
    let epoch = state.saved_query_sql().unwrap().2;
    assert_eq!(epoch, previous_epoch + 1);

    let resident = state.object_bytes().unwrap();
    assert!(resident <= MAX_RETAINED_BYTES);
    let remaining = MAX_RETAINED_BYTES - resident;
    let minimum_copy = Inputs::capture_bytes(&state.saved_query).unwrap();
    assert!(remaining < minimum_copy);
    assert!(state.capture_workspace_layout_for_query_action().is_none());
    assert_eq!(state.active_object().as_ref(), Some(&old));
    assert_eq!(state.saved_query_sql().unwrap().1.as_ptr(), source_pointer);
    assert_eq!(
        state.saved_query_sql().unwrap().1,
        "UPDATE Items SET Score=Score+9"
    );
    assert_eq!(state.saved_query_sql().unwrap().2, epoch);
    assert!(state.saved_query_sql_dirty());
    assert!(state.error.is_some());
}

#[test]
fn parked_dirty_query_inputs_allow_exact_row_reviews_while_schema_keeps_its_dirty_guard() {
    for (kind, sql, effect) in [
        (
            QueryActionKind::Update,
            "UPDATE Items SET Score=17",
            QueryActionEffect::Update {
                matched_rows: 1,
                changed_rows: 1,
            },
        ),
        (
            QueryActionKind::Delete,
            "DELETE FROM Items WHERE Id=2",
            QueryActionEffect::Delete {
                matched_rows: 1,
                deleted_rows: 1,
            },
        ),
        (
            QueryActionKind::Insert,
            "INSERT INTO Items (Id, Score) VALUES (4, 17)",
            QueryActionEffect::Insert { inserted_rows: 1 },
        ),
        (
            QueryActionKind::Schema,
            "CREATE TABLE Created (Id LONG)",
            QueryActionEffect::Schema(QuerySchemaEffect::CreateTable { column_count: 1 }),
        ),
    ] {
        let mut state = authored();
        let saved = state.active_object().unwrap();
        let epoch = state.saved_query_sql().unwrap().2;
        state
            .prepare_object_open(ObjectTarget {
                document_revision: 7,
                kind: ObjectKind::Sql,
            })
            .unwrap();
        assert!(state.has_modified_saved_query_sql());
        assert!(state.replace_query_sql(sql.into()));
        let captured = state.capture_query_parameter_draft().unwrap();
        assert!(state.begin_query_parameter_inspection(61, captured));
        assert!(matches!(
            state.set_query_parameter_details(61, sql, Vec::new()),
            Some(crate::workspace::Action::RunParameterizedQuery { inspection_id: 61, parameters })
                if parameters.is_empty()
        ));
        assert!(state.begin_query_action_review(61, sql, 62, Vec::new(), kind));
        assert!(
            state.set_query_action_review(
                62,
                QueryActionReview {
                    id: 63,
                    document_revision: 7,
                    table: if kind == QueryActionKind::Schema {
                        "Created"
                    } else {
                        "Items"
                    }
                    .into(),
                    effect,
                }
            )
        );
        assert_eq!(
            state.can_apply_query_action(63),
            kind != QueryActionKind::Schema
        );
        assert!(!state.can_apply_query_action(64));
        assert_eq!(state.saved_query_sql_revision_for(&saved), Some(epoch));
    }
}
