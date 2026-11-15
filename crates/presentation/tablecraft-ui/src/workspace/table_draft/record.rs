//! One unsaved record's raw intent, without native row identity or generated values.
use crate::localization::{message, tr};
use crate::workspace::{EditInput, InsertInput};
use egui::{Ui, WidgetInfo, WidgetType};
use tablecraft_builders::table::{
    DraftField, DraftFieldId, DraftFieldType, TableDraft, TableDraftSnapshot,
};

const INPUT_MODE_WIDTH: f32 = 20.0;
const MIN_INPUT_WIDTH: f32 = 24.0;
const MODE_CHEVRON_HALF_WIDTH: f32 = 3.0;
const MODE_CHEVRON_HALF_HEIGHT: f32 = 1.5;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Choice {
    #[default]
    Omitted,
    Null,
    Value,
}

#[derive(Clone)]
struct Entry {
    id: DraftFieldId,
    kind: DraftFieldType,
    choice: Choice,
    text: String,
    rejected: bool,
}

/// Raw editing state is keyed to declaration identity, never a displayed name.
#[derive(Default)]
pub(super) struct RowDraft {
    entries: Vec<Entry>,
    revision: u64,
}

impl RowDraft {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Reserve the new generated cell before its builder declaration changes.
    /// Existing raw Strings are moved, never cloned or reinterpreted.
    pub(super) fn prepare_generated_primary(&mut self, draft: &TableDraft) -> Option<u64> {
        self.prepare_append(draft)
    }

    pub(super) fn prepare_append(&mut self, draft: &TableDraft) -> Option<u64> {
        if self.entries.len() != draft.fields().len()
            || !self
                .entries
                .iter()
                .zip(draft.fields())
                .all(|(entry, field)| entry.id == field.id() && entry.kind == field.kind())
        {
            return None;
        }
        let revision = self.revision.checked_add(1)?;
        self.entries.try_reserve_exact(1).ok()?;
        Some(revision)
    }

    pub(super) fn append_prepared(
        &mut self,
        field: DraftFieldId,
        kind: DraftFieldType,
        revision: u64,
    ) {
        self.entries.push(Entry {
            id: field,
            kind,
            choice: Choice::Omitted,
            text: String::new(),
            rejected: false,
        });
        self.revision = revision;
    }

    /// The matching model insertion already succeeded after append reservation.
    /// Moving the new omitted entry keeps all prior raw String owners intact.
    pub(super) fn move_last_prepared(&mut self, position: usize) {
        self.entries[position..].rotate_right(1);
    }

    pub(super) fn prepend_generated_primary(&mut self, field: DraftFieldId, revision: u64) {
        self.entries.insert(
            0,
            Entry {
                id: field,
                kind: DraftFieldType::AutoNumberIncrement,
                choice: Choice::Omitted,
                text: String::new(),
                rejected: false,
            },
        );
        self.revision = revision;
    }

    /// Synchronize only declarations. Adding a field never supplies a row value.
    pub(super) fn synchronize(&mut self, draft: &TableDraft) -> bool {
        if self.entries.len() == draft.fields().len()
            && self
                .entries
                .iter()
                .zip(draft.fields())
                .all(|(entry, field)| entry.id == field.id() && entry.kind == field.kind())
        {
            return true;
        }
        let Some(revision) = self.revision.checked_add(1) else {
            return false;
        };
        if self.entries.len() == draft.fields().len()
            && self
                .entries
                .iter()
                .zip(draft.fields())
                .all(|(entry, field)| entry.id == field.id())
        {
            for (entry, field) in self.entries.iter_mut().zip(draft.fields()) {
                entry.kind = field.kind();
            }
            self.revision = revision;
            return true;
        }
        let mut entries = Vec::new();
        if entries.try_reserve_exact(draft.fields().len()).is_err() {
            return false;
        }
        for field in draft.fields() {
            let retained = self.entries.iter().find(|entry| entry.id == field.id());
            let mut entry = retained.cloned().unwrap_or_else(|| Entry {
                id: field.id(),
                kind: field.kind(),
                choice: Choice::Omitted,
                text: String::new(),
                rejected: false,
            });
            entry.kind = field.kind();
            entries.push(entry);
        }
        self.entries = entries;
        self.revision = revision;
        true
    }

    pub(super) fn type_change(&self, id: DraftFieldId) -> Option<(usize, u64)> {
        let position = self.entries.iter().position(|entry| entry.id == id)?;
        if self.entries[position].kind == DraftFieldType::AutoNumberIncrement {
            return None;
        }
        Some((position, self.revision.checked_add(1)?))
    }

    pub(super) fn change_type_prepared(
        &mut self,
        position: usize,
        revision: u64,
        kind: DraftFieldType,
    ) {
        self.entries[position].kind = kind;
        self.revision = revision;
    }

    /// Preflight removal without cloning or discarding any retained input.
    pub(super) fn removal(&self, id: DraftFieldId) -> Option<(usize, u64)> {
        let position = self.entries.iter().position(|entry| entry.id == id)?;
        if self.entries[position].kind == DraftFieldType::AutoNumberIncrement {
            return None;
        }
        Some((position, self.revision.checked_add(1)?))
    }

    /// Called only after both schema and row preflights have succeeded.
    pub(super) fn remove_prepared(&mut self, position: usize, revision: u64) {
        self.entries.remove(position);
        self.revision = revision;
    }

    pub(super) fn revision(&self) -> u64 {
        self.revision
    }

    pub(super) fn is_modified(&self) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.choice != Choice::Omitted || !entry.text.is_empty())
    }

    pub(super) fn has_rejected_input(&self) -> bool {
        self.entries.iter().any(|entry| entry.rejected)
    }

    fn reject(&mut self, position: usize) {
        if !self.entries[position].rejected
            && let Some(revision) = self.revision.checked_add(1)
        {
            self.entries[position].rejected = true;
            self.revision = revision;
        }
    }

    pub(super) fn retained_bytes(&self) -> usize {
        size_of::<Self>()
            + self.entries.capacity() * size_of::<Entry>()
            + self
                .entries
                .iter()
                .map(|entry| entry.text.capacity())
                .sum::<usize>()
    }

    /// Refuse oversized edits whole. Omitted keeps raw text for later restoration.
    pub(super) fn set_input(&mut self, id: DraftFieldId, input: InsertInput) -> bool {
        let Some(position) = self.entries.iter().position(|entry| entry.id == id) else {
            return false;
        };
        if self.entries[position].kind == DraftFieldType::AutoNumberIncrement {
            return matches!(input, InsertInput::Omitted);
        }
        let (choice, replacement) = match input {
            InsertInput::Omitted => (Choice::Omitted, None),
            InsertInput::Value(value) => {
                if value.is_null && self.entries[position].kind == DraftFieldType::YesNo {
                    self.reject(position);
                    return false;
                }
                (
                    if value.is_null {
                        Choice::Null
                    } else {
                        Choice::Value
                    },
                    Some(value.text),
                )
            }
        };
        let text = replacement
            .as_deref()
            .unwrap_or(&self.entries[position].text);
        let other_bytes = self
            .entries
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != position)
            .try_fold(0usize, |bytes, (_, entry)| {
                bytes.checked_add(entry.text.len())
            });
        if other_bytes
            .and_then(|bytes| bytes.checked_add(text.len()))
            .is_none()
            || text.chars().count() > crate::text_input::MAX_EDITOR_SCALARS
        {
            self.reject(position);
            return false;
        }
        let entry = &self.entries[position];
        if entry.choice == choice && entry.text == text && !entry.rejected {
            return true;
        }
        let Some(revision) = self.revision.checked_add(1) else {
            return false;
        };
        self.entries[position].choice = choice;
        if let Some(text) = replacement {
            self.entries[position].text = text;
        }
        self.entries[position].rejected = false;
        self.revision = revision;
        true
    }

    fn matches_snapshot(&self, snapshot: &TableDraftSnapshot) -> bool {
        !self.has_rejected_input()
            && self.entries.len() == snapshot.fields().len()
            && self
                .entries
                .iter()
                .zip(snapshot.fields())
                .all(|(entry, field)| {
                    entry.id == field.id()
                        && entry.kind == field.kind()
                        && (field.kind() != DraftFieldType::AutoNumberIncrement
                            || entry.choice == Choice::Omitted && entry.text.is_empty())
                })
    }

    pub(super) fn inputs(&self, snapshot: &TableDraftSnapshot) -> Option<Vec<InsertInput>> {
        if !self.matches_snapshot(snapshot) {
            return None;
        }
        Some(
            self.entries
                .iter()
                .map(|entry| match entry.choice {
                    Choice::Omitted => InsertInput::Omitted,
                    Choice::Null | Choice::Value => InsertInput::Value(EditInput {
                        // NO_CLONE: An independent insertion request/record snapshot or
                        // editable widget candidate keeps raw entry text; the
                        // original typed entry is retained for no-change,
                        // rejected-input and mode restoration semantics.
                        text: entry.text.clone(),
                        is_null: entry.choice == Choice::Null,
                    }),
                })
                .collect(),
        )
    }

    /// Presentation cache only: omitted raw text never becomes supplied data.
    pub(super) fn raw_texts(&self, snapshot: &TableDraftSnapshot) -> Option<Vec<String>> {
        if !self.matches_snapshot(snapshot) {
            return None;
        }
        // NO_CLONE: An independent insertion request/record snapshot or editable widget
        // candidate keeps raw entry text; the original typed entry is retained for
        // no-change, rejected-input and mode restoration semantics.
        Some(
            self.entries
                .iter()
                .map(|entry| entry.text.clone())
                .collect(),
        )
    }

    fn show_boolean(
        &mut self,
        ui: &mut Ui,
        field: &DraftField,
        position: usize,
        width: f32,
    ) -> egui::Response {
        let entry = &self.entries[position];
        let selected = if entry.choice == Choice::Value {
            entry.text.parse::<bool>().ok()
        } else {
            None
        };
        let mut checked = selected.unwrap_or(false);
        let hint = tr(ui, entry.choice.key());
        let label = message(ui, "table-draft-record-field", &[("field", field.name())]);
        let (segment, _) = ui.allocate_exact_size(
            egui::vec2(width, ui.available_height()),
            egui::Sense::hover(),
        );
        // The mode selector owns the right gutter. Center the checkbox on the
        // complete field, while retaining that separate selector's hit area.
        let center = segment.center() + egui::vec2(INPUT_MODE_WIDTH / 2.0, 0.0);
        let bounds = egui::Rect::from_center_size(
            center,
            egui::vec2(ui.spacing().icon_width, segment.height()),
        );
        let response = ui.place(
            bounds,
            egui::Checkbox::without_text(&mut checked).indeterminate(selected.is_none()),
        );
        response.widget_info(|| {
            if let Some(selected) = selected {
                WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), selected, &label)
            } else {
                WidgetInfo::labeled(WidgetType::Checkbox, ui.is_enabled(), &label)
            }
        });
        if response.changed() {
            self.set_input(
                field.id(),
                InsertInput::Value(EditInput {
                    text: if checked { "true" } else { "false" }.into(),
                    is_null: false,
                }),
            );
        }
        response.on_hover_text(hint)
    }

    /// Render one cell; typing is explicit Value intent, not type inference.
    pub(super) fn show_cell(&mut self, ui: &mut Ui, field: &DraftField) -> bool {
        // The table already allocated this cell. Offscreen cells retain their
        // exact input without cloning or laying out a hidden editor payload.
        if !ui.is_rect_visible(ui.max_rect()) {
            return false;
        }
        if field.kind() == DraftFieldType::AutoNumberIncrement {
            ui.label(tr(ui, "table-draft-new-record"))
                .on_hover_text(tr(ui, "insertion-auto-number-help"));
            return false;
        }
        let Some(position) = self.entries.iter().position(|entry| entry.id == field.id()) else {
            return false;
        };
        let entry = &self.entries[position];
        let original_revision = self.revision;
        let mut choice = entry.choice;
        let mut text = if choice == Choice::Value {
            // NO_CLONE: An independent insertion request/record snapshot or editable widget
            // candidate keeps raw entry text; the original typed entry is retained
            // for no-change, rejected-input and mode restoration semantics.
            entry.text.clone()
        } else {
            String::new()
        };
        let other_bytes = self
            .entries
            .iter()
            .filter(|entry| entry.id != field.id())
            .try_fold(0usize, |bytes, entry| bytes.checked_add(entry.text.len()));
        ui.push_id(("initial_record", field.id()), |ui| {
            ui.horizontal(|ui| {
                let width = (ui.available_width() - INPUT_MODE_WIDTH).max(MIN_INPUT_WIDTH);
                let checkbox = field.kind() == DraftFieldType::YesNo
                    && (choice == Choice::Omitted
                        || choice == Choice::Value && text.parse::<bool>().is_ok());
                let response = if checkbox {
                    self.show_boolean(ui, field, position, width)
                } else {
                    let id = ui.make_persistent_id("value");
                    let remaining = other_bytes
                        .and_then(|bytes| usize::MAX.checked_sub(bytes))
                        .unwrap_or(0);
                    let rejected =
                        crate::text_input::reject_oversized_events(ui, id, &text, remaining);
                    if rejected {
                        self.reject(position);
                    }
                    let hint = tr(ui, choice.key());
                    let response = ui.add_sized(
                        [width, ui.available_height()],
                        egui::TextEdit::singleline(&mut text).id(id).hint_text(hint),
                    );
                    let label = message(ui, "table-draft-record-field", &[("field", field.name())]);
                    response
                        .widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, &label));
                    if response.changed() && !rejected {
                        choice = Choice::Value;
                        self.set_input(
                            field.id(),
                            InsertInput::Value(EditInput {
                                text,
                                is_null: false,
                            }),
                        );
                    }
                    response
                };
                let (menu, _) = egui::containers::menu::MenuButton::from_button(
                    egui::Button::new("")
                        .min_size(egui::vec2(INPUT_MODE_WIDTH, ui.available_height())),
                )
                .ui(ui, |ui| {
                    for mode in [Choice::Omitted, Choice::Null, Choice::Value] {
                        ui.add_enabled_ui(
                            mode != Choice::Null || field.kind() != DraftFieldType::YesNo,
                            |ui| {
                                if ui
                                    .radio_value(&mut choice, mode, tr(ui, mode.key()))
                                    .changed()
                                {
                                    let input = match choice {
                                        Choice::Omitted => InsertInput::Omitted,
                                        Choice::Null | Choice::Value => {
                                            InsertInput::Value(EditInput {
                                                // NO_CLONE: An independent insertion
                                                // request/record snapshot or editable
                                                // widget candidate keeps raw entry
                                                // text; the original typed entry is
                                                // retained for no-change,
                                                // rejected-input and mode restoration
                                                // semantics.
                                                text: self.entries[position].text.clone(),
                                                is_null: choice == Choice::Null,
                                            })
                                        }
                                    };
                                    self.set_input(field.id(), input);
                                    ui.close();
                                }
                            },
                        );
                    }
                });
                let center = menu.rect.center();
                let stroke = egui::Stroke::new(1.0, ui.visuals().widgets.inactive.fg_stroke.color);
                ui.painter().line_segment(
                    [
                        center + egui::vec2(-MODE_CHEVRON_HALF_WIDTH, -MODE_CHEVRON_HALF_HEIGHT),
                        center + egui::vec2(0.0, MODE_CHEVRON_HALF_HEIGHT),
                    ],
                    stroke,
                );
                ui.painter().line_segment(
                    [
                        center + egui::vec2(0.0, MODE_CHEVRON_HALF_HEIGHT),
                        center + egui::vec2(MODE_CHEVRON_HALF_WIDTH, -MODE_CHEVRON_HALF_HEIGHT),
                    ],
                    stroke,
                );
                let mode_label = message(ui, "insertion-field-input", &[("field", field.name())]);
                menu.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &mode_label));
                if self.entries[position].rejected {
                    response.on_hover_text(tr(ui, "insertion-input-limit"));
                }
            });
        });
        self.revision != original_revision
    }
}

impl Choice {
    fn key(self) -> &'static str {
        match self {
            Self::Omitted => "insertion-omitted",
            Self::Null => "insertion-null",
            Self::Value => "insertion-value",
        }
    }
}

#[cfg(test)]
mod tests;
