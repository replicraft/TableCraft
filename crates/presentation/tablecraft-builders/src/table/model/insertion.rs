//! An unsaved insertion moves declarations without changing surviving identities.
use super::{DraftFieldId, DraftFieldType, TableDraft, TableDraftError};

impl TableDraft {
    /// Insert an ordinary named declaration immediately before an existing field.
    /// Existing identifiers, properties and relative order remain unchanged.
    /// The generated initial AutoNumber cannot move from position zero.
    ///
    /// # Errors
    /// Refuses missing targets, generated-key displacement, invalid/duplicate names,
    /// unsupported types, field/identity limits and allocation failure atomically.
    pub fn insert_named_field_before(
        &mut self,
        before: DraftFieldId,
        kind: DraftFieldType,
        name: &str,
    ) -> Result<DraftFieldId, TableDraftError> {
        let position = self
            .fields
            .iter()
            .position(|field| field.id == before)
            .ok_or(TableDraftError::MissingField)?;
        if position == 0 && self.fields[0].kind == DraftFieldType::AutoNumberIncrement {
            return Err(TableDraftError::ProtectedField);
        }
        // The real append owner validates/reserves before mutation. Nothing can
        // fail after its successful insertion: rotation moves the same owners.
        let id = self.add_named_field(kind, name)?;
        self.fields[position..].rotate_right(1);
        Ok(id)
    }
}

#[cfg(test)]
mod tests;
