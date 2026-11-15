//! Raw declaration cells remain independent from the checked draft until OK.
use super::{Editor, TEXT_CONTROL_BYTES};
use crate::workspace::objects::memory::Counter;
use std::sync::Arc;
use tablecraft_builders::query::{QueryDesignError, parameter_from_cells, render_parameters};
use tablecraft_sql::query::Parameter;

pub(super) struct Row {
    pub name: Arc<String>,
    pub data_type: Arc<String>,
}

impl Row {
    pub fn empty() -> Self {
        Self {
            name: Arc::new(String::new()),
            data_type: Arc::new(String::new()),
        }
    }

    pub fn count(&self, counter: &mut Counter) {
        for text in [&self.name, &self.data_type] {
            counter.add(size_of::<String>() + TEXT_CONTROL_BYTES);
            counter.string(text);
        }
    }

    fn share(&self) -> Self {
        // NO_CLONE: Source-restoration preferences and the live editor retain
        // independent mutable lifetimes for the same immutable authored cells.
        let name = Arc::clone(&self.name);
        // NO_CLONE: Type spelling/constraints must survive the same restoration
        // snapshot without rewriting a live cell or allocating another payload.
        let data_type = Arc::clone(&self.data_type);
        Self { name, data_type }
    }
}

impl Editor {
    pub(super) fn rows(parameters: &[Parameter]) -> Result<Vec<Row>, QueryDesignError> {
        let mut rows = Vec::new();
        rows.try_reserve_exact(parameters.len())
            .map_err(|_| QueryDesignError::Limit)?;
        for parameter in parameters {
            // NO_CLONE: The editable modal retains independently mutable SQL
            // Name/Type spellings while the checked typed model remains unchanged
            // until OK. Rendering is required; borrowing cannot back TextBuffer.
            rows.push(Row {
                name: Arc::new(parameter.name.to_string()),
                data_type: Arc::new(parameter.data_type.to_string()),
            });
        }
        Ok(rows)
    }

    pub fn parsed(&self) -> Result<Vec<Parameter>, QueryDesignError> {
        let mut parameters = Vec::new();
        parameters
            .try_reserve_exact(self.rows.len())
            .map_err(|_| QueryDesignError::Limit)?;
        for row in &self.rows {
            if row.name.is_empty() && row.data_type.is_empty() {
                continue;
            }
            parameters.push(parameter_from_cells(&row.name, &row.data_type)?);
        }
        // This existing owner rechecks duplicates, declaration count, Name/Type
        // rendering and the complete PARAMETERS round-trip under editor limits.
        render_parameters(&parameters)?;
        Ok(parameters)
    }

    pub fn snapshot(&self) -> Option<Self> {
        let mut rows = Vec::new();
        rows.try_reserve_exact(self.rows.len()).ok()?;
        rows.extend(self.rows.iter().map(Row::share));
        Some(Self {
            owner: None,
            rows,
            focus_requested: false,
            problem: None,
        })
    }

    pub fn text_bytes(&self) -> Option<usize> {
        self.rows.iter().try_fold(0_usize, |bytes, row| {
            bytes
                .checked_add(row.name.len())?
                .checked_add(row.data_type.len())
        })
    }

    pub fn count(&self, counter: &mut Counter) {
        counter.vector(&self.rows);
        for row in &self.rows {
            row.count(counter);
        }
        if let Some(owner) = &self.owner
            && let crate::workspace::ObjectKind::SavedQuery { name, .. } = &owner.tab.target.kind
        {
            counter.string(name);
        }
    }

    pub fn heap_bytes(&self) -> Option<usize> {
        let mut counter = Counter::new(0);
        self.count(&mut counter);
        counter.finish()
    }
}
