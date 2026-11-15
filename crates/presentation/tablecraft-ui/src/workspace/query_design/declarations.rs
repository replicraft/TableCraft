//! Source-bound parameter declarations are a transactional Design editor.
mod editor;
mod rows;
mod types;

use super::{QueryDesignRequest, retention};
use crate::workspace::{State, objects::memory::Counter};
use rows::Row;
use std::sync::{Arc, atomic::AtomicUsize};
use tablecraft_builders::query::{
    MAX_DESIGN_TEXT_BYTES, QueryDesignError, parameter_from_cells, parameter_text_bytes,
};
use tablecraft_sql::{ParseErrorKind, ParseLimits};

const TEXT_CONTROL_BYTES: usize = size_of::<(AtomicUsize, AtomicUsize)>() + align_of::<String>();

pub(super) struct Editor {
    owner: Option<QueryDesignRequest>,
    rows: Vec<Row>,
    pub(super) focus_requested: bool,
    problem: Option<Problem>,
}

#[derive(Clone, Copy)]
pub(super) enum Problem {
    Invalid,
    Limit,
}

#[derive(Clone, Copy)]
enum Cell {
    Name,
    DataType,
}

struct Edit {
    row: usize,
    cell: Cell,
    text: String,
}

impl State {
    pub(in crate::workspace) fn query_design_declarations_open(&self) -> bool {
        self.query_design
            .session
            .as_ref()
            .is_some_and(|session| session.declarations.is_some())
    }

    fn declarations_current(&self) -> bool {
        let Some(owner) = self
            .query_design
            .session
            .as_ref()
            .and_then(|session| session.declarations.as_ref())
            .and_then(|editor| editor.owner.as_ref())
        else {
            return false;
        };
        self.query_design_visible()
            && self.declarations_presentation_ready()
            && self.query_design_request().as_ref() == Some(owner)
    }

    fn declarations_presentation_ready(&self) -> bool {
        self.query_design_source_ready() && self.object_switch_ready_without_saved_field_name()
    }

    pub(super) fn can_edit_query_design_declarations(&self) -> bool {
        self.query_design_ready()
            && self.declarations_presentation_ready()
            && self.query_design_visible()
            && !self.native_mutation_blocked()
            && !self.query_design_dialog_open()
            && !self.query_design.has_unresolved_field_inputs()
    }

    pub(super) fn begin_query_design_declarations(&mut self) -> bool {
        if !self.can_edit_query_design_declarations() {
            return false;
        }
        let Some(owner) = self.query_design_request() else {
            return false;
        };
        let Some(session) = &self.query_design.session else {
            return false;
        };
        let Ok(rows) = Editor::rows(&session.draft.parameters) else {
            return false;
        };
        let editor = Editor {
            owner: Some(owner),
            rows,
            focus_requested: false,
            problem: None,
        };
        if !self.declaration_text_fits(editor.text_bytes())
            || !self.admit_object_bytes(editor.heap_bytes())
        {
            return false;
        }
        let Some(session) = self.query_design.session.as_mut() else {
            return false;
        };
        session.declarations = Some(editor);
        true
    }

    fn declaration_text_fits(&self, candidate: Option<usize>) -> bool {
        let Some(session) = &self.query_design.session else {
            return false;
        };
        let Ok(model) = parameter_text_bytes(&session.draft.parameters) else {
            return false;
        };
        let Ok(current) = session.editable_bytes(&session.draft) else {
            return false;
        };
        let Some(raw) = session
            .declarations
            .as_ref()
            .map_or(Some(0), Editor::text_bytes)
        else {
            return false;
        };
        current
            .checked_sub(raw.max(model))
            .and_then(|bytes| bytes.checked_add(candidate?.max(model)))
            .is_some_and(|bytes| bytes <= MAX_DESIGN_TEXT_BYTES)
    }

    fn declaration_problem(&mut self, problem: Problem) {
        if let Some(editor) = self
            .query_design
            .session
            .as_mut()
            .and_then(|session| session.declarations.as_mut())
        {
            editor.problem = Some(problem);
        }
    }

    fn edit_query_design_declaration(&mut self, edit: Edit) -> bool {
        let Some(session) = &self.query_design.session else {
            return false;
        };
        let Some(editor) = &session.declarations else {
            return false;
        };
        if edit.row > editor.rows.len() {
            return false;
        }
        if edit.row >= ParseLimits::MAX_PARAMETERS {
            self.declaration_problem(Problem::Limit);
            return false;
        }
        let old = editor.rows.get(edit.row);
        let prior = old.map_or("", |row| match edit.cell {
            Cell::Name => row.name.as_str(),
            Cell::DataType => row.data_type.as_str(),
        });
        if prior == edit.text {
            return true;
        }
        let (name, data_type) = match edit.cell {
            Cell::Name => (
                edit.text.as_str(),
                old.map_or("", |row| row.data_type.as_str()),
            ),
            Cell::DataType => (old.map_or("", |row| row.name.as_str()), edit.text.as_str()),
        };
        let rejected = match parameter_from_cells(name, data_type) {
            Err(QueryDesignError::Limit) => true,
            Err(QueryDesignError::Parse(error)) if error.kind == ParseErrorKind::Limit => true,
            _ => false,
        };
        if rejected {
            self.declaration_problem(Problem::Limit);
            return false;
        }
        let text_bytes = editor
            .text_bytes()
            .and_then(|bytes| bytes.checked_sub(prior.len()))
            .and_then(|bytes| bytes.checked_add(edit.text.len()));
        let Some(revision) = session.revision.checked_add(1) else {
            self.declaration_problem(Problem::Limit);
            return false;
        };
        if !self.declaration_text_fits(text_bytes) {
            self.declaration_problem(Problem::Limit);
            return false;
        }
        let new_row = old.is_none();
        if new_row {
            let mut rows = Vec::new();
            if rows.try_reserve_exact(edit.row + 1).is_err() {
                self.declaration_problem(Problem::Limit);
                return false;
            }
            let mut row = Row::empty();
            match edit.cell {
                Cell::Name => row.name = Arc::new(edit.text),
                Cell::DataType => row.data_type = Arc::new(edit.text),
            }
            let mut count = Counter::new(0);
            count.vector(&rows);
            row.count(&mut count);
            if !self.admit_object_bytes(count.finish()) {
                self.declaration_problem(Problem::Limit);
                return false;
            }
            let Some(session) = self.query_design.session.as_mut() else {
                return false;
            };
            let Some(editor) = session.declarations.as_mut() else {
                return false;
            };
            rows.append(&mut editor.rows);
            rows.push(row);
            editor.rows = rows;
            editor.problem = None;
            session.revision = revision;
            if let Some(owner) = &mut editor.owner {
                owner.draft_revision = revision;
            }
        } else {
            let additional = edit
                .text
                .capacity()
                .checked_add(size_of::<String>() + TEXT_CONTROL_BYTES);
            if !self.admit_object_bytes(additional) {
                self.declaration_problem(Problem::Limit);
                return false;
            }
            let Some(session) = self.query_design.session.as_mut() else {
                return false;
            };
            let Some(editor) = session.declarations.as_mut() else {
                return false;
            };
            let Some(row) = editor.rows.get_mut(edit.row) else {
                return false;
            };
            match edit.cell {
                Cell::Name => row.name = Arc::new(edit.text),
                Cell::DataType => row.data_type = Arc::new(edit.text),
            }
            editor.problem = None;
            session.revision = revision;
            if let Some(owner) = &mut editor.owner {
                owner.draft_revision = revision;
            }
        }
        true
    }

    fn cancel_query_design_declarations(&mut self) {
        let reason = self.localizer.text("qbe-finish-field-edit");
        if let Some(session) = &mut self.query_design.session {
            session.declarations = None;
            if session.error.as_deref() == Some(reason.as_str()) {
                session.error = None;
            }
        }
    }

    fn apply_query_design_declarations(&mut self) -> bool {
        if !self.declarations_current() {
            return false;
        }
        let Some(session) = self.query_design.session.as_ref() else {
            return false;
        };
        let Some(editor) = session.declarations.as_ref() else {
            return false;
        };
        let parameters = match editor.parsed() {
            Ok(parameters) => parameters,
            Err(error) => {
                let problem = match error {
                    QueryDesignError::Limit => Problem::Limit,
                    QueryDesignError::Parse(error) if error.kind == ParseErrorKind::Limit => {
                        Problem::Limit
                    }
                    _ => Problem::Invalid,
                };
                self.declaration_problem(problem);
                return false;
            }
        };
        let mut counter = Counter::new(0);
        retention::count_parameters(&mut counter, &parameters);
        let Some(revision) = session.revision.checked_add(1) else {
            self.declaration_problem(Problem::Limit);
            return false;
        };
        if !self.admit_object_bytes(counter.finish()) {
            self.declaration_problem(Problem::Limit);
            return false;
        }
        let Some(session) = self.query_design.session.as_mut() else {
            return false;
        };
        session.draft.parameters = parameters;
        session.revision = revision;
        session.declarations = None;
        true
    }
}

#[cfg(test)]
mod tests;
