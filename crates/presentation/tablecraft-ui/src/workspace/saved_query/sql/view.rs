//! Explicit stored SQL View binds presentation without a retrieval inspection.
use crate::workspace::{
    Action, DocumentView, ObjectKind, ObjectTarget, QueryDesignCompletion, QueryDesignRequest,
    State, query::parameters::copy_text, saved_query::SavedQueryTarget,
};

use crate::workspace::objects::memory::SHARED_TEXT_CONTROL_BYTES;
use std::sync::Arc;
use tablecraft_builders::query::QueryDesignDraft;

/// Exact next effect of opening SQL View on the activated saved owner.
pub enum SavedQuerySqlView {
    /// Read actual stored syntax through the separate inert inspection service.
    Inspect,
    /// Build the current typed model through its existing checked runtime route.
    Build {
        /// Exact document/object/text/draft revision selected by the QBE owner.
        request: QueryDesignRequest,
        /// Paid immutable snapshot consumed by the existing checked Build.
        draft: Arc<QueryDesignDraft>,
        /// Existing ShowSql completion, not a Run or native save instruction.
        completion: QueryDesignCompletion,
    },
}

impl State {
    /// Only an actual guarded creation or native inspection fact selects this route.
    /// An unavailable editor observation or authored SQL cannot invent it.
    pub fn saved_query_uses_inert_sql_view(&self, target: &SavedQueryTarget) -> bool {
        self.saved_sql_target_active(target)
            && self
                .saved_query
                .sql
                .as_ref()
                .is_some_and(|draft| draft.target == *target && draft.is_update())
    }

    /// Source-bound SQL epoch for an explicitly selected saved UPDATE action.
    /// Merely being an unavailable SQL editor cannot select this route.
    pub fn saved_query_sql_action_origin(&self) -> Option<(&SavedQueryTarget, u64)> {
        let draft = self.saved_query.sql.as_ref()?;
        if !self.saved_query_uses_inert_sql_view(&draft.target)
            || self.query_design_visible()
            || self.query_design_results_visible()
            || self.query_design.has_unresolved_field_inputs()
            || draft.dirty()
            || draft.error.is_some()
            || draft.original.is_none()
            || self.saved_query_sql_needs_created_eligibility_inspection()
            || self.saved_query_sql_needs_semantic_refresh()
        {
            return None;
        }
        Some((&draft.target, draft.revision))
    }

    pub(in crate::workspace) fn saved_query_sql_action_ready(&self) -> bool {
        self.saved_query_sql_action_origin().is_some()
            && !self.busy
            && !self.native_mutation_blocked()
            && !self.backstage_visible()
            && self.object_switch_ready()
            && !self.saved_query_sql_pending()
            && !self.parameter_prompt_open()
            && !self.query_action_dialog_open()
    }

    /// Capture only the exact actual saved selector for a genuine Runtime command.
    /// The SQL buffers and both selector copies share one peak admission check.
    #[allow(clippy::ptr_arg)] // Actual SQL capacity is part of retained-memory admission.
    pub fn capture_saved_query_sql_action_owner(
        &mut self,
        sql: &String,
    ) -> Option<(SavedQueryTarget, u64)> {
        let (target, revision) = self.saved_query_sql_action_origin()?;
        if self
            .saved_query_sql()
            .is_none_or(|(_, current, _, _)| current != sql)
        {
            return None;
        }
        let extra = sql
            .capacity()
            .checked_add(SHARED_TEXT_CONTROL_BYTES)?
            .checked_add(target.name.len().checked_mul(2)?)?;
        if !self.admit_object_bytes(Some(extra)) {
            return None;
        }
        let (target, _) = self.saved_query_sql_action_origin()?;
        let document_revision = target.document_revision;
        let object_id = target.object_id;
        // NO_CLONE: Runtime consumes this selector while the saved editor and
        // issued acquisition retain independent immutable target identities.
        let name = copy_text(&target.name)?;
        let extra = sql
            .capacity()
            .checked_add(SHARED_TEXT_CONTROL_BYTES)?
            .checked_add(name.capacity().checked_mul(2)?)?;
        if !self.admit_object_bytes(Some(extra)) {
            return None;
        }
        Some((
            SavedQueryTarget {
                document_revision,
                object_id,
                name,
            },
            revision,
        ))
    }

    /// Select the accepted UPDATE's SQL presentation after exact CloseSave
    /// completion has first had the opportunity to retire its source owner.
    /// This keeps authored text, epoch, typed model and all native authority separate.
    pub fn show_created_query_sql_view(&mut self, target: &SavedQueryTarget) -> bool {
        if self.busy
            || !self.object_switch_ready()
            || !self.saved_query_uses_inert_sql_view(target)
            || !self.query_design.select_created_sql_view()
        {
            return false;
        }
        self.select_view(DocumentView::Query);
        true
    }

    /// Stored SQL inspection never supersedes a visible typed Design model.
    /// Its existing SQL View command must first use the checked Build owner.
    pub fn can_open_saved_query_sql(&self, target: &ObjectTarget) -> bool {
        if !matches!(target.kind, ObjectKind::SavedQuery { .. }) || !self.can_open_object(target) {
            return false;
        }
        self.saved_sql_view_ready_for(target)
    }

    /// Bind an already activated exact saved object for inert SQL inspection.
    /// No parameter declaration readiness, eligibility or result is invented.
    pub fn begin_saved_query_sql_view(
        &mut self,
        target: &SavedQueryTarget,
    ) -> Option<SavedQuerySqlView> {
        if !self.object_switch_ready()
            || !self.can_inspect_saved_query(target)
            || !self.query_design.can_open_sql_view()
            || !self.active_object().is_some_and(|tab| {
                tab.target.document_revision == target.document_revision
                    && matches!(&tab.target.kind, ObjectKind::SavedQuery { object_id, name }
                        if *object_id == target.object_id && name == &target.name)
            })
        {
            return None;
        }
        if let Some(current) = &self.saved_query.target {
            if current != target {
                return None;
            }
        } else {
            // NO_CLONE: The saved editor retains this identity independently of
            // the host's consumed asynchronous request. Mutable registry/command
            // names cannot be borrowed through later object switches or replies.
            let name = copy_text(&target.name)?;
            if !self.admit_object_bytes(Some(name.capacity())) {
                return None;
            }
            self.saved_query.target = Some(SavedQueryTarget {
                document_revision: target.document_revision,
                object_id: target.object_id,
                name,
            });
        }
        if !self.query_design.stored_sql_view_ready() {
            return match self.show_query_design_sql() {
                Some(Action::BuildQueryDesign {
                    request,
                    draft,
                    completion,
                }) => Some(SavedQuerySqlView::Build {
                    request,
                    draft,
                    completion,
                }),
                _ => None,
            };
        }
        self.select_view(DocumentView::Query);
        self.saved_query.active = true;
        self.error = None;
        Some(SavedQuerySqlView::Inspect)
    }
}
