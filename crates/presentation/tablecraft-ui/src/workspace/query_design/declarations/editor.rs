//! The actual declaration dialog is separate from Enter Parameter Value.
use super::{Cell, Edit, Editor, Problem, types::CHOICES};
use crate::{localization::tr, workspace::State};
use egui::{
    ComboBox, EventFilter, Grid, Id, Key, Modal, Modifiers, Popup, ScrollArea, TextEdit, Ui,
};
use std::borrow::Cow;
use tablecraft_builders::query::MAX_DESIGN_TEXT_BYTES;
use tablecraft_sql::ParseLimits;

const DIALOG_WIDTH: f32 = 400.0;
const NAME_WIDTH: f32 = 240.0;
const TYPE_WIDTH: f32 = 150.0;
const ROW_HEIGHT: f32 = 21.0;
const VISIBLE_ROWS: usize = 12;

impl State {
    pub(in crate::workspace) fn query_design_declarations_dialog(
        &mut self,
        context: &egui::Context,
    ) {
        let Some(editor) = self
            .query_design
            .session
            .as_ref()
            .and_then(|session| session.declarations.as_ref())
        else {
            return;
        };
        let initial = !editor.focus_requested;
        if initial
            && self.declarations_presentation_ready()
            && context.memory(|memory| memory.top_modal_layer().is_none())
            && !Popup::is_any_open(context)
            && context.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.cancel_query_design_declarations();
            return;
        }
        let current = self.declarations_current();
        let response = Modal::new(Id::new("query_design_parameters")).show(context, |ui| {
            ui.set_width(DIALOG_WIDTH.min((context.content_rect().width() - 48.0).max(160.0)));
            ui.heading(tr(ui, "qbe-parameters-title"));
            if !current {
                ui.label(tr(ui, "qbe-stale"));
            } else if let Some(problem) = editor.problem {
                ui.label(tr(
                    ui,
                    match problem {
                        Problem::Invalid => "qbe-parameters-invalid",
                        Problem::Limit => "qbe-limit",
                    },
                ));
            }
            let owns =
                ui.is_enabled() && ui.memory(|memory| memory.is_above_modal_layer(ui.layer_id()));
            let (edits, rejected) = ui
                .add_enabled_ui(owns, |ui| table(ui, editor, initial, owns))
                .inner;
            let mut accept = false;
            let mut cancel = false;
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    cancel = ui
                        .add_enabled(owns, egui::Button::new(tr(ui, "qbe-parameters-cancel")))
                        .clicked();
                    accept = ui
                        .add_enabled(
                            current && owns,
                            egui::Button::new(tr(ui, "qbe-parameters-ok")),
                        )
                        .clicked();
                });
            });
            (edits, accept && owns, cancel && owns, owns, rejected)
        });
        let escape = response.is_top_modal
            && !response.any_popup_open
            && context.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        if let Some(editor) = self
            .query_design
            .session
            .as_mut()
            .and_then(|session| session.declarations.as_mut())
        {
            editor.focus_requested |= response.inner.3;
        }
        let (edits, accept, cancel, _, rejected) = response.inner;
        if cancel || escape {
            self.cancel_query_design_declarations();
            return;
        }
        // Clicking outside is not an explicit Cancel and must not discard text.
        for edit in edits {
            self.edit_query_design_declaration(edit);
        }
        if rejected {
            self.declaration_problem(Problem::Limit);
        }
        if accept && !rejected {
            self.apply_query_design_declarations();
        }
    }
}

fn table(ui: &mut Ui, editor: &Editor, initial: bool, owns: bool) -> (Vec<Edit>, bool) {
    let mut edits = Vec::new();
    let mut rejected = false;
    let header = Grid::new("query_parameter_headers")
        .num_columns(2)
        .spacing([4.0, 0.0])
        .show(ui, |ui| {
            for (width, key) in [
                (NAME_WIDTH, "qbe-parameter-name"),
                (TYPE_WIDTH, "qbe-parameter-data-type"),
            ] {
                ui.allocate_ui_with_layout(
                    egui::vec2(width, ROW_HEIGHT),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.label(tr(ui, key));
                    },
                );
            }
            ui.end_row();
        });
    declaration_grid(ui, header.response.rect, 1);
    let height = (VISIBLE_ROWS as f32 * ROW_HEIGHT)
        .min((ui.ctx().content_rect().height() - 200.0).max(60.0));
    ScrollArea::vertical()
        .max_height(height)
        .min_scrolled_height(height)
        .show(ui, |ui| {
            let visible = (editor.rows.len() + 1).max(VISIBLE_ROWS);
            let grid = Grid::new("query_parameter_cells")
                .num_columns(2)
                .spacing([4.0, 0.0])
                .show(ui, |ui| {
                    for index in 0..visible {
                        if index <= editor.rows.len() && index < ParseLimits::MAX_PARAMETERS {
                            rejected |= row(ui, editor, index, initial, owns, &mut edits);
                        } else {
                            ui.add_sized([NAME_WIDTH, ROW_HEIGHT], egui::Label::new(""));
                            ui.add_sized([TYPE_WIDTH, ROW_HEIGHT], egui::Label::new(""));
                        }
                        ui.end_row();
                    }
                });
            declaration_grid(ui, grid.response.rect, visible);
        });
    (edits, rejected)
}

fn declaration_grid(ui: &Ui, rect: egui::Rect, rows: usize) {
    let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
    let row_height = rect.height() / rows as f32;
    for row in 0..=rows {
        ui.painter()
            .hline(rect.x_range(), rect.top() + row as f32 * row_height, stroke);
    }
    for x in [rect.left(), rect.left() + NAME_WIDTH + 2.0, rect.right()] {
        ui.painter().vline(x, rect.y_range(), stroke);
    }
}

fn row(
    ui: &mut Ui,
    editor: &Editor,
    index: usize,
    initial: bool,
    owns: bool,
    edits: &mut Vec<Edit>,
) -> bool {
    let row = editor.rows.get(index);
    let name = row.map_or("", |row| row.name.as_str());
    let data_type = row.map_or("", |row| row.data_type.as_str());
    let id = ui.make_persistent_id(("parameter_name", index));
    let rejected =
        owns && crate::text_input::reject_oversized_events(ui, id, name, MAX_DESIGN_TEXT_BYTES);
    // NO_CLONE: The mutable TextBuffer detaches only for an actual edit; its
    // owned candidate is moved into the raw store only after whole-input admission.
    let mut text = Cow::Borrowed(name);
    let label = format!("{} {}", tr(ui, "qbe-parameter-name"), index + 1);
    let input = ui.add_sized(
        [NAME_WIDTH, ROW_HEIGHT],
        TextEdit::singleline(&mut text)
            .id(id)
            .event_filter(EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
                ..EventFilter::default()
            }),
    );
    ui.ctx()
        .accesskit_node_builder(input.id, |node| node.set_label(label.as_str()));
    if owns && initial && index == 0 {
        input.request_focus();
    }
    if owns && input.changed() && text.as_ref() != name {
        edits.push(Edit {
            row: index,
            cell: Cell::Name,
            text: text.into_owned(),
        });
    }
    let selected = if let Some((key, _)) = CHOICES.iter().find(|(_, sql)| *sql == data_type) {
        Cow::Owned(tr(ui, key))
    } else if data_type.is_empty() {
        Cow::Owned(tr(ui, "qbe-parameter-choose-type"))
    } else {
        Cow::Borrowed(data_type)
    };
    let label = format!("{} {}", tr(ui, "qbe-parameter-data-type"), index + 1);
    let picker = ComboBox::from_id_salt(("parameter_type", index))
        .width(TYPE_WIDTH)
        .height(CHOICES.len() as f32 * (ui.spacing().interact_size.y + ui.spacing().item_spacing.y))
        .truncate()
        .selected_text(selected.as_ref())
        .show_ui(ui, |ui| {
            for (key, sql) in CHOICES {
                if owns && ui.selectable_label(data_type == sql, tr(ui, key)).clicked() {
                    edits.push(Edit {
                        row: index,
                        cell: Cell::DataType,
                        text: String::from(sql),
                    });
                    ui.close();
                }
            }
        });
    ui.ctx()
        .accesskit_node_builder(picker.response.id, |node| node.set_label(label.as_str()));
    if owns
        && picker.response.has_focus()
        && !Popup::is_any_open(ui.ctx())
        && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Delete))
    {
        edits.push(Edit {
            row: index,
            cell: Cell::DataType,
            text: String::new(),
        });
    }
    picker
        .response
        .on_hover_text(tr(ui, "qbe-parameter-clear-type"));
    rejected
}
