//! Working Design commands use the contextual Ribbon and the same typed intents.
use super::{Mode, ResultsOwner};
use crate::localization::tr;
use crate::workspace::ribbon::{self, CommandSize, Icon, command, command_menu, group};
use crate::workspace::{Action, State};
use egui::{Popup, Ui, accesskit::HasPopup};
use tablecraft_builders::query::DesignOperation;

impl State {
    pub(in crate::workspace) fn query_design_context(&self) -> bool {
        self.query_design_request().is_some()
    }

    pub(in crate::workspace) fn query_design_view_menu(
        &mut self,
        ui: &mut Ui,
        actions: &mut Vec<Action>,
    ) {
        let ready = self.query_design_ready();
        let design = self.query_design_visible();
        let results = self.query_design_results_visible();
        let sql = !design && !results;
        let view = command_menu(
            ui,
            if design {
                Icon::ViewDatasheet
            } else {
                Icon::ViewDesign
            },
            &tr(ui, "ribbon-view"),
            ready,
            CommandSize::Large,
        );
        if !view.enabled() {
            Popup::close_id(ui.ctx(), Popup::default_response_id(&view));
        } else {
            Popup::menu(&view).show(|ui| {
                if command(
                    ui,
                    Icon::ViewDatasheet,
                    &tr(ui, "ribbon-datasheet"),
                    !results && self.query_data.is_some(),
                    CommandSize::Small,
                )
                .clicked()
                {
                    let session = self
                        .query_design
                        .session
                        .get_or_insert_with(Default::default);
                    let owner = if session.mode.owns_design() {
                        ResultsOwner::Design
                    } else {
                        ResultsOwner::Sql
                    };
                    session.mode = Mode::Results(owner);
                    ui.close();
                }
                if command(
                    ui,
                    Icon::ViewDesign,
                    &tr(ui, "query-design-view"),
                    !design,
                    CommandSize::Small,
                )
                .clicked()
                {
                    if let Some(action) = self.show_query_design() {
                        actions.push(action);
                    }
                    ui.close();
                }
                if command(
                    ui,
                    Icon::QuerySelect,
                    &tr(ui, "query-sql-view"),
                    !sql,
                    CommandSize::Small,
                )
                .clicked()
                {
                    if let Some(action) = self.show_query_design_sql() {
                        actions.push(action);
                    }
                    ui.close();
                }
            });
        }
        let expanded = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&view));
        ui.ctx().accesskit_node_builder(view.id, |node| {
            node.set_has_popup(HasPopup::Menu);
            node.set_expanded(expanded);
        });
    }

    pub(in crate::workspace) fn query_design_ribbon(
        &mut self,
        ui: &mut Ui,
        actions: &mut Vec<Action>,
    ) {
        let ready = self.query_design_ready();
        ribbon::strip(ui, |ui| {
            group(ui, &tr(ui, "ribbon-views"), |ui| {
                self.query_design_view_menu(ui, actions);
            });
            group(ui, &tr(ui, "qbe-results-group"), |ui| {
                let run = if self.query_ready() && ready {
                    Some(Action::Query)
                } else if self.query_design_results_visible()
                    && self
                        .query_design_draft()
                        .is_none_or(|draft| draft.columns.is_empty())
                {
                    // A cached raw-SQL result does not establish an authored
                    // QBE draft. SQL View retains the existing rerun route.
                    None
                } else {
                    self.query_design_run_action()
                };
                if command(
                    ui,
                    Icon::Run,
                    &tr(ui, "query-run"),
                    run.is_some(),
                    CommandSize::Large,
                )
                .clicked()
                    && let Some(action) = run
                {
                    actions.push(action);
                }
            });
            group(ui, &tr(ui, "ribbon-query-type"), |ui| {
                ui.horizontal_top(|ui| {
                    for column in [
                        &[
                            (Icon::QuerySelect, "ribbon-query-select"),
                            (Icon::QueryMakeTable, "ribbon-query-make-table"),
                            (Icon::QueryAppend, "ribbon-query-append"),
                        ][..],
                        &[
                            (Icon::QueryUpdate, "ribbon-query-update"),
                            (Icon::QueryCrosstab, "ribbon-query-crosstab"),
                            (Icon::QueryDelete, "ribbon-query-delete"),
                        ][..],
                        &[
                            (Icon::QueryUnion, "ribbon-query-union"),
                            (Icon::QueryPassThrough, "ribbon-query-pass-through"),
                            (Icon::QueryDefinition, "ribbon-query-definition"),
                        ][..],
                    ] {
                        ui.vertical(|ui| {
                            for (icon, key) in column {
                                let operation = match *key {
                                    "ribbon-query-select" => Some(DesignOperation::Select),
                                    "ribbon-query-update" => Some(DesignOperation::Update),
                                    "ribbon-query-delete" => Some(DesignOperation::Delete),
                                    _ => None,
                                };
                                if let Some(operation) = operation {
                                    let selected = self
                                        .query_design_draft()
                                        .is_some_and(|draft| draft.operation == operation);
                                    if ribbon::command_toggle(
                                        ui,
                                        *icon,
                                        &tr(ui, key),
                                        self.can_set_query_design_operation(operation),
                                        selected,
                                        CommandSize::Small,
                                    )
                                    .clicked()
                                    {
                                        self.set_query_design_operation(operation);
                                    }
                                } else {
                                    ribbon::unavailable_command(
                                        ui,
                                        &self.localizer,
                                        *icon,
                                        key,
                                        CommandSize::Small,
                                    );
                                }
                            }
                        });
                    }
                });
            });
            group(ui, &tr(ui, "qbe-setup-group"), |ui| {
                ui.horizontal_top(|ui| {
                    if command(
                        ui,
                        Icon::AddTables,
                        &tr(ui, "qbe-add-tables"),
                        ready && self.query_design_visible(),
                        CommandSize::Large,
                    )
                    .clicked()
                    {
                        self.show_query_design_tables();
                    }
                    ui.vertical(|ui| {
                        for (icon, key) in [
                            (Icon::InsertRows, "ribbon-insert-rows"),
                            (Icon::DeleteRows, "ribbon-delete-rows"),
                            (Icon::Builder, "qbe-builder"),
                        ] {
                            ribbon::unavailable_command(
                                ui,
                                &self.localizer,
                                icon,
                                key,
                                CommandSize::Small,
                            );
                        }
                    });
                    ui.vertical(|ui| {
                        for (icon, key) in [
                            (Icon::InsertColumns, "ribbon-insert-columns"),
                            (Icon::DeleteColumns, "ribbon-delete-columns"),
                        ] {
                            ribbon::unavailable_command(
                                ui,
                                &self.localizer,
                                icon,
                                key,
                                CommandSize::Small,
                            );
                        }
                        self.query_design_return_control(ui);
                    });
                });
            });
            group(ui, &tr(ui, "qbe-show-hide-group"), |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        let design_ready = ready
                            && self.query_design_visible()
                            && self
                                .query_design_draft()
                                .is_some_and(|draft| draft.operation == DesignOperation::Select);
                        let available =
                            !design_ready || self.query_design_totals_toggle_available();
                        let totals = ribbon::command_toggle(
                            ui,
                            Icon::Sum,
                            &tr(ui, "qbe-totals"),
                            design_ready && available,
                            self.query_design_draft().is_some_and(|draft| draft.totals),
                            CommandSize::Small,
                        );
                        if !available {
                            let reason = tr(ui, "qbe-totals-off-unavailable");
                            let description = format!("{}\n{reason}", tr(ui, "ribbon-unavailable"));
                            ui.ctx().accesskit_node_builder(totals.id, |node| {
                                node.set_description(description);
                            });
                            totals.on_disabled_hover_text(reason);
                        } else if totals.clicked() {
                            self.toggle_query_design_totals();
                        }
                        if command(
                            ui,
                            Icon::Properties,
                            &tr(ui, "qbe-property-sheet"),
                            ready
                                && self.query_design_visible()
                                && self.query_design_draft().is_some_and(|draft| {
                                    matches!(
                                        draft.operation,
                                        DesignOperation::Select | DesignOperation::Delete
                                    )
                                }),
                            CommandSize::Small,
                        )
                        .clicked()
                            && let Some(session) = self.query_design.session.as_mut()
                        {
                            session.properties_open = !session.properties_open;
                        }
                        if command(
                            ui,
                            Icon::Parameters,
                            &tr(ui, "qbe-parameters"),
                            self.can_edit_query_design_declarations(),
                            CommandSize::Small,
                        )
                        .clicked()
                        {
                            self.begin_query_design_declarations();
                        }
                    });
                    ribbon::unavailable_command(
                        ui,
                        &self.localizer,
                        Icon::TableNames,
                        "ribbon-table-names",
                        CommandSize::Small,
                    );
                });
            });
        });
    }
}

#[cfg(test)]
mod tests;
