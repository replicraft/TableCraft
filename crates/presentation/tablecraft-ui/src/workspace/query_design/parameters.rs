//! Design Run shares issued parameter acquisition while retaining its draft origin.
use super::{PendingKind, QueryDesignRequest};
use crate::workspace::State;
use tablecraft_builders::query::DesignOperation;

impl State {
    fn query_design_parameter_view_current(&self) -> bool {
        let Some(session) = self.query_design.session.as_ref() else {
            return false;
        };
        if session.draft.operation == DesignOperation::Select {
            return self.query_design_owned_results_visible();
        }
        let text_revision = if self.saved_query.active {
            self.saved_query_sql().map(|(_, _, revision, _)| revision)
        } else {
            self.query_sql_revision()
        };
        session.mode.owns_design()
            && session.submitted.as_ref().is_some_and(|submitted| {
                Some(submitted.text_revision) == text_revision
                    && submitted.draft.as_ref() == &session.draft
            })
    }

    pub(in crate::workspace) fn query_design_parameter_origin(&self) -> Option<QueryDesignRequest> {
        if self.query_design.has_unresolved_field_inputs()
            || !self.query_design_parameter_view_current()
            || !self.query_design_ready()
        {
            return None;
        }
        self.query_design_request()
    }

    pub(in crate::workspace) fn query_design_parameter_origin_current(
        &self,
        origin: &QueryDesignRequest,
    ) -> bool {
        !self.query_design.has_unresolved_field_inputs()
            && self.query_design_parameter_view_current()
            && self.query_design_request().as_ref() == Some(origin)
    }

    pub(in crate::workspace) fn begin_query_design_parameter_run(
        &mut self,
        request_id: u64,
        sql: String,
    ) -> bool {
        if self
            .query_design_draft()
            .is_none_or(|draft| draft.operation != DesignOperation::Select)
            || request_id == 0
            || self.query_design_sql() != Some(sql.as_str())
            || !self.admit_object_bytes(Some(sql.capacity()))
        {
            return false;
        }
        let Some(request) = self.query_design_parameter_origin() else {
            return false;
        };
        self.begin_design_pending(request, request_id, PendingKind::Run { sql });
        true
    }

    pub(in crate::workspace) fn query_design_run_request_id(&self) -> Option<u64> {
        let pending = self.query_design.session.as_ref()?.pending.as_ref()?;
        matches!(pending.kind, PendingKind::Run { .. }).then_some(pending.id)
    }

    pub(in crate::workspace) fn clear_query_design_parameter_run(&mut self) {
        if self.query_design_run_request_id().is_some()
            && let Some(session) = self.query_design.session.as_mut()
        {
            session.pending = None;
        }
    }
}

#[cfg(test)]
mod tests;
