//! Current unsaved declarations own Insert Rows; no native field is staged.
use crate::workspace::State;
use tablecraft_builders::table::{DraftFieldId, DraftFieldType, MAX_DRAFT_FIELDS};

pub(super) struct Request {
    field: DraftFieldId,
    schema: u64,
    record: u64,
    properties: u64,
    publication: u64,
    selection: u64,
}

impl State {
    /// Insert Rows is a local unsaved Design operation, never a saved-table edit.
    pub fn can_insert_selected_table_draft_field(&self) -> bool {
        if !self.object_switch_ready()
            || self.creation_is_pending()
            || !self.table_draft_design_visible()
        {
            return false;
        }
        let Some(editor) = &self.table_draft else {
            return false;
        };
        if editor.save_blocked
            || editor.rename.is_some()
            || editor.new_field.editing()
            || editor.draft.fields().len() >= MAX_DRAFT_FIELDS
            || !editor.properties.raw_edit_available()
            || editor.descriptions.rejected()
            || editor.design.selection_generation().is_none()
        {
            return false;
        }
        let Some(field) = editor.design.selected_field(&editor.draft) else {
            return false;
        };
        field.kind() != DraftFieldType::AutoNumberIncrement
            && !editor.properties.field_rejected(field.id())
    }

    pub(in crate::workspace) fn queue_insert_selected_table_draft_field(&mut self) -> bool {
        if !self.can_insert_selected_table_draft_field() {
            return false;
        }
        let Some(editor) = self.table_draft.as_mut() else {
            return false;
        };
        let Some(field) = editor.design.selected_field(&editor.draft) else {
            return false;
        };
        let Some(selection) = editor.design.selection_generation() else {
            return false;
        };
        editor.design.insert_requested = Some(Request {
            field: field.id(),
            schema: editor.draft.revision(),
            record: editor.record_revision(),
            properties: editor.property_revision(),
            publication: self.focus_publication,
            selection,
        });
        true
    }

    pub(super) fn insert_table_draft_field(&mut self, request: Request) -> bool {
        if request.publication != self.focus_publication
            || !self.can_insert_selected_table_draft_field()
        {
            return false;
        }
        let Some(editor) = self.table_draft.as_mut() else {
            return false;
        };
        if editor.design.selection_generation() != Some(request.selection)
            || editor.draft.revision() != request.schema
            || editor.record_revision() != request.record
            || editor.property_revision() != request.properties
            || editor
                .design
                .selected_field(&editor.draft)
                .map(|field| field.id())
                != Some(request.field)
            || !editor.properties.record_raw_edit()
        {
            return false;
        }
        editor.new_field.insert_before(request.field);
        true
    }
}
