//! Named metadata responses stay attached to their exact inventoried source.
use super::state;
use crate::workspace::query_design::{
    QueryDesignSource, QueryDesignSourceAvailability, QueryDesignSourceUnavailable,
};
use crate::{SavedQuery, SavedQueryTarget};
use std::sync::Arc;
use tablecraft_builders::query::{DesignFieldMetadata, DesignTableMetadata};

fn named(state: &mut crate::State) -> Arc<QueryDesignSource> {
    let database = state.database.as_mut().unwrap();
    database.queries.push(SavedQuery {
        object_id: 901,
        name: "Static totals".into(),
        system: false,
    });
    Arc::new(QueryDesignSource::SavedQuery(SavedQueryTarget {
        document_revision: database.document_revision,
        object_id: 901,
        name: "Static totals".into(),
    }))
}

fn available() -> QueryDesignSourceAvailability {
    QueryDesignSourceAvailability::Available(DesignTableMetadata {
        table: "Static totals".into(),
        fields: vec![
            DesignFieldMetadata {
                name: "Key".into(),
                scalar_type: None,
            },
            DesignFieldMetadata {
                name: "Adjusted".into(),
                scalar_type: None,
            },
        ],
    })
}

#[test]
fn named_metadata_requires_exact_pending_catalog_identity_and_retains_ordered_outputs() {
    let mut state = state();
    let source = named(&mut state);
    let original_sql = state.sql.clone();
    let request = state.query_design_request().unwrap();
    let original = state.query_design_draft().unwrap().clone();
    assert!(state.begin_query_design_description(request.clone(), Arc::clone(&source), 501));

    for (id, name, revision) in [
        (902, "Static totals", request.target.document_revision),
        (901, "Renamed", request.target.document_revision),
        (901, "Static totals", request.target.document_revision + 1),
    ] {
        let wrong = QueryDesignSource::SavedQuery(SavedQueryTarget {
            document_revision: revision,
            object_id: id,
            name: name.into(),
        });
        assert!(!state.set_query_design_source(501, &wrong, available()));
        assert_eq!(state.query_design_draft(), Some(&original));
        assert_eq!(state.query_design_request_id(), Some(501));
    }
    assert!(state.set_query_design_source(501, &source, available()));
    let draft = state.query_design_draft().unwrap();
    assert_eq!(draft.sources.len(), original.sources.len() + 1);
    assert_eq!(draft.sources.last().unwrap().table, "Static totals");
    let session = state.query_design.session.as_ref().unwrap();
    let fields = &session.metadata.last().unwrap().fields;
    assert_eq!(
        fields
            .iter()
            .map(|field| field.name.as_str())
            .collect::<Vec<_>>(),
        ["Key", "Adjusted"]
    );
    assert!(fields.iter().all(|field| field.scalar_type.is_none()));
    assert_eq!(state.sql, original_sql);
    assert_eq!(
        state.query_design_request().unwrap().draft_revision,
        request.draft_revision + 1
    );
}

#[test]
fn unavailable_is_exact_revision_evidence_while_operational_failure_and_cancel_remain_retryable() {
    let mut state = state();
    let source = named(&mut state);
    let original = state.query_design_draft().unwrap().clone();
    let sql = state.sql.clone();
    let request = state.query_design_request().unwrap();
    assert!(state.begin_query_design_description(request.clone(), Arc::clone(&source), 601));
    state.fail_query_design(601, "Read budget exhausted".into());
    assert!(state.can_describe_query_design(&request, &source));
    assert!(state.begin_query_design_description(request.clone(), Arc::clone(&source), 602));
    assert!(state.cancel_query_design(602));
    assert!(!state.set_query_design_source(602, &source, available()));
    assert!(state.can_describe_query_design(&request, &source));

    assert!(state.begin_query_design_description(request.clone(), Arc::clone(&source), 603));
    assert!(state.set_query_design_source(
        603,
        &source,
        QueryDesignSourceAvailability::Unavailable(
            QueryDesignSourceUnavailable::NeedsSchemaDiscovery
        )
    ));
    assert!(!state.can_describe_query_design(&request, &source));
    assert_eq!(state.query_design_draft(), Some(&original));
    assert_eq!(state.query_design_request(), Some(request.clone()));
    assert_eq!(state.sql, sql);
    let replacement = {
        let database = state.database.as_mut().unwrap();
        database.queries.last_mut().unwrap().object_id = 902;
        Arc::new(QueryDesignSource::SavedQuery(SavedQueryTarget {
            document_revision: database.document_revision,
            object_id: 902,
            name: "Static totals".into(),
        }))
    };
    assert!(!state.can_describe_query_design(&request, &source));
    assert!(state.can_describe_query_design(&request, &replacement));
}

#[test]
fn draft_or_document_changes_reject_late_named_metadata_without_publishing_a_source() {
    let mut state = state();
    let source = named(&mut state);
    let request = state.query_design_request().unwrap();
    let original = state.query_design_draft().unwrap().clone();
    let original_metadata = state
        .query_design
        .session
        .as_ref()
        .unwrap()
        .metadata
        .clone();
    assert!(state.begin_query_design_description(request, Arc::clone(&source), 701));
    state.query_design.session.as_mut().unwrap().revision += 1;
    assert!(!state.set_query_design_source(701, &source, available()));
    assert_eq!(state.query_design_draft(), Some(&original));
    assert!(state.cancel_query_design(701));

    let request = state.query_design_request().unwrap();
    assert!(state.begin_query_design_description(request, Arc::clone(&source), 702));
    state.database.as_mut().unwrap().document_revision += 1;
    assert!(!state.set_query_design_source(702, &source, available()));
    // The stale tab must not expose a current draft. Its retained owner still
    // preserves the unpublished payload for the proper lifecycle to resolve.
    assert!(state.query_design_draft().is_none());
    assert!(state.query_design_request().is_none());
    let session = state.query_design.session.as_ref().unwrap();
    assert_eq!(session.draft, original);
    assert_eq!(session.metadata, original_metadata);
    assert_eq!(state.query_design_request_id(), Some(702));
}

#[test]
fn query_tab_selection_is_inert_and_only_add_observes_metadata_with_typed_unavailability() {
    use crate::Action;
    use egui::accesskit::Role;
    use egui_kittest::{
        Harness,
        kittest::{NodeT, Queryable},
    };

    let mut state = state();
    let source = named(&mut state);
    let original = state.query_design_draft().unwrap().clone();
    state.show_query_design_tables();
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1000.0, 650.0))
        .build_ui_state(
            |ui, state: &mut (crate::State, Vec<Action>)| state.1.extend(state.0.show(ui)),
            (state, Vec::new()),
        );
    crate::configure(&harness.ctx);
    harness.run();
    harness
        .get_all_by_role_and_label(Role::Button, "Queries")
        .find(|node| node.accesskit_node().toggled().is_some())
        .unwrap()
        .click_accesskit();
    harness.run_steps(1);
    harness
        .get_all_by_role_and_label(Role::Button, "Static totals")
        .find(|node| node.accesskit_node().toggled().is_some())
        .unwrap()
        .click_accesskit();
    harness.run_steps(1);
    assert!(harness.state().1.is_empty());
    assert_eq!(harness.state().0.query_design_draft(), Some(&original));
    harness
        .get_by_role_and_label(Role::Button, "Add")
        .click_accesskit();
    harness.run_steps(1);
    let Action::DescribeQueryDesign {
        request,
        source: selected,
    } = harness.state_mut().1.pop().unwrap()
    else {
        panic!("Add must request source metadata rather than execution");
    };
    assert_eq!(selected.as_ref(), source.as_ref());
    assert!(
        harness
            .state_mut()
            .0
            .begin_query_design_description(request, selected, 801)
    );
    harness.run_steps(1);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Add")
            .accesskit_node()
            .is_disabled()
    );
    assert!(harness.state_mut().0.set_query_design_source(
        801,
        &source,
        QueryDesignSourceAvailability::Unavailable(QueryDesignSourceUnavailable::Parameters)
    ));
    harness.run_steps(2);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Add")
            .accesskit_node()
            .is_disabled()
    );
    assert!(
        harness
            .get_all_by_role_and_label(Role::Button, "Static totals")
            .find(|node| node.accesskit_node().toggled().is_some())
            .unwrap()
            .accesskit_node()
            .is_disabled()
    );
    assert!(harness.state().1.is_empty());
    assert_eq!(harness.state().0.query_design_draft(), Some(&original));
    harness
        .get_all_by_role_and_label(Role::Button, "Both")
        .find(|node| node.accesskit_node().toggled().is_some())
        .unwrap()
        .click_accesskit();
    harness.run_steps(1);
    assert!(
        harness
            .get_all_by_role_and_label(Role::Button, "Customers")
            .any(|node| node.accesskit_node().toggled().is_some()
                && !node.accesskit_node().is_disabled())
    );
}
