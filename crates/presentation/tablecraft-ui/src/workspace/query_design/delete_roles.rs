//! Typed DELETE grid roles are draft changes, never backend action dispatch.
use crate::{
    localization::tr,
    workspace::focus::{self, Pane},
};
use egui::Ui;
use tablecraft_builders::query::{DesignColumn, DesignDeleteRole, DesignExpression};

pub(super) fn column(
    ui: &mut Ui,
    column: &DesignColumn,
    index: usize,
    enabled: bool,
) -> Option<DesignDeleteRole> {
    let mut selected = None;
    let mut response = ui
        .add_enabled_ui(enabled, |ui| {
            egui::ComboBox::from_id_salt("qbe_delete_role")
                .selected_text(tr(ui, key(column.delete_role)))
                .show_ui(ui, |ui| {
                    for role in [DesignDeleteRole::From, DesignDeleteRole::Where] {
                        let allowed = role != DesignDeleteRole::From
                            || matches!(column.expression, DesignExpression::AllFields(_));
                        if ui
                            .add_enabled_ui(allowed, |ui| {
                                ui.selectable_label(column.delete_role == role, tr(ui, key(role)))
                            })
                            .inner
                            .on_disabled_hover_text(tr(ui, "qbe-delete-role-invalid"))
                            .clicked()
                        {
                            if column.delete_role != role {
                                selected = Some(role);
                            }
                            ui.close();
                        }
                    }
                })
                .response
        })
        .inner;
    if !enabled {
        response = response.on_disabled_hover_text(tr(ui, "qbe-finish-field-edit"));
    }
    let label = format!("{} {}", tr(ui, "qbe-delete"), index + 1);
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_label(label));
    focus::register(ui, Pane::QueryGrid, &response, response.has_focus());
    selected
}

fn key(role: DesignDeleteRole) -> &'static str {
    match role {
        DesignDeleteRole::From => "qbe-delete-from",
        DesignDeleteRole::Where => "qbe-delete-where",
    }
}
