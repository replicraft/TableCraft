//! Disabled/presentation boundaries preserve the actual retained Return edit.
use super::{edit, harness};
use crate::workspace::Action;
use egui::{Key, accesskit::Role};
use egui_kittest::kittest::Queryable;
use tablecraft_sql::select::SelectPredicate;

#[test]
fn first_name_frame_escape_cannot_cancel_the_focused_return_edit() {
    let mut app = harness();
    edit(&mut app, "17%");
    let request = app.state().0.query_design_request().unwrap();
    let predicate = app.state().0.query_design_draft().unwrap().predicate;
    // Use the actual public Name presentation entry while the Return edit has
    // focus. No checked native review or successful save is fabricated.
    assert!(app.state_mut().0.begin_query_creation_name());
    app.key_press(Key::Escape);
    app.run_steps(2);
    assert!(!app.state().0.query_creation_name_open());
    assert_eq!(app.state().0.query_design_request(), Some(request));
    assert_eq!(
        app.state().0.query_design_draft().unwrap().predicate,
        predicate
    );
    assert_eq!(
        app.get_by_role_and_label(Role::TextInput, "Return values")
            .value()
            .as_deref(),
        Some("17%")
    );
    assert!(app.state().1.is_empty());
}

#[test]
fn pending_real_build_disables_return_escape_until_the_owner_is_cancelled() {
    let mut app = harness();
    edit(&mut app, "17%");
    let predicate = app.state().0.query_design_draft().unwrap().predicate;
    let Action::BuildQueryDesign {
        request,
        draft,
        completion,
    } = app.state_mut().0.query_design_run_action().unwrap()
    else {
        panic!("actual UI-issued Build");
    };
    assert!(
        app.state_mut()
            .0
            .begin_query_design_build(request, draft, completion, 847)
    );
    app.key_press(Key::Escape);
    app.run_steps(2);
    assert_eq!(app.state().0.query_design_request_id(), Some(847));
    assert_eq!(
        app.state().0.query_design_draft().unwrap().predicate,
        predicate
    );
    assert!(app.state().1.is_empty());

    assert!(app.state_mut().0.cancel_query_design(847));
    app.get_by_role_and_label(Role::TextInput, "Return values")
        .focus();
    app.run_steps(1);
    app.key_press(Key::Escape);
    app.run_steps(2);
    assert_eq!(
        app.state().0.query_design_draft().unwrap().predicate,
        SelectPredicate::All
    );
    assert_eq!(app.state().0.query_design_request_id(), None);
    assert!(app.state().1.is_empty());
}
