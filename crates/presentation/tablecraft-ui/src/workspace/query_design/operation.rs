//! Switching query kind preserves dormant SELECT choices and authored assignment text.
use crate::workspace::State;
use tablecraft_builders::query::{DesignOperation, validate_totals_off};
use tablecraft_sql::select::SelectPredicate;

impl State {
    pub(super) fn can_set_query_design_operation(&mut self, operation: DesignOperation) -> bool {
        if !self.query_design_ready()
            || !self.query_design_visible()
            || self.query_design.has_unresolved_field_inputs()
        {
            return false;
        }
        if operation == DesignOperation::Select {
            return true;
        }
        let Some(session) = self.query_design.session.as_mut() else {
            return false;
        };
        if session.draft.totals || session.draft.predicate != SelectPredicate::All {
            return false;
        }
        if let Some((revision, available)) = session.update_qualification
            && revision == session.revision
        {
            return available;
        }
        // Parse bounded editable expressions once per revision for truthful
        // disabled controls. The consuming switch validates afresh below.
        let available = validate_totals_off(&session.draft).is_ok();
        session.update_qualification = Some((session.revision, available));
        available
    }

    pub(super) fn set_query_design_operation(&mut self, operation: DesignOperation) -> bool {
        if !self.can_set_query_design_operation(operation) {
            return false;
        }
        let Some(session) = self.query_design.session.as_mut() else {
            return false;
        };
        if operation == DesignOperation::Update && validate_totals_off(&session.draft).is_err() {
            return false;
        }
        if session.draft.operation == operation {
            return true;
        }
        let Some(revision) = session.revision.checked_add(1) else {
            session.error = Some(self.localizer.text("qbe-limit"));
            return false;
        };
        session.draft.operation = operation;
        session.revision = revision;
        session.error = None;
        true
    }
}

#[cfg(test)]
mod tests;
