//! Independent DELETE role/cell reconstruction and complete append preservation.
use super::super::SourcePolicy;
use super::capture_source;
use crate::{
    DeleteQueryCreationDefinition, NativeDeleteQueryDeclaration, NativeImage, QueryAttribute as A,
    QueryCreationError,
    header::check,
    queries::{
        creation::{
            declaration::prompt_error, kind::QueryFamily, source_identity::QuerySourceIdentity,
        },
        parameter_prompt::requires_brackets,
    },
    table::mutation::query_creation::{
        local_source,
        proof::{self, Expected},
    },
};
use tablecraft_core::limits::ResourceBudget;

#[expect(
    clippy::too_many_arguments,
    reason = "Keep independent images, declaration, source identity and source policy explicit."
)]
pub(super) fn verify(
    before: &NativeImage,
    after: &NativeImage,
    native_id: i32,
    definition: &DeleteQueryCreationDefinition,
    selected: &QuerySourceIdentity,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let original = capture_source(before, definition.declaration(), budget, cancelled)?;
    let fresh = capture_source(after, definition.declaration(), budget, cancelled)?;
    local_source::equal(selected, &original, budget, cancelled)?;
    local_source::equal(&original, &fresh, budget, cancelled)?;
    proof::append::verify(
        before,
        after,
        proof::append::QueryAppend {
            family: QueryFamily::Delete,
            source_policy: policy,
            native_id,
            name: definition.name(),
            captured_at: definition.captured_at(),
            added: definition
                .declaration()
                .fragment_count()
                .ok_or(QueryCreationError::Definition)?,
        },
        |position, budget, cancelled| {
            expected_at(
                definition.declaration(),
                native_id,
                position,
                budget,
                cancelled,
            )
        },
        budget,
        cancelled,
    )
}

pub(in crate::table::mutation::query_creation) fn expected_at<'a>(
    definition: &'a NativeDeleteQueryDeclaration,
    native_id: i32,
    mut position: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Expected<'a>, QueryCreationError> {
    check(budget, cancelled)?;
    let boundary = |attribute| Expected::DeleteBoundary {
        native_id,
        attribute,
        star: definition.targets().is_none(),
        distinct_row: definition.distinct_row(),
    };
    if position < 2 {
        return Ok(boundary(if position == 0 { A::Start } else { A::Type }));
    }
    position -= 2;
    if let Some(parameter) = definition.parameters().get(position) {
        return Ok(Expected::SelectParameter {
            native_id,
            prompt: parameter.name(),
            bracketed: requires_brackets(parameter.name(), budget, cancelled)
                .map_err(prompt_error)?,
            data_type: parameter.data_type(),
            ordinal: ordinal(position)?,
        });
    }
    position -= definition.parameters().len();
    if position == 0 {
        return Ok(boundary(A::Flags));
    }
    position -= 1;
    if position == 0 {
        return Ok(Expected::LocalTable {
            native_id,
            table: definition.table(),
            alias: definition.source_alias(),
            ordinal: 1,
        });
    }
    position -= 1;
    let targets = definition.targets().unwrap_or_default();
    if let Some(expression) = targets.get(position) {
        return Ok(Expected::DeleteTarget {
            native_id,
            expression,
            ordinal: ordinal(position)?,
        });
    }
    position -= targets.len();
    if let Some(expression) = definition.selection() {
        if position == 0 {
            return Ok(Expected::SelectExpression {
                native_id,
                attribute: A::Where,
                expression,
                alias: None,
                ordinal: 1,
            });
        }
        position -= 1;
    }
    if position == 0 {
        return Ok(boundary(A::End));
    }
    Err(QueryCreationError::Definition)
}

fn ordinal(position: usize) -> Result<u32, QueryCreationError> {
    u32::try_from(position)
        .ok()
        .and_then(|value| value.checked_add(1))
        .ok_or(QueryCreationError::Definition)
}

#[cfg(test)]
mod tests;
