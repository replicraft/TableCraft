//! Return authoring is paid retained input, separate from the last valid model.
use super::{
    Session,
    grid::{InputBudget, bounded_input},
};
use crate::{
    localization::tr,
    workspace::{State, objects::memory::Counter, ribbon::Icon},
};
use egui::{EventFilter, Ui};
use std::{
    borrow::Cow,
    sync::{Arc, atomic::AtomicUsize},
};
use tablecraft_builders::query::{
    DesignOperation, MAX_DESIGN_TEXT_BYTES, QueryDesignDraft, QueryDesignError,
    parameter_text_bytes, parse_return_values, return_values, set_unique_records,
    set_unique_values, unique_records, unique_values, with_return_values,
};
use tablecraft_sql::select::SelectPredicate;

const PROPERTY_SHEET_WIDTH: f32 = 260.0;
const TEXT_CONTROL_BYTES: usize = size_of::<(AtomicUsize, AtomicUsize)>() + align_of::<String>();

#[derive(Default)]
pub(super) struct ReturnInput {
    edit: Option<Edit>,
    pub(super) reveal: bool,
}

struct Edit {
    text: Arc<String>,
    baseline: SelectPredicate,
    complete: bool,
}

impl ReturnInput {
    pub(super) fn unresolved(&self) -> bool {
        self.edit.as_ref().is_some_and(|edit| !edit.complete)
    }

    pub(super) fn bytes(&self) -> usize {
        self.edit.as_ref().map_or(0, |edit| edit.text.len())
    }

    pub(super) fn count(&self, count: &mut Counter) {
        if let Some(edit) = &self.edit {
            // Edit itself is inline in Session and already part of its fixed size.
            count.add(TEXT_CONTROL_BYTES + size_of::<String>());
            count.string(&edit.text);
        }
    }

    pub(super) fn snapshot(&self) -> Self {
        Self {
            edit: self.edit.as_ref().map(|edit| Edit {
                // NO_CLONE: Live and freshly rebound editors share immutable raw authoring
                // data while retaining independent mutation and cancellation lifetimes.
                text: Arc::clone(&edit.text),
                baseline: edit.baseline,
                complete: edit.complete,
            }),
            reveal: false,
        }
    }
}

impl Session {
    pub(super) fn unresolved_inputs(&self) -> bool {
        self.field_inputs.unresolved()
            || self.return_input.unresolved()
            || self.declarations.is_some()
    }

    pub(super) fn editable_bytes(
        &self,
        draft: &QueryDesignDraft,
    ) -> Result<usize, QueryDesignError> {
        let mut bytes = self
            .field_inputs
            .editable_bytes(draft)?
            .checked_add(self.return_input.bytes())
            .ok_or(QueryDesignError::Limit)?;
        if let Some(editor) = &self.declarations {
            let model = parameter_text_bytes(&draft.parameters)?;
            let raw = editor.text_bytes().ok_or(QueryDesignError::Limit)?;
            bytes = bytes
                .checked_sub(model)
                .and_then(|bytes| bytes.checked_add(raw.max(model)))
                .ok_or(QueryDesignError::Limit)?;
        }
        if bytes > MAX_DESIGN_TEXT_BYTES {
            return Err(QueryDesignError::Limit);
        }
        Ok(bytes)
    }
}

fn display(predicate: SelectPredicate, all: &str) -> Cow<'_, str> {
    match return_values(predicate) {
        Some((count, true)) => Cow::Owned(format!("{count}%")),
        Some((count, false)) => Cow::Owned(count.to_string()),
        None => Cow::Borrowed(all),
    }
}

fn return_accessibility(
    ui: &Ui,
    response: &egui::Response,
    label: &str,
    value: Option<&str>,
    enabled: bool,
) {
    // Resolve translations before entering egui's context write lock. The
    // localizer lookup also accesses that context and cannot nest this lock.
    let label = tr(ui, label);
    let unavailable = (!enabled).then(|| tr(ui, "ribbon-unavailable"));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(label);
        if let Some(value) = value {
            node.set_value(value);
        }
        if let Some(unavailable) = unavailable {
            node.set_description(unavailable);
            node.remove_action(egui::accesskit::Action::Click);
            node.remove_action(egui::accesskit::Action::Focus);
        }
    });
}

impl State {
    pub(super) fn query_design_return_control(&mut self, ui: &mut Ui) {
        let enabled = self
            .query_design_draft()
            .is_some_and(|draft| draft.operation == DesignOperation::Select)
            && self.query_design_ready()
            && self.query_design_visible()
            && ui.is_enabled()
            && ui.memory(|memory| memory.is_above_modal_layer(ui.layer_id()));
        let Some(mut session) = self.query_design.session.take() else {
            // SQL View can own a query before any Design draft exists. Keep the
            // complete Ribbon surface visible without creating a hidden model.
            ui.add_enabled_ui(false, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Icon::QueryReturn.image(ui, 16.0));
                    ui.label(tr(ui, "ribbon-return"));
                    let mut all = tr(ui, "ribbon-all");
                    let response = ui.add(egui::TextEdit::singleline(&mut all).desired_width(72.0));
                    return_accessibility(ui, &response, "qbe-return-input", Some(&all), false);
                    let choices = egui::ComboBox::from_id_salt("query_return_choices")
                        .width(12.0)
                        .selected_text("")
                        .show_ui(ui, |_| {})
                        .response
                        .on_disabled_hover_text(tr(ui, "ribbon-unavailable"));
                    return_accessibility(ui, &choices, "ribbon-return", None, false);
                    egui::Popup::close_id(ui.ctx(), egui::Popup::default_response_id(&choices));
                });
            });
            return;
        };
        ui.add_enabled_ui(enabled, |ui| {
            ui.horizontal(|ui| {
                ui.add(Icon::QueryReturn.image(ui, 16.0));
                ui.label(tr(ui, "ribbon-return"));
                let all = tr(ui, "ribbon-all");
                // Complete All is typed state. A locale change never reparses the
                // old localized word as SQL or changes membership/Return facts.
                let initial = session
                    .return_input
                    .edit
                    .as_ref()
                    .map(|edit| Cow::Borrowed(edit.text.as_str()))
                    .unwrap_or_else(|| display(session.draft.predicate, &all));
                let mut text = Cow::Borrowed(initial.as_ref());
                let used = session
                    .field_inputs
                    .editable_bytes(&session.draft)
                    .unwrap_or(MAX_DESIGN_TEXT_BYTES);
                let old_cost = session.return_input.bytes();
                let mut budget = InputBudget {
                    remaining: MAX_DESIGN_TEXT_BYTES.saturating_sub(used.saturating_add(old_cost)),
                    rejected: false,
                };
                let response = ui
                    .push_id("query_return", |ui| {
                        ui.set_max_width(72.0);
                        bounded_input(
                            ui,
                            &mut text,
                            "qbe-return-input",
                            old_cost,
                            &mut budget,
                            Some(EventFilter {
                                horizontal_arrows: true,
                                vertical_arrows: true,
                                escape: true,
                                ..EventFilter::default()
                            }),
                        )
                    })
                    .inner;
                return_accessibility(
                    ui,
                    &response,
                    "qbe-return-input",
                    Some(text.as_ref()),
                    enabled,
                );
                crate::workspace::focus::register(
                    ui,
                    crate::workspace::focus::Pane::Ribbon,
                    &response,
                    response.has_focus(),
                );
                if enabled && session.return_input.reveal {
                    response.request_focus();
                    session.return_input.reveal = false;
                }
                // NO_CLONE: TextBuffer detaches only on a real edit. The retained
                // raw-input owner takes that edited String; the unchanged display
                // remains borrowed and allocates no replacement snapshot.
                let changed = (enabled && response.changed() && text.as_ref() != initial.as_ref())
                    .then(|| text.into_owned());
                drop(initial);
                if let Some(text) = changed {
                    if text.len() > MAX_DESIGN_TEXT_BYTES.saturating_sub(used) {
                        budget.rejected = true;
                    } else {
                        match parse_return_values(&text) {
                            Err(QueryDesignError::Limit) => {
                                budget.rejected = true;
                            }
                            Err(QueryDesignError::Parse(error))
                                if error.kind == tablecraft_sql::ParseErrorKind::Limit =>
                            {
                                budget.rejected = true;
                            }
                            parsed => {
                                if let Some(revision) = session.revision.checked_add(1) {
                                    let baseline = session
                                        .return_input
                                        .edit
                                        .as_ref()
                                        .map_or(session.draft.predicate, |edit| edit.baseline);
                                    let complete = parsed.is_ok();
                                    if let Ok(top) = parsed {
                                        session.draft.predicate =
                                            with_return_values(session.draft.predicate, Some(top));
                                    }
                                    session.return_input.edit = Some(Edit {
                                        text: Arc::new(text),
                                        baseline,
                                        complete,
                                    });
                                    session.revision = revision;
                                } else {
                                    budget.rejected = true;
                                }
                            }
                        }
                    }
                }
                let owns_focus = response.has_focus()
                    || ui.memory(|memory| memory.had_focus_last_frame(response.id));
                if enabled
                    && owns_focus
                    && !egui::Popup::is_any_open(ui.ctx())
                    && ui.input_mut(|input| {
                        input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)
                    })
                {
                    if session.return_input.edit.is_some() {
                        if let Some(revision) = session.revision.checked_add(1) {
                            if let Some(edit) = session.return_input.edit.take() {
                                session.draft.predicate = with_return_values(
                                    session.draft.predicate,
                                    return_values(edit.baseline),
                                );
                                session.revision = revision;
                            }
                        } else {
                            budget.rejected = true;
                        }
                    } else {
                        response.surrender_focus();
                    }
                }
                let choices = egui::ComboBox::from_id_salt("query_return_choices")
                    .width(12.0)
                    .selected_text("")
                    .show_ui(ui, |ui| {
                        for value in [
                            None,
                            Some((5, false)),
                            Some((25, false)),
                            Some((100, false)),
                            Some((5, true)),
                            Some((25, true)),
                        ] {
                            let label =
                                display(with_return_values(session.draft.predicate, value), &all);
                            if ui
                                .selectable_label(
                                    return_values(session.draft.predicate) == value,
                                    label,
                                )
                                .clicked()
                            {
                                if let Some(revision) = session.revision.checked_add(1) {
                                    session.draft.predicate =
                                        with_return_values(session.draft.predicate, value);
                                    session.return_input.edit = None;
                                    session.revision = revision;
                                    ui.close();
                                } else {
                                    budget.rejected = true;
                                }
                            }
                        }
                    })
                    .response;
                return_accessibility(ui, &choices, "ribbon-return", None, enabled);
                if !enabled {
                    egui::Popup::close_id(ui.ctx(), egui::Popup::default_response_id(&choices));
                }
                if budget.rejected {
                    session.error = Some(tr(ui, "qbe-limit"));
                }
            });
        });
        self.query_design.session = Some(session);
    }

    pub(super) fn query_design_properties(&mut self, ui: &mut Ui) {
        let enabled = self.query_design_draft().is_some_and(|draft| {
            matches!(
                draft.operation,
                DesignOperation::Select | DesignOperation::Delete
            )
        }) && self.query_design_ready();
        let Some(session) = self.query_design.session.as_mut() else {
            return;
        };
        if !session.properties_open {
            return;
        }
        let mut open = true;
        egui::Window::new(tr(ui, "qbe-property-sheet"))
            .id(ui.make_persistent_id("qbe_query_properties"))
            .default_width(PROPERTY_SHEET_WIDTH)
            .default_pos(egui::pos2(
                (ui.max_rect().right() - PROPERTY_SHEET_WIDTH).max(ui.max_rect().left()),
                ui.max_rect().top(),
            ))
            .open(&mut open)
            .show(ui.ctx(), |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    for records in [false, true] {
                        let key = if records {
                            "qbe-unique-records"
                        } else {
                            "qbe-unique-values"
                        };
                        let delete = session.draft.operation == DesignOperation::Delete;
                        let mut value = if delete && records {
                            session.draft.delete_distinct_row
                        } else if records {
                            unique_records(session.draft.predicate)
                        } else {
                            unique_values(session.draft.predicate)
                        };
                        let mut property = ui
                            .add_enabled_ui(!delete || records, |ui| {
                                ui.checkbox(&mut value, tr(ui, key))
                            })
                            .inner;
                        if delete && !records {
                            property =
                                property.on_disabled_hover_text(tr(ui, "ribbon-unavailable"));
                        }
                        crate::workspace::focus::register(
                            ui,
                            crate::workspace::focus::Pane::Properties,
                            &property,
                            property.has_focus(),
                        );
                        if property.changed() {
                            if let Some(revision) = session.revision.checked_add(1) {
                                if delete {
                                    session.draft.delete_distinct_row = value;
                                } else {
                                    session.draft.predicate = if records {
                                        set_unique_records(session.draft.predicate, value)
                                    } else {
                                        set_unique_values(session.draft.predicate, value)
                                    };
                                }
                                session.revision = revision;
                            } else {
                                session.error = Some(tr(ui, "qbe-limit"));
                            }
                        }
                    }
                    ui.label(tr(ui, "qbe-properties-unavailable"));
                });
            });
        session.properties_open = open;
    }
}

#[cfg(test)]
mod tests;
