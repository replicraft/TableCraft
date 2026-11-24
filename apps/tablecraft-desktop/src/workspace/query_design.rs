//! Query-design requests bridge shared editor state to headless runtime services.
use super::{Desktop, PendingOperation};
use crate::workspace::request_read;
use std::sync::Arc;
use tablecraft_builders::query::{BuiltQueryDesign, DesignTableMetadata, QueryDesignDraft};
use tablecraft_runtime::{self as runtime, Command, QueryRunOptions};
use tablecraft_ui::{
    QueryDesignCompletion, QueryDesignRequest, QueryDesignSource, QueryDesignSourceAvailability,
    QueryDesignSourceUnavailable, SavedQueryTarget,
};

impl Desktop {
    pub(super) fn describe_query_design(
        &mut self,
        request: QueryDesignRequest,
        source: Arc<QueryDesignSource>,
    ) {
        if self.editing.has_save() || !self.state.can_describe_query_design(&request, &source) {
            return;
        }
        let Some(request_id) = request_read(
            Command::DescribeQueryDesign {
                target: native_target(&request),
                source: runtime_source(&source),
            },
            &self.worker,
            &mut self.state,
        ) else {
            self.read_request_rejected();
            return;
        };
        // NO_CLONE: Shared pending and host retain the exact request while the
        // source selector itself shares immutable identity across those owners.
        if !self.state.begin_query_design_description(
            request.clone(),
            Arc::clone(&source),
            request_id,
        ) {
            self.worker.cancel();
            return;
        }
        self.generation = request_id;
        self.pending = PendingOperation::QueryDesignDescribe {
            request_id,
            request,
            source,
        };
        self.state.busy = true;
    }

    pub(super) fn build_query_design(
        &mut self,
        request: QueryDesignRequest,
        draft: Arc<QueryDesignDraft>,
        completion: QueryDesignCompletion,
    ) -> bool {
        if self.editing.has_save()
            || !self
                .state
                .can_build_query_design(&request, &draft, completion)
        {
            return false;
        }
        let Some(request_id) = request_read(
            Command::BuildQueryDesign {
                target: native_target(&request),
                // NO_CLONE: UI pending and the worker retain the same immutable submitted draft;
                // Arc shares its vectors/text instead of repeating the editor's deep
                // copy.
                draft: Arc::clone(&draft),
            },
            &self.worker,
            &mut self.state,
        ) else {
            self.read_request_rejected();
            return false;
        };
        // NO_CLONE: The shared pending QBE build and desktop pending operation each own the exact
        // object/publication/draft-revision witness.
        if !self
            .state
            .begin_query_design_build(request.clone(), draft, completion, request_id)
        {
            self.worker.cancel();
            return false;
        }
        self.generation = request_id;
        self.pending = PendingOperation::QueryDesignBuild {
            request_id,
            request,
            options: self.read_query_options(),
        };
        self.state.busy = true;
        true
    }

    pub(super) fn import_query_design(&mut self, request: QueryDesignRequest, sql: String) {
        if self.editing.has_save() || !self.state.can_import_query_design(&request, &sql) {
            return;
        }
        let Some(request_id) = request_read(
            Command::ImportQueryDesign {
                target: native_target(&request),
                // NO_CLONE: Runtime import owns SQL while UI pending import stores the exact
                // submitted SQL; unsupported imports must preserve the prior
                // draft/results.
                sql: sql.clone(),
            },
            &self.worker,
            &mut self.state,
        ) else {
            self.read_request_rejected();
            return;
        };
        // NO_CLONE: Shared pending import and desktop pending reply validator each retain the exact
        // design request identity.
        if !self
            .state
            .begin_query_design_import(request.clone(), sql, request_id)
        {
            self.worker.cancel();
            return;
        }
        self.generation = request_id;
        self.pending = PendingOperation::QueryDesignImport {
            request_id,
            request,
        };
        self.state.busy = true;
    }

    pub(super) fn cancel_query_design(&mut self, request_id: u64) {
        let design_operation = matches!(
            self.pending,
            PendingOperation::QueryDesignDescribe { request_id: expected, .. }
                | PendingOperation::QueryDesignBuild { request_id: expected, .. }
                | PendingOperation::QueryDesignImport { request_id: expected, .. }
                if expected == request_id
        );
        let design_run = matches!(self.pending, PendingOperation::Query { request_id: expected }
            if expected == request_id)
            && self.state.query_design_request_id() == Some(request_id);
        if (design_operation || design_run) && self.state.cancel_query_design(request_id) {
            self.worker.cancel();
            self.state.busy = false;
        }
    }

    pub(super) fn publish_query_design_source(
        &mut self,
        request_id: u64,
        target: runtime::QueryDesignTarget,
        source: runtime::QueryDesignSource,
        availability: runtime::QueryDesignSourceAvailability,
    ) {
        let PendingOperation::QueryDesignDescribe {
            request_id: expected,
            request,
            source: expected_source,
        } = &self.pending
        else {
            return;
        };
        if *expected != request_id {
            return;
        }
        let source = ui_source(source);
        if target.document_revision != request.target.document_revision
            || expected_source.as_ref() != &source
            || !self.state.set_query_design_source(
                request_id,
                &source,
                ui_availability(availability),
            )
        {
            self.state
                .fail_query_design(request_id, self.state.localizer.text("qbe-invalid-result"));
        }
    }

    pub(super) fn publish_query_design_built(
        &mut self,
        request_id: u64,
        target: runtime::QueryDesignTarget,
        built: BuiltQueryDesign,
        metadata: Vec<DesignTableMetadata>,
    ) {
        let (expected, request, options) = match &self.pending {
            PendingOperation::QueryDesignBuild {
                request_id,
                request,
                options,
            } => (*request_id, request, *options),
            PendingOperation::QueryDesignImport {
                request_id,
                request,
            } => (*request_id, request, self.read_query_options()),
            _ => return,
        };
        if expected != request_id {
            return;
        }
        if target.document_revision != request.target.document_revision {
            self.state
                .fail_query_design(request_id, self.state.localizer.text("qbe-invalid-result"));
            return;
        }
        match self
            .state
            .set_query_design_built(request_id, built, metadata)
        {
            Some(QueryDesignCompletion::Run) => self.run_query_design(options),
            Some(QueryDesignCompletion::ShowSql | QueryDesignCompletion::Save) => {}
            Some(QueryDesignCompletion::SaveExisting) => {
                if let Some(request) = self.state.saved_query_sql_review_request() {
                    self.save_query_definition(request);
                } else {
                    self.state.cancel_query_design_close();
                    self.state.error = Some(self.state.localizer.text("objects-open-refused"));
                }
            }
            None => self
                .state
                .fail_query_design(request_id, self.state.localizer.text("qbe-invalid-result")),
        }
    }

    fn run_query_design(&mut self, options: QueryRunOptions) {
        // A completed Build supplies SQL and its exact Design owner. Parameter
        // acquisition and execution use the same issued runtime services as SQL
        // View while the shared UI retains Design result provenance.
        self.inspect_query_parameters_with_options(options);
    }
}

fn runtime_source(source: &QueryDesignSource) -> runtime::QueryDesignSource {
    // NO_CLONE: Runtime's worker DTO owns names independently of the UI's
    // nominal DTO and pending selector. Borrowing cannot cross this thread/API
    // boundary; the UI selector stays shared rather than copying its snapshots.
    match source {
        QueryDesignSource::TableName(name) => runtime::QueryDesignSource::TableName(name.clone()),
        QueryDesignSource::SavedQuery(target) => {
            runtime::QueryDesignSource::SavedQuery(runtime::SavedQueryTarget {
                document_revision: target.document_revision,
                object_id: target.object_id,
                name: target.name.clone(),
            })
        }
    }
}

fn ui_source(source: runtime::QueryDesignSource) -> QueryDesignSource {
    match source {
        runtime::QueryDesignSource::TableName(name) => QueryDesignSource::TableName(name),
        runtime::QueryDesignSource::SavedQuery(target) => {
            QueryDesignSource::SavedQuery(SavedQueryTarget {
                document_revision: target.document_revision,
                object_id: target.object_id,
                name: target.name,
            })
        }
    }
}

fn ui_availability(
    availability: runtime::QueryDesignSourceAvailability,
) -> QueryDesignSourceAvailability {
    match availability {
        runtime::QueryDesignSourceAvailability::Available(metadata) => {
            QueryDesignSourceAvailability::Available(metadata)
        }
        runtime::QueryDesignSourceAvailability::Unavailable(reason) => {
            QueryDesignSourceAvailability::Unavailable(match reason {
                runtime::QueryDesignSourceUnavailable::Unsupported => {
                    QueryDesignSourceUnavailable::Unsupported
                }
                runtime::QueryDesignSourceUnavailable::Parameters => {
                    QueryDesignSourceUnavailable::Parameters
                }
                runtime::QueryDesignSourceUnavailable::NeedsSchemaDiscovery => {
                    QueryDesignSourceUnavailable::NeedsSchemaDiscovery
                }
            })
        }
    }
}

fn native_target(request: &QueryDesignRequest) -> runtime::QueryDesignTarget {
    runtime::QueryDesignTarget {
        document_revision: request.target.document_revision,
    }
}

#[cfg(test)]
pub(in crate::workspace) mod tests;
