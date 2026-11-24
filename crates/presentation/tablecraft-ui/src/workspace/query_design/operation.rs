//! Switching query kind preserves dormant SELECT choices and authored assignment text.
use crate::workspace::State;
use tablecraft_builders::query::{DesignOperation, set_operation, validate_operation};

#[derive(Default)]
pub(super) struct Qualification {
    update: Option<(u64, bool)>,
    delete: Option<(u64, bool)>,
}

impl Qualification {
    fn get(&self, revision: u64, operation: DesignOperation) -> Option<bool> {
        let cached = match operation {
            DesignOperation::Select => return Some(true),
            DesignOperation::Update => self.update,
            DesignOperation::Delete => self.delete,
        };
        cached.and_then(|(captured, available)| (captured == revision).then_some(available))
    }

    fn set(&mut self, revision: u64, operation: DesignOperation, available: bool) {
        let slot = match operation {
            DesignOperation::Select => return,
            DesignOperation::Update => &mut self.update,
            DesignOperation::Delete => &mut self.delete,
        };
        *slot = Some((revision, available));
    }
}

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
        if let Some(available) = session
            .operation_qualification
            .get(session.revision, operation)
        {
            return available;
        }
        // Parse bounded editable expressions once per revision for truthful
        // disabled controls. The consuming switch validates afresh below.
        let available = validate_operation(&session.draft, operation).is_ok();
        session
            .operation_qualification
            .set(session.revision, operation, available);
        available
    }

    pub(super) fn set_query_design_operation(&mut self, operation: DesignOperation) -> bool {
        if !self.can_set_query_design_operation(operation) {
            return false;
        }
        let Some(session) = self.query_design.session.as_mut() else {
            return false;
        };
        if session.draft.operation == operation {
            return true;
        }
        let Some(revision) = session.revision.checked_add(1) else {
            session.error = Some(self.localizer.text("qbe-limit"));
            return false;
        };
        let previous = session.draft.operation;
        if set_operation(&mut session.draft, operation).is_err() {
            return false;
        }
        if previous == DesignOperation::Select && operation == DesignOperation::Delete {
            session
                .field_inputs
                .convert_delete_baselines(&session.draft);
        }
        session.revision = revision;
        session.error = None;
        true
    }
}

#[cfg(test)]
mod tests;
