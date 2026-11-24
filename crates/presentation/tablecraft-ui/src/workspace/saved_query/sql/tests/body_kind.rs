//! Inert publication/epoch controls; these observations grant no native capability.
use super::state;
use crate::{
    Action, ObjectKind, ObjectTarget, SavedQueryBodyKind, SavedQuerySqlEligibility,
    SavedQuerySqlError,
};

#[test]
fn exact_native_kind_routes_saved_sql_acquisition_and_stale_focus_revokes_its_owner() {
    for (kind, sql) in [
        (SavedQueryBodyKind::Update, "UPDATE Items SET Id=77"),
        (SavedQueryBodyKind::Delete, "DELETE FROM Items"),
    ] {
        let (mut state, target) = state();
        // NO_CLONE: The inspection consumes a selector while the test retains its
        // independent expected native identity for the issued-origin assertions.
        let request = state
            .begin_saved_query_sql_inspection(target.clone(), 10)
            .unwrap();
        assert!(!state.set_saved_query_sql_inspection(
            9,
            &request,
            Some(sql.into()),
            SavedQuerySqlEligibility::Unavailable,
            Some(kind)
        ));
        assert!(state.saved_query_sql_action_origin().is_none());
        assert!(state.set_saved_query_sql_inspection(
            10,
            &request,
            Some(sql.into()),
            SavedQuerySqlEligibility::Unavailable,
            Some(kind)
        ));
        assert!(!state.can_run_saved_query(&target, &[]));
        assert!(matches!(
            state.request_saved_query_run(),
            Some(Action::Query)
        ));
        let text = state.capture_query_parameter_draft().unwrap();
        assert!(state.begin_query_parameter_inspection(20, text));
        let (tab, epoch) = state.query_parameter_saved_sql_origin(20).unwrap();
        assert_eq!(tab.target.document_revision, target.document_revision);
        assert_eq!(epoch, state.saved_query_sql().unwrap().2);
        assert!(
            matches!(&tab.target.kind, ObjectKind::SavedQuery {object_id, name}
        if *object_id == target.object_id && name == &target.name)
        );
        let open = state.prepare_object_open(ObjectTarget {
            document_revision: 7,
            kind: ObjectKind::Sql,
        });
        assert!(open.is_some());
        assert!(state.query_parameter_saved_sql_origin(20).is_none());
    }
}

#[test]
fn conflicting_current_body_fact_refuses_without_reclassifying_the_saved_draft() {
    let (mut state, target) = state();
    // NO_CLONE: This issued observer and the subsequent independent reinspection
    // own the same selector through separate publication lifetimes.
    let request = state
        .begin_saved_query_sql_inspection(target.clone(), 10)
        .unwrap();
    assert!(state.set_saved_query_sql_inspection(
        10,
        &request,
        Some("SELECT 42 AS Answer".into()),
        SavedQuerySqlEligibility::QualifiedExpressionSelect,
        Some(SavedQueryBodyKind::Read)
    ));
    let epoch = state.saved_query_sql().unwrap().2;
    let request = state.begin_saved_query_sql_inspection(target, 11).unwrap();
    assert!(!state.set_saved_query_sql_inspection(
        11,
        &request,
        Some("UPDATE Items SET Id=77".into()),
        SavedQuerySqlEligibility::Unavailable,
        Some(SavedQueryBodyKind::Update)
    ));
    assert_eq!(state.saved_query_sql().unwrap().1, "SELECT 42 AS Answer");
    assert_eq!(state.saved_query_sql().unwrap().2, epoch);
    assert_eq!(
        state.saved_query.sql.as_ref().unwrap().body_kind,
        Some(SavedQueryBodyKind::Read)
    );
    assert!(matches!(
        state.saved_query_sql_error(),
        Some(SavedQuerySqlError::SourceChanged)
    ));
    assert!(!state.saved_query_sql_pending());
    assert!(state.saved_query_sql_action_origin().is_none());
}

#[test]
fn action_authoring_requires_actual_body_eligibility_not_expression_only_qualification() {
    for (kind, sql) in [
        (SavedQueryBodyKind::Update, "UPDATE Items SET Id=77"),
        (SavedQueryBodyKind::Delete, "DELETE FROM Items"),
    ] {
        let (mut state, target) = state();
        state.saved_query_sql_edit_available = true;
        for (id, eligibility, editable) in [
            (
                11,
                SavedQuerySqlEligibility::QualifiedExpressionSelect,
                false,
            ),
            (12, SavedQuerySqlEligibility::Unavailable, false),
            (13, SavedQuerySqlEligibility::QualifiedQueryBody, true),
        ] {
            let request = state
                .begin_saved_query_sql_inspection(target.clone(), id)
                .unwrap();
            assert!(state.set_saved_query_sql_inspection(
                id,
                &request,
                Some(sql.into()),
                eligibility,
                Some(kind),
            ));
            assert_eq!(state.can_edit_saved_query_sql(), editable);
            assert!(!state.can_review_saved_query_sql());
            assert!(!state.saved_query_sql_dirty());
        }
    }
}
