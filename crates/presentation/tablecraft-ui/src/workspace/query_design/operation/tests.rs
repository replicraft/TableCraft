//! Genuine Design acquisition transfers the checked source into action review.
use crate::preview::{Preview, Scene};
use crate::workspace::query_design::{Mode, QueryDesignCompletion};
use crate::workspace::{Action, State};
use crate::{QueryActionEffect, QueryActionKind, QueryActionReview};
use std::sync::Arc;
use tablecraft_builders::query::{DesignOperation, build};

fn update() -> State {
    let mut preview = Preview::new(Scene::QueryDesign);
    let mut state = std::mem::take(preview.state_mut());
    assert!(state.set_query_design_operation(DesignOperation::Update));
    let session = state.query_design.session.as_mut().unwrap();
    session.draft.columns[0].update_to = "'Updated name'".into();
    session.revision += 1;
    let request = state.query_design_request().unwrap();
    let session = state.query_design.session.as_ref().unwrap();
    // NO_CLONE: The service submission retains an independent immutable model
    // while State keeps its editable draft through exact reply admission.
    let draft = Arc::new(session.draft.clone());
    // NO_CLONE: The service reply returns descriptors while the current editor
    // retains its own metadata until that checked reply is accepted.
    let metadata = session.metadata.clone();
    let built = build(&draft, &metadata).unwrap();
    assert!(state.begin_query_design_build(request, draft, QueryDesignCompletion::Run, 71));
    assert_eq!(
        state.set_query_design_built(71, built, metadata),
        Some(QueryDesignCompletion::Run)
    );
    assert!(state.query_design_visible());
    state
}

fn review(state: &mut State) {
    let sql = state.capture_query_parameter_draft().unwrap();
    // NO_CLONE: An independent simulated worker reply retains the exact SQL
    // witness while acquisition owns its original allocation.
    assert!(state.begin_query_parameter_inspection(72, Arc::clone(&sql)));
    assert!(matches!(
        state.set_query_parameter_details(72, &sql, Vec::new()),
        Some(Action::RunParameterizedQuery {
            inspection_id: 72,
            ..
        })
    ));
    assert!(state.begin_query_action_review(72, &sql, 73, Vec::new(), QueryActionKind::Update));
    let revision = state.database.as_ref().unwrap().document_revision;
    assert!(state.set_query_action_review(
        73,
        QueryActionReview {
            id: 74,
            document_revision: revision,
            table: "Customers".into(),
            effect: QueryActionEffect::Update {
                matched_rows: 2,
                changed_rows: 1
            },
        }
    ));
}

#[test]
fn checked_update_keeps_design_and_exact_draft_through_no_and_stale_yes() {
    let mut state = update();
    // NO_CLONE: Independent expected user choices survive mutable review/cancel.
    let expected = state.query_design_draft().unwrap().clone();
    review(&mut state);
    assert!(state.can_apply_query_action(74));
    assert!(!state.can_apply_query_action(75));
    assert!(!state.query_design_ready());
    assert!(state.close_query_action());
    assert!(state.query_design_visible());
    assert_eq!(state.query_design_draft(), Some(&expected));
    review(&mut state);
    state.query_design.session.as_mut().unwrap().revision += 1;
    assert!(!state.can_apply_query_action(74));
    assert_eq!(state.query_design_draft(), Some(&expected));
}

#[test]
fn edited_rhs_cannot_acquire_old_built_sql_and_select_choices_stay_dormant() {
    let mut state = update();
    assert!(state.query_design_parameter_origin().is_some());
    let session = state.query_design.session.as_mut().unwrap();
    session.draft.columns[0].update_to = "IIf(".into();
    session.revision += 1;
    assert!(state.query_design_parameter_origin().is_none());
    assert!(!state.can_inspect_query_parameters());
    assert!(state.set_query_design_operation(DesignOperation::Select));
    assert_eq!(
        state.query_design_draft().unwrap().columns[0].update_to,
        "IIf("
    );
    assert!(state.query_design.session.as_ref().unwrap().mode == Mode::Design);
}
