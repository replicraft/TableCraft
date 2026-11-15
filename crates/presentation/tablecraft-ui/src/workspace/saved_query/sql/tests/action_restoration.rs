//! Comparison-owner tests; the real Desktop UPDATE journey supplies native evidence.
use super::{inspected, state};
use crate::workspace::saved_query::sql::{
    SavedQuerySqlEligibility, SavedQuerySqlError, draft::EligibilityObservation,
    restoration::Inputs,
};

#[test]
fn action_input_restore_preserves_dirty_sql_epoch_and_rechecks_fresh_stored_baseline() {
    let (mut old, target) = inspected();
    assert!(old.set_saved_query_sql_text("UPDATE Items SET Score=Score+7".into()));
    let revision = old.saved_query_sql().unwrap().2;
    let stale = old.begin_saved_query_sql_inspection(target, 71).unwrap();
    let inputs = Inputs::capture(&old.saved_query)
        .unwrap_or_else(|_| panic!("bounded inputs"))
        .unwrap();
    let (mut fresh, mut target) = state();
    target.document_revision = 8;
    fresh.database.as_mut().unwrap().document_revision = 8;
    fresh.saved_query.target = Some(target.clone());
    assert!(inputs.restore(&mut fresh.saved_query));
    let (original, proposed, actual_revision, eligibility) = fresh.saved_query_sql().unwrap();
    assert_eq!(original, "SELECT 42 AS Answer");
    assert_eq!(proposed, "UPDATE Items SET Score=Score+7");
    assert_eq!(actual_revision, revision);
    assert_eq!(eligibility, SavedQuerySqlEligibility::Unavailable);
    assert!(fresh.saved_query_sql_dirty());
    assert!(!fresh.set_saved_query_sql_inspection(
        71,
        &stale,
        Some("SELECT 42 AS Answer".into()),
        SavedQuerySqlEligibility::Unavailable,
        None,
    ));
    let request = fresh.begin_saved_query_sql_inspection(target, 72).unwrap();
    assert!(!fresh.set_saved_query_sql_inspection(
        72,
        &request,
        Some("SELECT 99 AS Answer".into()),
        SavedQuerySqlEligibility::Unavailable,
        None,
    ));
    assert_eq!(
        fresh.saved_query_sql_error(),
        Some(&SavedQuerySqlError::SourceChanged)
    );
    assert_eq!(
        fresh.saved_query_sql().unwrap().1,
        "UPDATE Items SET Score=Score+7"
    );
    assert!(fresh.saved_query_sql_dirty());
}

#[test]
fn action_inputs_keep_created_canonical_observation_and_refuse_another_saved_identity() {
    let (mut old, _) = inspected();
    let draft = old.saved_query.sql.as_mut().unwrap();
    draft.eligibility_observation =
        EligibilityObservation::CreatedObserved(Some("SELECT 42 AS [Answer];".into()));
    assert!(old.set_saved_query_sql_text("UPDATE Items SET Score=7".into()));
    let first = Inputs::capture(&old.saved_query)
        .unwrap_or_else(|_| panic!("bounded inputs"))
        .unwrap();
    let second = Inputs::capture(&old.saved_query)
        .unwrap_or_else(|_| panic!("bounded inputs"))
        .unwrap();
    let (mut wrong, _) = state();
    wrong.saved_query.target.as_mut().unwrap().object_id += 1;
    assert!(!first.restore(&mut wrong.saved_query));
    assert!(wrong.saved_query.sql.is_none());
    let (mut fresh, target) = state();
    assert!(second.restore(&mut fresh.saved_query));
    let request = fresh.begin_saved_query_sql_inspection(target, 73).unwrap();
    assert!(fresh.set_saved_query_sql_inspection(
        73,
        &request,
        Some("SELECT 42 AS [Answer];".into()),
        SavedQuerySqlEligibility::Unavailable,
        None,
    ));
    assert_eq!(fresh.saved_query_sql().unwrap().0, "SELECT 42 AS Answer");
    assert_eq!(
        fresh.saved_query_sql().unwrap().1,
        "UPDATE Items SET Score=7"
    );
    assert!(fresh.saved_query_sql_error().is_none());
    assert!(fresh.saved_query_sql_dirty());
}

#[test]
fn even_clean_action_inputs_cannot_silently_adopt_an_unrelated_stored_definition() {
    let (old, _) = inspected();
    let inputs = Inputs::capture(&old.saved_query)
        .unwrap_or_else(|_| panic!("bounded inputs"))
        .unwrap();
    let (mut fresh, target) = state();
    assert!(inputs.restore(&mut fresh.saved_query));
    let request = fresh.begin_saved_query_sql_inspection(target, 74).unwrap();
    assert!(!fresh.set_saved_query_sql_inspection(
        74,
        &request,
        Some("SELECT 99 AS Answer".into()),
        SavedQuerySqlEligibility::Unavailable,
        None,
    ));
    assert_eq!(fresh.saved_query_sql().unwrap().0, "SELECT 42 AS Answer");
    assert_eq!(fresh.saved_query_sql().unwrap().1, "SELECT 42 AS Answer");
    assert_eq!(
        fresh.saved_query_sql_error(),
        Some(&SavedQuerySqlError::SourceChanged)
    );
}

#[test]
fn pending_first_inspection_has_no_authored_baseline_to_restore() {
    let (mut old, target) = state();
    old.begin_saved_query_sql_inspection(target, 75).unwrap();
    assert_eq!(Inputs::capture_bytes(&old.saved_query), Some(0));
    assert!(
        Inputs::capture(&old.saved_query)
            .unwrap_or_else(|_| panic!("empty input"))
            .is_none()
    );
    assert!(old.saved_query_sql_pending());
}

#[test]
fn semantic_refresh_fact_preserves_authored_text_and_retains_actual_canonical_baseline() {
    for matches in [true, false] {
        let (mut old, _) = inspected();
        old.saved_query
            .sql
            .as_mut()
            .unwrap()
            .eligibility_observation = EligibilityObservation::CreatedUnobserved;
        assert!(old.set_saved_query_sql_text("UPDATE Items SET Score=7".into()));
        let inputs = Inputs::capture(&old.saved_query)
            .unwrap_or_else(|_| panic!("bounded inputs"))
            .unwrap();
        let (mut fresh, target) = state();
        assert!(inputs.restore(&mut fresh.saved_query));
        let epoch = fresh.saved_query_sql().unwrap().2;
        let original = fresh.capture_saved_query_sql_refresh_original().unwrap();
        assert_eq!(original, "SELECT 42 AS Answer");
        let request = fresh
            .begin_saved_query_sql_refresh_inspection(target.clone(), 76)
            .unwrap();
        let mut stale = super::copy(&request);
        stale.draft_revision += 1;
        assert!(!fresh.set_saved_query_sql_refresh_inspection(
            76,
            &stale,
            Some("SELECT 42 AS [Answer];".into()),
            SavedQuerySqlEligibility::Unavailable,
            matches,
            None,
        ));
        assert!(!fresh.set_saved_query_sql_inspection(
            76,
            &request,
            Some("SELECT 42 AS [Answer];".into()),
            SavedQuerySqlEligibility::Unavailable,
            None,
        ));
        // This inert comparison test supplies no eligibility or native capability.
        assert_eq!(
            fresh.set_saved_query_sql_refresh_inspection(
                76,
                &request,
                Some("SELECT 42 AS [Answer];".into()),
                SavedQuerySqlEligibility::Unavailable,
                matches,
                None,
            ),
            matches
        );
        assert_eq!(fresh.saved_query_sql().unwrap().0, "SELECT 42 AS Answer");
        assert_eq!(
            fresh.saved_query_sql().unwrap().1,
            "UPDATE Items SET Score=7"
        );
        assert_eq!(fresh.saved_query_sql().unwrap().2, epoch);
        assert!(!fresh.saved_query_sql_pending());
        if matches {
            let request = fresh.begin_saved_query_sql_inspection(target, 77).unwrap();
            assert!(fresh.set_saved_query_sql_inspection(
                77,
                &request,
                Some("SELECT 42 AS [Answer];".into()),
                SavedQuerySqlEligibility::Unavailable,
                None,
            ));
        } else {
            assert_eq!(
                fresh.saved_query_sql_error(),
                Some(&SavedQuerySqlError::SourceChanged)
            );
        }
    }
}

#[test]
fn later_native_baseline_resolution_retires_the_action_canonical_observation() {
    let (mut old, _) = inspected();
    old.saved_query
        .sql
        .as_mut()
        .unwrap()
        .eligibility_observation =
        EligibilityObservation::CreatedObserved(Some("SELECT 42 AS [Answer];".into()));
    let inputs = Inputs::capture(&old.saved_query)
        .unwrap_or_else(|_| panic!("bounded inputs"))
        .unwrap();
    let (mut fresh, _) = state();
    assert!(inputs.restore(&mut fresh.saved_query));
    // Private comparison-owner boundary only; this is not a native receipt.
    fresh
        .saved_query
        .sql
        .as_mut()
        .unwrap()
        .saved_baseline_replaced();
    assert!(fresh.saved_query_sql_needs_created_eligibility_inspection());
    assert_eq!(
        fresh.saved_query_sql().unwrap().3,
        SavedQuerySqlEligibility::Unavailable
    );
    assert_eq!(fresh.saved_query_sql().unwrap().0, "SELECT 42 AS Answer");
}
