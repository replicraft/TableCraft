//! Explicit Add observes source metadata; choosing a list entry never executes it.
use super::source::Filter;
use super::{QueryDesignRequest, QueryDesignSource, Session};
use crate::localization::tr;
use crate::workspace::{Action, Database, SavedQuery, SavedQueryTarget, State, click, diagnostics};
use egui::{Frame, ScrollArea, Ui};
use std::sync::Arc;

const TABLE_ROW_HEIGHT: f32 = 18.0;
const TABLE_LIST_HEIGHT: f32 = 360.0;
const MIN_TABLE_LIST_HEIGHT: f32 = 100.0;
const DIALOG_VERTICAL_RESERVE: f32 = 200.0;
const DIALOG_WIDTH: f32 = 350.0;
const DIALOG_VIEWPORT_MARGIN: f32 = 48.0;
const FOOTER_BUTTON_WIDTH: f32 = 85.0;

#[derive(Clone, Copy)]
enum Choice<'a> {
    Table(&'a str),
    Query(&'a SavedQuery),
}

impl<'a> Choice<'a> {
    fn name(self) -> &'a str {
        match self {
            Self::Table(name) => name,
            Self::Query(query) => &query.name,
        }
    }

    fn key(self) -> (u8, u128, &'a str) {
        match self {
            Self::Table(name) => (0, 0, name),
            Self::Query(query) => (1, query.object_id, &query.name),
        }
    }

    fn matches(self, source: &QueryDesignSource, revision: u64) -> bool {
        match (self, source) {
            (Self::Table(name), QueryDesignSource::TableName(actual)) => name == actual,
            (Self::Query(query), QueryDesignSource::SavedQuery(target)) => {
                target.document_revision == revision
                    && target.object_id == query.object_id
                    && target.name == query.name
            }
            _ => false,
        }
    }

    fn own(self, revision: u64) -> QueryDesignSource {
        // NO_CLONE: The selected immutable identity outlives this catalog borrow
        // and must survive modal frames, issued worker requests and cancellation.
        match self {
            Self::Table(name) => QueryDesignSource::TableName(name.to_owned()),
            Self::Query(query) => QueryDesignSource::SavedQuery(SavedQueryTarget {
                document_revision: revision,
                object_id: query.object_id,
                name: query.name.to_owned(),
            }),
        }
    }
}

fn choices(database: &Database, filter: Filter) -> impl Iterator<Item = Choice<'_>> {
    let tables = database
        .tables
        .iter()
        .filter(move |table| filter.tables() && table.local && !table.system)
        .map(|table| Choice::Table(table.name.as_str()));
    let queries = database
        .queries
        .iter()
        .filter(move |query| filter.queries() && !query.system)
        .map(Choice::Query);
    tables.chain(queries)
}

fn describe(request: &QueryDesignRequest, source: &Arc<QueryDesignSource>) -> Action {
    // NO_CLONE: The issued action needs its exact tab/draft witness and shared
    // immutable source after the modal retains its own independent selection.
    Action::DescribeQueryDesign {
        request: request.clone(),
        source: Arc::clone(source),
    }
}

fn row(
    ui: &mut Ui,
    session: &mut Session,
    request: &QueryDesignRequest,
    choice: Choice<'_>,
    pending: bool,
    actions: &mut Vec<Action>,
) -> bool {
    let revision = request.target.document_revision;
    let selected = session
        .picker
        .selected
        .as_ref()
        .is_some_and(|source| choice.matches(source, revision));
    let reason = session
        .picker
        .unavailable
        .iter()
        .find(|entry| {
            entry.document_revision == revision && choice.matches(&entry.source, revision)
        })
        .map(|entry| entry.reason);
    let response = ui
        .push_id(choice.key(), |ui| {
            ui.add_enabled(
                !pending && reason.is_none(),
                egui::Button::selectable(selected, "")
                    .left_text(choice.name())
                    .corner_radius(0.0)
                    .min_size(egui::vec2(ui.available_width(), TABLE_ROW_HEIGHT)),
            )
        })
        .inner;
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_label(choice.name()));
    let response = if let Some(reason) = reason {
        response.on_disabled_hover_text(tr(ui, reason.key()))
    } else {
        response
    };
    if !response.clicked() {
        return false;
    }
    if !selected {
        session.picker.selected = Some(Arc::new(choice.own(revision)));
    }
    if click::activate(ui, &response, &mut session.click_pair)
        && let Some(source) = &session.picker.selected
    {
        actions.push(describe(request, source));
    }
    true
}

impl State {
    pub(in crate::workspace) fn query_design_dialog(
        &mut self,
        context: &egui::Context,
        actions: &mut Vec<Action>,
    ) {
        if !self.query_design_dialog_open() {
            return;
        }
        let request = self.query_design_request().expect("source-bound dialog");
        let pending = self.query_design_request_id();
        let database = self.database.as_ref().expect("current source");
        let mut session = self
            .query_design
            .session
            .take()
            .expect("open Add Tables dialog");
        session
            .picker
            .unavailable
            .retain(|entry| entry.document_revision == database.document_revision);
        let mut close = false;
        let mut row_clicked = false;
        egui::Modal::new(egui::Id::new(("query_design_tables", request.tab.id))).show(
            context,
            |ui| {
                ui.set_width(
                    DIALOG_WIDTH.min(context.content_rect().width() - DIALOG_VIEWPORT_MARGIN),
                );
                ui.heading(tr(ui, "qbe-add-tables"));
                ui.horizontal(|ui| {
                    for (filter, key) in [
                        (Filter::Tables, "qbe-tables"),
                        (Filter::Queries, "qbe-queries"),
                        (Filter::Both, "qbe-both"),
                    ] {
                        if ui
                            .add_enabled(
                                pending.is_none(),
                                egui::Button::selectable(
                                    session.picker.filter == filter,
                                    tr(ui, key),
                                ),
                            )
                            .clicked()
                        {
                            session.picker.filter = filter;
                            session.picker.selected = None;
                            session.click_pair = None;
                        }
                    }
                });
                if session.picker.selected.as_ref().is_none_or(|source| {
                    !session.picker.filter.contains(source) || !source.current(database)
                }) {
                    session.picker.selected = choices(database, session.picker.filter)
                        .next()
                        .map(|choice| Arc::new(choice.own(database.document_revision)));
                }
                let list_height = TABLE_LIST_HEIGHT
                    .min(context.content_rect().height() - DIALOG_VERTICAL_RESERVE)
                    .max(MIN_TABLE_LIST_HEIGHT);
                Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ScrollArea::vertical()
                        .max_height(list_height)
                        .min_scrolled_height(list_height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for choice in choices(database, session.picker.filter) {
                                row_clicked |= row(
                                    ui,
                                    &mut session,
                                    &request,
                                    choice,
                                    pending.is_some(),
                                    actions,
                                );
                            }
                        });
                });
                if let Some(error) = &session.error {
                    diagnostics::show(ui, ui.make_persistent_id("query_design_table_error"), error);
                }
                let labels = [tr(ui, "qbe-add"), tr(ui, "qbe-close")];
                let font = egui::TextStyle::Button.resolve(ui.style());
                let width = labels
                    .iter()
                    .map(|label| {
                        // NO_CLONE: Each layout consumes an owned toolkit label/font;
                        // the retained labels and descriptor are needed by both buttons.
                        ui.painter()
                            .layout_no_wrap(label.clone(), font.clone(), ui.visuals().text_color())
                            .size()
                            .x
                            + 2.0 * ui.spacing().button_padding.x
                    })
                    .map(|width| width.max(FOOTER_BUTTON_WIDTH))
                    .sum::<f32>()
                    + ui.spacing().item_spacing.x;
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - width).max(0.0));
                    let reason = session.picker.selected.as_ref().and_then(|source| {
                        session.picker.reason(source, database.document_revision)
                    });
                    let add = ui.add_enabled(
                        pending.is_none() && session.picker.selected.is_some() && reason.is_none(),
                        egui::Button::new(tr(ui, "qbe-add"))
                            .min_size(egui::vec2(FOOTER_BUTTON_WIDTH, 0.0)),
                    );
                    let add = if let Some(reason) = reason {
                        add.on_disabled_hover_text(tr(ui, reason.key()))
                    } else {
                        add
                    };
                    if add.clicked()
                        && let Some(source) = &session.picker.selected
                    {
                        session.click_pair = None;
                        actions.push(describe(&request, source));
                    }
                    close |= ui
                        .add(
                            egui::Button::new(tr(ui, "qbe-close"))
                                .min_size(egui::vec2(FOOTER_BUTTON_WIDTH, 0.0)),
                        )
                        .clicked();
                });
                close |= ui
                    .input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            },
        );
        if !row_clicked && context.input(|input| input.pointer.any_released()) {
            session.click_pair = None;
        }
        if close {
            session.click_pair = None;
            session.add_tables = false;
            if let Some(request_id) = pending {
                actions.push(Action::CancelQueryDesign { request_id });
            }
        }
        self.query_design.session = Some(session);
    }
}

#[cfg(test)]
mod tests;
