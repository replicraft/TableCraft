//! Actual built QBE ownership admits only its matching typed action review.
use super::state;
use crate::workspace::{Action, State};
use crate::{QueryActionEffect, QueryActionKind, QueryActionReview, QueryDesignCompletion};
use std::sync::Arc;
use tablecraft_builders::query::{DesignOperation, build};

const BUILD: u64 = 70;
const INSPECTION: u64 = 71;
const REQUEST: u64 = 72;
const REVIEW: u64 = 73;

fn built(operation: DesignOperation) -> State {
    let mut state = state();
    assert!(state.set_query_design_operation(operation));
    let session = state.query_design.session.as_mut().unwrap();
    if operation == DesignOperation::Update {
        session.draft.columns[0].update_to = "1".into();
        session.revision += 1;
    }
    let draft = Arc::new(session.draft.clone());
    let metadata = session.metadata.clone();
    let result = build(&draft, &metadata).unwrap();
    let request = state.query_design_request().unwrap();
    assert!(state.begin_query_design_build(request, draft, QueryDesignCompletion::Run, BUILD));
    assert_eq!(
        state.set_query_design_built(BUILD, result, metadata),
        Some(QueryDesignCompletion::Run),
    );
    state
}

#[test]
fn built_qbe_review_requires_matching_kind_and_retains_acquisition_after_cross_kind_refusal() {
    for (operation, correct, wrong, effect) in [
        (
            DesignOperation::Update,
            QueryActionKind::Update,
            QueryActionKind::Delete,
            QueryActionEffect::Update {
                matched_rows: 1,
                changed_rows: 1,
            },
        ),
        (
            DesignOperation::Delete,
            QueryActionKind::Delete,
            QueryActionKind::Update,
            QueryActionEffect::Delete {
                matched_rows: 1,
                deleted_rows: 1,
            },
        ),
    ] {
        let mut state = built(operation);
        let draft = state.query_design_draft().unwrap().clone();
        let captured = state.capture_query_parameter_draft().unwrap();
        let sql = captured.as_str().to_owned();
        assert!(state.begin_query_parameter_inspection(INSPECTION, captured));
        assert!(matches!(
            state.set_query_parameter_details(INSPECTION, &sql, Vec::new()),
            Some(Action::RunParameterizedQuery { inspection_id: INSPECTION, parameters })
                if parameters.is_empty()
        ));
        assert!(!state.begin_query_action_review(INSPECTION, &sql, REQUEST, Vec::new(), wrong));
        assert!(!state.query_action_dialog_open());
        assert_eq!(state.query_design_draft(), Some(&draft));
        assert!(state.begin_query_action_review(INSPECTION, &sql, REQUEST, Vec::new(), correct));
        assert!(state.query_action_review_current(REQUEST, &sql));
        let revision = state.database.as_ref().unwrap().document_revision;
        assert!(state.set_query_action_review(
            REQUEST,
            QueryActionReview {
                id: REVIEW,
                document_revision: revision,
                table: "Customers".into(),
                effect,
            }
        ));
        assert!(state.can_apply_query_action(REVIEW));
        assert_eq!(state.query_design_draft(), Some(&draft));

        state.query_design.session.as_mut().unwrap().revision += 1;
        assert!(!state.can_apply_query_action(REVIEW));
        state.validate_query_action();
        assert!(!state.query_action_dialog_open());
    }
}
