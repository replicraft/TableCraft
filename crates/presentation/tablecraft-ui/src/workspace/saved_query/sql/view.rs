//! Explicit stored SQL View binds presentation without a retrieval inspection.
use crate::workspace::{
    Action, DocumentView, ObjectKind, ObjectTarget, QueryDesignCompletion, QueryDesignRequest,
    State, query::parameters::copy_text, saved_query::SavedQueryTarget,
};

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
    /// Only the actual acknowledged creation fact selects this inert route.
    /// An unavailable editor observation or authored SQL cannot invent it.
    pub fn saved_query_uses_inert_sql_view(&self, target: &SavedQueryTarget) -> bool {
        self.saved_sql_target_active(target)
            && self
                .saved_query
                .sql
                .as_ref()
                .is_some_and(|draft| draft.target == *target && draft.is_created_update())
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
