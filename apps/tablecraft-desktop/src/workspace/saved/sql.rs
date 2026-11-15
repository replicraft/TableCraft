//! Inert SQL inspection: runtime owns reconstruction and edit qualification.
use super::runtime_target;
use crate::workspace::request_read;
use crate::workspace::{Desktop, PendingOperation};
use tablecraft_runtime::{Command, QuerySqlDraft, QuerySqlEligibility};
use tablecraft_ui::{
    ObjectKind, ObjectTarget, SavedQuerySqlCloseDecision, SavedQuerySqlCloseResult,
    SavedQuerySqlEligibility, SavedQuerySqlView, SavedQueryTarget,
};

impl Desktop {
    pub(in crate::workspace) fn open_saved_query_sql(&mut self, target: ObjectTarget) {
        if self.editing.has_save()
            || !self.state.can_open_saved_query_sql(&target)
            || !self.reserve_filter_parking()
        {
            return;
        }
        let filter = self.take_active_filter();
        let Some(open) = self.state.prepare_object_open(target) else {
            self.filter = filter.map(|filter| filter.handle);
            return;
        };
        self.park_filter(filter);
        self.bind_active_filter();
        let ObjectKind::SavedQuery { object_id, name } = open.tab.target.kind else {
            return;
        };
        let target = SavedQueryTarget {
            document_revision: open.tab.target.document_revision,
            object_id,
            name,
        };
        match self.state.begin_saved_query_sql_view(&target) {
            Some(SavedQuerySqlView::Inspect) => self.inspect_saved_query_sql(target),
            Some(SavedQuerySqlView::Build {
                request,
                draft,
                completion,
            }) => {
                self.build_query_design(request, draft, completion);
            }
            None => {}
        }
    }

    pub(in crate::workspace) fn finish_saved_query_sql_close(
        &mut self,
        result: SavedQuerySqlCloseResult,
        context: &egui::Context,
    ) {
        match result.decision {
            SavedQuerySqlCloseDecision::Discard => {
                self.close_object(result.tab);
                self.resume_table_draft_action(context);
            }
            SavedQuerySqlCloseDecision::Cancel => self.cancel_table_draft_action(),
            SavedQuerySqlCloseDecision::Save => {
                if let Some(request) = result.request {
                    self.save_query_definition_for_close(request);
                } else {
                    self.cancel_table_draft_action();
                }
            }
        }
    }

    pub(in crate::workspace) fn inspect_saved_query_sql(&mut self, target: SavedQueryTarget) {
        if self.editing.has_save() {
            return;
        }

        let semantic_refresh = self.state.saved_query_sql_needs_semantic_refresh();
        let command = if semantic_refresh {
            let Some(original_sql) = self.state.capture_saved_query_sql_refresh_original() else {
                return;
            };
            Command::InspectRestoredQuerySqlDraft {
                target: runtime_target(&target),
                original_sql,
            }
        } else {
            Command::InspectQuerySqlDraft {
                target: runtime_target(&target),
            }
        };
        let Some(request_id) = request_read(command, &self.worker, &mut self.state) else {
            self.read_request_rejected();
            return;
        };
        let request = if semantic_refresh {
            self.state
                .begin_saved_query_sql_refresh_inspection(target, request_id)
        } else if self
            .state
            .saved_query_sql_needs_created_eligibility_inspection()
        {
            self.state
                .begin_created_query_eligibility_inspection(target, request_id)
        } else {
            self.state
                .begin_saved_query_sql_inspection(target, request_id)
        };
        let Some(request) = request else {
            self.worker.cancel();
            return;
        };

        self.generation = request_id;
        self.pending = PendingOperation::SavedSqlInspection {
            request_id,
            request,
        };
        self.state.busy = true;
    }

    pub(in crate::workspace) fn publish_restored_query_sql(
        &mut self,
        request_id: u64,
        draft: QuerySqlDraft,
        baseline_matches: bool,
    ) {
        let PendingOperation::SavedSqlInspection {
            request_id: expected,
            request,
        } = &self.pending
        else {
            return;
        };
        if *expected != request_id || draft.target != runtime_target(&request.target) {
            return;
        }
        let eligibility = match draft.eligibility {
            QuerySqlEligibility::QualifiedExpressionSelect => {
                SavedQuerySqlEligibility::QualifiedExpressionSelect
            }
            QuerySqlEligibility::QualifiedSelect => SavedQuerySqlEligibility::QualifiedSelect,
            QuerySqlEligibility::Unavailable => SavedQuerySqlEligibility::Unavailable,
        };
        self.state.set_saved_query_sql_refresh_inspection(
            request_id,
            request,
            draft.sql,
            eligibility,
            baseline_matches,
        );
    }

    pub(in crate::workspace) fn publish_saved_query_sql(
        &mut self,
        request_id: u64,
        draft: QuerySqlDraft,
    ) {
        let PendingOperation::SavedSqlInspection {
            request_id: expected,
            request,
        } = &self.pending
        else {
            return;
        };
        if *expected != request_id || draft.target != runtime_target(&request.target) {
            return;
        }

        let eligibility = match draft.eligibility {
            QuerySqlEligibility::QualifiedExpressionSelect => {
                SavedQuerySqlEligibility::QualifiedExpressionSelect
            }
            QuerySqlEligibility::QualifiedSelect => SavedQuerySqlEligibility::QualifiedSelect,
            QuerySqlEligibility::Unavailable => SavedQuerySqlEligibility::Unavailable,
        };
        self.state
            .set_saved_query_sql_inspection(request_id, request, draft.sql, eligibility);
    }
}

#[cfg(test)]
mod tests;
