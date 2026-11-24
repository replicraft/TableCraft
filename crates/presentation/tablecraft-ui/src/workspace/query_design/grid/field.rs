//! Field-row authoring retains exact text until checked commit or explicit Cancel.
use super::{InputBudget, bounded_input};
use crate::localization::tr;
use crate::workspace::focus::{self, Pane};
use crate::workspace::query_design::{
    context_menu,
    field_inputs::{FieldInputs, copy_text, payload_bytes},
};
use egui::{EventFilter, Response, Ui};
use std::borrow::Cow;
use tablecraft_builders::query::{
    DesignColumn, DesignExpression, DesignOperation, DesignSource, DesignTableMetadata,
    QueryDesignDraft, QueryDesignError, edit_field_operand, field_cell_complete, field_cell_text,
    parse_field_cell, validate_delete_operand,
};

pub(super) struct Cell<'a> {
    pub draft: &'a mut QueryDesignDraft,
    pub metadata: &'a [DesignTableMetadata],
    pub index: usize,
    pub error: &'a mut Option<&'static str>,
}

pub(super) fn show(
    ui: &mut Ui,
    cell: Cell<'_>,
    inputs: &mut FieldInputs,
    budget: &mut InputBudget,
) -> (Response, bool, bool) {
    let Cell {
        draft,
        metadata,
        index,
        error,
    } = cell;
    let column = &draft.columns[index];
    let reveal = inputs.reveal == Some(index);
    if reveal {
        inputs.reveal = None;
    }
    let display = inputs
        .text(index)
        .map(Cow::Borrowed)
        .map(Ok)
        .unwrap_or_else(|| field_cell_text(column));
    let Ok(display) = display else {
        budget.rejected = true;
        return (ui.label(tr(ui, "qbe-limit")), false, false);
    };
    let original = display.as_ref();
    let mut text = Cow::Borrowed(original);
    let Ok(cost) = inputs.edit_cost(index, column) else {
        budget.rejected = true;
        return (ui.label(tr(ui, "qbe-limit")), false, false);
    };
    let previous_budget = budget.remaining;
    // Display punctuation is not a change. Allow no-op replacement at the
    // boundary; a changed candidate must still pay its complete raw bytes.
    let response = bounded_input(
        ui,
        &mut text,
        "qbe-field-input",
        cost.max(original.len()),
        budget,
        // Escape must reach this editor before egui's begin-pass focus
        // navigation surrenders focus. Preserve TextEdit's arrow/Tab policy.
        Some(EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            escape: true,
            ..EventFilter::default()
        }),
    );
    focus::register(
        ui,
        Pane::QueryGrid,
        &response,
        index == 0 || response.has_focus(),
    );
    if reveal && !response.has_focus() {
        response.request_focus();
    }
    let changed_text = (response.changed() && text.as_ref() != original).then(|| text.into_owned());
    drop(display);
    let mut changed = false;
    if let Some(text) = changed_text {
        // A current bound Field is logical query data, not a stale focus or
        // native capability. Recheck it through the owner against fresh metadata.
        // Never reconstruct a source from the explicit-Cancel baseline.
        let current_source = match &column.expression {
            DesignExpression::Field(field) => Some(field.source_id),
            DesignExpression::AllFields(source) => *source,
            DesignExpression::Expression(_) => None,
        };
        let hint = inputs.source_hint(index).or(current_source);
        let prepared = if text.len() > previous_budget.saturating_add(cost) {
            Err(QueryDesignError::Limit)
        } else {
            prepare(&draft.sources, metadata, column, &text, hint)
        };
        match prepared {
            Ok(mut prepared) => {
                let mut mode = draft.delete_target_mode;
                if draft.operation == DesignOperation::Delete
                    && let Some(value) = &prepared
                {
                    let expression = value.expression.as_ref().unwrap_or(&column.expression);
                    match validate_delete_operand(draft, index, column.delete_role, expression) {
                        Ok(qualified) => mode = qualified,
                        Err(_) => {
                            // Keep the raw candidate visible, but never publish
                            // half of a role/operand/target-mode transaction.
                            prepared = None;
                            *error = Some("qbe-delete-role-invalid");
                        }
                    }
                }
                let complete = prepared.is_some();
                let retained_hint = match prepared
                    .as_ref()
                    .and_then(|value| value.expression.as_ref())
                {
                    Some(DesignExpression::Expression(_)) => None,
                    _ => hint,
                };
                if inputs
                    .record(
                        index,
                        column,
                        draft.delete_target_mode,
                        text,
                        complete,
                        retained_hint,
                    )
                    .is_ok()
                {
                    if let Some(prepared) = prepared {
                        let column = &mut draft.columns[index];
                        column.alias = prepared.alias;
                        if let Some(expression) = prepared.expression {
                            column.expression = expression;
                        }
                        draft.delete_target_mode = mode;
                    }
                    // Incomplete syntax is retained authoring data with its
                    // own revision; it grants no authority to the old model.
                    match inputs.edit_cost(index, &draft.columns[index]) {
                        Ok(next_cost) => {
                            budget.remaining = previous_budget
                                .saturating_add(cost)
                                .saturating_sub(next_cost)
                        }
                        Err(QueryDesignError::Limit) => budget.rejected = true,
                        Err(_) => *error = Some("qbe-delete-role-invalid"),
                    }
                    changed = true;
                } else {
                    budget.remaining = previous_budget;
                    budget.rejected = true;
                }
            }
            Err(_) => {
                // Hard parser/allocation limits reject this entire candidate,
                // preserving the prior raw text, model and draft revision.
                budget.remaining = previous_budget;
                budget.rejected = true;
            }
        }
    } else {
        budget.remaining = previous_budget;
    }
    if response.lost_focus() {
        inputs.blur(index);
    }
    // A newly requested focus has no lock filter until the next pass. egui can
    // therefore release it on Escape before this widget renders; retain the
    // exact previous-frame owner instead of another recently blurred field.
    let owned_focus =
        response.has_focus() || ui.memory(|memory| memory.had_focus_last_frame(response.id));
    if ui.is_enabled()
        && owned_focus
        && !egui::Popup::is_any_open(ui.ctx())
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    {
        if inputs.has(index) {
            match cancel(inputs, index, draft, budget) {
                Ok(cancelled) => {
                    changed |= cancelled;
                    if cancelled && !response.has_focus() {
                        response.request_focus();
                    }
                }
                Err(QueryDesignError::Limit) => budget.rejected = true,
                Err(_) => *error = Some("qbe-delete-role-invalid"),
            }
        } else {
            // With no retained edit, keep the ordinary Escape focus behavior.
            response.surrender_focus();
        }
    }
    let mut remove = false;
    context_menu::show(ui, &response, |ui, keyboard_open| {
        if inputs.has(index) && ui.button(tr(ui, "qbe-cancel-field-edit")).clicked() {
            match cancel(inputs, index, draft, budget) {
                Ok(cancelled) => changed |= cancelled,
                Err(QueryDesignError::Limit) => budget.rejected = true,
                Err(_) => *error = Some("qbe-delete-role-invalid"),
            }
            ui.close();
        }
        // The Field row is the single authoring owner while raw text exists.
        // A second alias editor must not overwrite an unresolved operand.
        ui.add_enabled_ui(!inputs.has(index), |ui| {
            let column = &mut draft.columns[index];
            let mut alias = Cow::Borrowed(column.alias.as_deref().unwrap_or(""));
            ui.label(tr(ui, "qbe-alias"));
            let alias_input = bounded_input(
                ui,
                &mut alias,
                "qbe-alias-input",
                column.alias.as_ref().map_or(0, String::len),
                budget,
                None,
            );
            if keyboard_open && !inputs.has(index) {
                alias_input.request_focus();
            }
            if alias_input.changed() {
                column.alias = (!alias.is_empty()).then(|| alias.into_owned());
                changed = true;
            }
        })
        .response
        .on_disabled_hover_text(tr(ui, "qbe-finish-field-edit"));
        if ui.button(tr(ui, "qbe-remove-column")).clicked() {
            remove = true;
            ui.close();
        }
    });
    (response, changed, remove)
}

struct Prepared {
    alias: Option<String>,
    expression: Option<DesignExpression>,
}

fn prepare(
    sources: &[DesignSource],
    metadata: &[DesignTableMetadata],
    column: &DesignColumn,
    text: &str,
    hint: Option<u64>,
) -> Result<Option<Prepared>, QueryDesignError> {
    let (alias, operand) = match parse_field_cell(text) {
        Ok(parsed) => parsed,
        Err(QueryDesignError::Limit) => return Err(QueryDesignError::Limit),
        Err(_) => return Ok(None),
    };
    // NO_CLONE: The parsed mutable operand and retained exact authoring text
    // have independent lifetimes. The builder owns all field/source grammar.
    let proposed = edit_field_operand(sources, metadata, hint, copy_text(operand)?)?;
    let complete = match &proposed {
        DesignExpression::Field(_) | DesignExpression::AllFields(_) => !operand.is_empty(),
        DesignExpression::Expression(_) => field_cell_complete(text)?,
    };
    if !complete {
        return Ok(None);
    }
    let previous = field_cell_text(column)?;
    let (_, previous_operand) = parse_field_cell(&previous)?;
    let expression = if operand == previous_operand {
        // An alias-only edit preserves the existing semantic expression. This
        // does not restore a revoked source hint from a Cancel baseline.
        None
    } else {
        Some(proposed)
    };
    Ok(Some(Prepared { alias, expression }))
}

fn cancel(
    inputs: &mut FieldInputs,
    index: usize,
    draft: &mut QueryDesignDraft,
    budget: &mut InputBudget,
) -> Result<bool, QueryDesignError> {
    let previous = inputs.edit_cost(index, &draft.columns[index])?;
    let cancelled = inputs.cancel(index, draft)?;
    if cancelled {
        let restored = payload_bytes(&draft.columns[index])?;
        budget.remaining = budget
            .remaining
            .saturating_add(previous)
            .saturating_sub(restored);
    }
    Ok(cancelled)
}
