//! Actual QBE DELETE Build, decision, native save and fresh Design restoration.
use super::{ReviewedAction, assert_image, confirm_parameter};
use crate::workspace::{
    Desktop,
    query_design::tests::{design, run, scratch, sql},
    test_support::{finish_reads, finish_save, opened},
};
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use std::fs;
use tablecraft_builders::query::{DesignDeleteRole, DesignDeleteTargetMode, DesignOperation};
use tablecraft_runtime::{SaveOutcome, journal_path};
use tablecraft_testkit::fixtures::access::{canonical_native17_creation, saved_queries::writable};
use tablecraft_ui::{ObjectKind, ObjectTarget};

const PARKED: &str = " SELECT 101 AS [Parked heading]; -- retain this exact owner\n";

fn parked(harness: &mut Harness<'_, Desktop>) -> (u64, u64) {
    let database = harness.state().state.database.as_ref().unwrap();
    let entry = database
        .queries
        .iter()
        .find(|query| query.name == "Empty")
        .unwrap();
    let target = ObjectTarget {
        document_revision: database.document_revision,
        kind: ObjectKind::SavedQuery {
            object_id: entry.object_id,
            name: "Empty".into(),
        },
    };
    harness.state_mut().open_saved_query_sql(target);
    harness.run_steps(1);
    finish_reads(harness);
    sql(harness, PARKED);

    assert!(harness.state().state.saved_query_sql_dirty());
    (
        harness.state().state.active_object().unwrap().id,
        harness.state().state.saved_query_sql().unwrap().2,
    )
}

#[test]
fn qbe_delete_cancel_no_yes_preserves_querydefs_and_parked_owner() {
    for explicit in [false, true] {
        let source = writable::source();
        let expected = canonical_native17_creation::deleted_items_rows(&source.before, &[1]);
        let (_directory, path, before, mut harness) = opened(source.before);
        let (parked_id, parked_epoch) = parked(&mut harness);
        scratch(&mut harness);
        sql(&mut harness, "SELECT 99 AS Previous");
        run(&mut harness);
        let previous = harness
            .state()
            .state
            .query_data
            .as_ref()
            .unwrap()
            .rows
            .as_ptr();

        let authored = if explicit {
            "PARAMETERS [Chosen] LONG; DELETE [Items].* FROM [Items] WHERE [Items].[Id]=[Chosen]"
        } else {
            "DELETE FROM [Items] WHERE [Items].[Id]=2"
        };
        sql(&mut harness, authored);
        design(&mut harness);

        let old = harness.state().state.active_object().unwrap();
        // An independent model oracle detects loss across both real action
        // lifetimes and the subsequent source/document rebind.
        let draft = harness.state().state.query_design_draft().unwrap().clone();
        assert_eq!(draft.operation, DesignOperation::Delete);
        assert_eq!(
            draft.delete_target_mode,
            if explicit {
                DesignDeleteTargetMode::Explicit
            } else {
                DesignDeleteTargetMode::Global
            }
        );
        assert_eq!(
            draft
                .columns
                .iter()
                .filter(|column| column.delete_role == DesignDeleteRole::From)
                .count(),
            usize::from(explicit)
        );
        assert_image(&fs::read(&path).unwrap(), &before);

        if explicit {
            run(&mut harness);
            assert!(harness.state().query_parameters.is_some());
            harness
                .get_by_role_and_label(Role::Button, "Cancel")
                .click_accesskit();
            harness.run_steps(2);
            assert!(harness.state().query_parameters.is_none());
            assert!(harness.state().editing.query_action_review.is_none());
            assert!(!harness.state().editing.has_save());
            assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
            assert_image(&fs::read(&path).unwrap(), &before);
        }

        for accept in [false, true] {
            run(&mut harness);
            if explicit {
                assert!(harness.state().query_parameters.is_some());
                confirm_parameter(&mut harness, "Chosen", "2");
                finish_reads(&mut harness);
            }
            let review_id = match harness.state().editing.query_action_review.as_ref() {
                Some((id, ReviewedAction::Delete(_))) => *id,
                _ => panic!("actual QBE Run must issue a typed DELETE review"),
            };
            assert!(!harness.state().editing.has_save());
            assert_image(&fs::read(&path).unwrap(), &before);
            assert!(!journal_path(&path).exists());
            assert_eq!(
                harness
                    .state()
                    .state
                    .query_data
                    .as_ref()
                    .unwrap()
                    .rows
                    .as_ptr(),
                previous
            );
            harness
                .get_by_role_and_label(Role::Button, if accept { "Yes" } else { "No" })
                .click_accesskit();
            harness.run_steps(2);
            if !accept {
                harness.state_mut().apply_query_action(review_id);
                harness.run_steps(1);
                assert!(harness.state().editing.query_action_review.is_none());
                assert!(!harness.state().editing.has_save());
                assert!(!journal_path(&path).exists());
                assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
                assert_eq!(harness.state().state.active_object().as_ref(), Some(&old));
                assert_image(&fs::read(&path).unwrap(), &before);
                continue;
            }

            let report = finish_save(&mut harness);
            assert!(matches!(report.outcome, SaveOutcome::Saved { receipt }
                if receipt.matched_rows == Some(1) && receipt.changed_rows == Some(1)
                && receipt.schema_change.is_none() && receipt.query_change.is_none()));
            assert!(harness.state().editing.has_save());
            assert_image(&fs::read(&path).unwrap(), &expected);
            harness
                .get_by_role_and_label(Role::Button, "Close")
                .click_accesskit();
            harness.run_steps(1);
            // This is the ordinary row-action ACK/fresh Open route. It does
            // not fabricate a QueryDef replacement or creation witness.
            finish_reads(&mut harness);
            assert!(!harness.state().editing.has_save());
            assert!(!harness.state().state.query_action_dialog_open());
            assert!(!journal_path(&path).exists());
        }

        let fresh = harness.state().state.active_object().unwrap();
        assert_eq!(fresh.id, old.id);
        assert_eq!(fresh.target.kind, ObjectKind::Sql);
        assert!(fresh.target.document_revision > old.target.document_revision);
        assert!(!harness.state().state.object_tab_is_current(&old));
        assert_eq!(
            harness.state().state.query_design_request().unwrap().tab,
            fresh
        );
        assert_eq!(harness.state().state.query_design_draft(), Some(&draft));
        harness.get_by_role_and_label(Role::Label, "Delete:");
        assert!(harness.state().state.query_data.is_none());
        assert_image(&fs::read(&path).unwrap(), &expected);

        let parked = harness
            .state()
            .state
            .object_tabs()
            .into_iter()
            .find(|tab| tab.id == parked_id)
            .unwrap();
        harness.state_mut().activate_object(parked);
        finish_reads(&mut harness);
        let (_, proposed, epoch, _) = harness.state().state.saved_query_sql().unwrap();
        assert_eq!((proposed, epoch), (PARKED, parked_epoch));
        assert!(harness.state().state.saved_query_sql_dirty());
        assert_image(&fs::read(&path).unwrap(), &expected);
        assert!(!journal_path(&path).exists());
    }
}
