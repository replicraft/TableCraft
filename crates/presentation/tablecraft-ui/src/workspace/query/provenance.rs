//! Submitted text and result provenance are presentation-owned, never executable authority.
use crate::workspace::objects::memory::SHARED_TEXT_CONTROL_BYTES;
use crate::workspace::{Data, ObjectKind, ObjectTab, State};
use std::sync::Arc;

#[derive(Default)]
pub(in crate::workspace) enum ResultOrigin {
    #[default]
    Unknown,
    Sql(String),
    Design(String),
}

impl ResultOrigin {
    pub(in crate::workspace) fn retained_bytes(&self) -> usize {
        match self {
            Self::Unknown => 0,
            Self::Sql(sql) | Self::Design(sql) => sql.capacity(),
        }
    }
}

pub(in crate::workspace) struct PendingSql {
    pub(in crate::workspace) sql: String,
    request_id: u64,
    object: ObjectTab,
}

impl State {
    fn source_bound_sql_object(&self) -> Option<ObjectTab> {
        self.active_object().filter(|object| {
            object.target.kind == ObjectKind::Sql
                && self.database.as_ref().is_some_and(|database| {
                    object.target.document_revision == database.document_revision
                })
        })
    }

    /// Checked edit witness for scratch inspection and parameter acquisition.
    /// Executed-result provenance retains its separate submitted-SQL contract.
    pub fn query_sql_revision(&self) -> Option<u64> {
        self.query_sql_revision
            .checked_add(1)
            .map(|_| self.query_sql_revision)
    }

    /// A text witness is current only for a source-bound scratch object.
    /// Callers additionally retain their exact tab/document/publication identity.
    pub fn query_sql_witness_current(&self, revision: u64, sql: &str) -> bool {
        self.query_sql_revision() == Some(revision)
            && self.source_bound_sql_object().is_some()
            && self.sql == sql
    }

    /// Replace the global scratch draft without changing prior result ownership.
    /// Identical text is a no-op; exhausted revisions refuse before mutation.
    pub fn replace_query_sql(&mut self, sql: String) -> bool {
        if self.sql == sql {
            return true;
        }
        let Some(revision) = self.query_sql_revision.checked_add(1) else {
            return false;
        };
        self.clear_query_parameter_acquisition();
        self.close_query_action();
        self.sql = sql;
        self.query_sql_revision = revision;
        true
    }

    pub(super) fn record_query_sql_edit(&mut self) -> bool {
        let Some(revision) = self.query_sql_revision.checked_add(1) else {
            return false;
        };
        self.clear_query_parameter_acquisition();
        self.close_query_action();
        self.query_sql_revision = revision;
        true
    }

    fn reserve_query_sql(&mut self, bytes: usize, copies: usize) -> Option<String> {
        let saved_action = self.saved_query_sql_action_origin().is_some();
        let owner = self.source_bound_sql_object().is_some()
            || self.query_design_request().is_some()
            || saved_action;
        if !owner || (self.query_sql_revision().is_none() && !saved_action) {
            self.error = Some(self.localizer.text("objects-open-refused"));
            return None;
        }
        if !self.admit_object_bytes(bytes.checked_mul(copies)) {
            return None;
        }
        let mut captured = String::new();
        if captured.try_reserve_exact(bytes).is_err() {
            self.error = Some(self.localizer.text("objects-memory-limit"));
            return None;
        }
        self.admit_object_bytes(captured.capacity().checked_mul(copies))
            .then_some(captured)
    }

    /// Capture caller-owned submitted SQL under retained UI limits.
    pub fn capture_query_sql(&mut self, sql: &str) -> Option<String> {
        let mut captured = self.reserve_query_sql(sql.len(), 1)?;
        captured.push_str(sql);
        Some(captured)
    }

    /// Preflight the GUI command copy and pending witness before cloning a draft.
    pub fn capture_query_draft(&mut self) -> Option<String> {
        let length = self.query_design_sql().map_or(self.sql.len(), str::len);
        let mut captured = self.reserve_query_sql(length, 2)?;
        captured.push_str(self.query_design_sql().unwrap_or(&self.sql));
        Some(captured)
    }

    /// The issued acquisition and worker share one immutable saved SQL payload.
    /// Legacy generic inspection still owns its separate String request.
    pub fn capture_query_parameter_draft(&mut self) -> Option<Arc<String>> {
        let copies = if self.saved_query_sql_action_origin().is_some() {
            1
        } else {
            2
        };
        let length = self.query_design_sql().map_or(self.sql.len(), str::len);
        let mut captured = self.reserve_query_sql(length, copies)?;
        // NO_CLONE: The mutable editor can change after dispatch; acquisition
        // and Runtime share this immutable submitted snapshot across threads.
        captured.push_str(self.query_design_sql().unwrap_or(&self.sql));
        let bytes = captured
            .capacity()
            .checked_mul(copies)?
            .checked_add(SHARED_TEXT_CONTROL_BYTES)?;
        if !self.admit_object_bytes(Some(bytes)) {
            return None;
        }
        Some(Arc::new(captured))
    }

    /// Associate submitted text with this exact source-bound SQL object.
    pub fn begin_query_run(&mut self, request_id: u64, sql: String) -> bool {
        let Some(object) = self.source_bound_sql_object().filter(|_| request_id != 0) else {
            self.error = Some(self.localizer.text("objects-open-refused"));
            return false;
        };
        if self.query_sql_revision().is_none() || !self.admit_object_bytes(Some(sql.capacity())) {
            return false;
        }
        self.query_pending = Some(PendingSql {
            sql,
            request_id,
            object,
        });
        true
    }

    /// Superseding/cancelling work releases only its unpublished SQL witness.
    pub fn clear_query_run(&mut self) {
        self.query_pending = None;
        self.clear_query_design_parameter_run();
    }

    pub fn set_query_run_data(&mut self, request_id: u64, data: Data) -> bool {
        if let Some(expected) = self.query_design_run_request_id() {
            return expected == request_id && self.set_query_design_results(request_id, data);
        }
        let current = self.query_pending.as_ref().is_some_and(|pending| {
            pending.request_id == request_id
                && self.active_object().as_ref() == Some(&pending.object)
                && self.database.as_ref().is_some_and(|database| {
                    pending.object.target.document_revision == database.document_revision
                })
        });
        if !current {
            return false;
        }
        let pending = self.query_pending.take().expect("matching scratch run");
        self.set_query_data(Some(pending.sql), data)
    }

    /// Unknown-origin results never assert equivalence to the editable draft.
    pub fn query_results_previous(&self) -> bool {
        self.query_data.is_some()
            && match &self.query_result {
                ResultOrigin::Unknown => true,
                ResultOrigin::Sql(sql) | ResultOrigin::Design(sql) => {
                    self.query_design_sql().unwrap_or(&self.sql) != sql
                        || self.busy
                        || self.query_pending.is_some()
                        || self.query_parameters.is_some()
                        || self.error.is_some()
                        || (matches!(self.query_result, ResultOrigin::Design(_))
                            && self.query_design_results_previous())
                }
            }
    }
}
