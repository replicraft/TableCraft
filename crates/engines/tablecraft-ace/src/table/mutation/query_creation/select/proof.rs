//! Independent declared-role reconstruction and freshly captured source identity.
use super::super::SourcePolicy;
use super::capture_source;
use crate::{
    NativeImage, NativeSelectQueryProjection, QueryAttribute, QueryCreationError,
    SelectQueryCreationDefinition,
    header::check,
    queries::{
        creation::{declaration::prompt_error, source_identity::QuerySourceIdentity},
        parameter_prompt::requires_brackets,
        select::view::{Relations, SelectView},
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
    definition: &SelectQueryCreationDefinition,
    selected: &QuerySourceIdentity,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let original = capture_source(before, definition, budget, cancelled)?;
    let fresh = capture_source(after, definition, budget, cancelled)?;
    local_source::equal(selected, &original, budget, cancelled)?;
    local_source::equal(&original, &fresh, budget, cancelled)?;
    proof::append::verify(
        before,
        after,
        proof::append::QueryAppend {
            family: crate::queries::creation::kind::QueryFamily::Select,
            source_policy: policy,
            native_id,
            name: definition.name(),
            captured_at: definition.captured_at(),
            added: definition.fragment_count()?,
        },
        |ordinal, budget, cancelled| {
            expected_at(
                definition.declaration(),
                native_id,
                ordinal,
                budget,
                cancelled,
            )
        },
        budget,
        cancelled,
    )
}

pub(in crate::table::mutation::query_creation) fn expected_at<'a>(
    definition: impl Into<SelectView<'a>>,
    native_id: i32,
    mut position: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Expected<'a>, QueryCreationError> {
    check(budget, cancelled)?;
    let definition = definition.into();
    match position {
        0 => {
            return Ok(Expected::SelectBoundary {
                native_id,
                attribute: QueryAttribute::Start,
            });
        }
        1 => {
            return Ok(Expected::SelectBoundary {
                native_id,
                attribute: QueryAttribute::Type,
            });
        }
        _ => position -= 2,
    }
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
        return Ok(Expected::SelectFlags {
            native_id,
            predicate: definition.predicate(),
        });
    }
    position -= 1;
    let relations = definition
        .relation_count()
        .ok_or(QueryCreationError::Preservation)?;
    if position < relations {
        return expected_relation(definition.relations, native_id, position, budget, cancelled);
    }
    position -= relations;
    if let Some(projection) = definition.projections().get(position) {
        return Ok(match projection {
            NativeSelectQueryProjection::Source(field) => Expected::LocalColumn {
                native_id,
                field,
                ordinal: ordinal(position)?,
            },
            NativeSelectQueryProjection::Expression { expression, alias } => {
                Expected::SelectExpression {
                    native_id,
                    attribute: QueryAttribute::Column,
                    expression,
                    alias: alias.as_deref(),
                    ordinal: ordinal(position)?,
                }
            }
        });
    }
    position -= definition.projections().len();
    if let Some(expression) = definition.selection() {
        if position == 0 {
            return Ok(Expected::SelectExpression {
                native_id,
                attribute: QueryAttribute::Where,
                expression,
                alias: None,
                ordinal: 1,
            });
        }
        position -= 1;
    }
    if let Some(expression) = definition.group_by().get(position) {
        return Ok(Expected::SelectExpression {
            native_id,
            attribute: QueryAttribute::GroupBy,
            expression,
            alias: None,
            ordinal: ordinal(position)?,
        });
    }
    position -= definition.group_by().len();
    if let Some(expression) = definition.having() {
        if position == 0 {
            return Ok(Expected::SelectExpression {
                native_id,
                attribute: QueryAttribute::Having,
                expression,
                alias: None,
                ordinal: 1,
            });
        }
        position -= 1;
    }
    if let Some(sort) = definition.order_by().get(position) {
        return Ok(Expected::SelectExpression {
            native_id,
            attribute: QueryAttribute::OrderBy,
            expression: sort.expression(),
            alias: sort.descending().then_some("D"),
            ordinal: ordinal(position)?,
        });
    }
    position -= definition.order_by().len();
    if position == 0 {
        Ok(Expected::SelectBoundary {
            native_id,
            attribute: QueryAttribute::End,
        })
    } else {
        Err(QueryCreationError::Preservation)
    }
}

fn ordinal(position: usize) -> Result<u32, QueryCreationError> {
    u32::try_from(position)
        .ok()
        .and_then(|value| value.checked_add(1))
        .ok_or(QueryCreationError::Preservation)
}

fn expected_relation<'a>(
    relations: Relations<'a>,
    native_id: i32,
    position: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Expected<'a>, QueryCreationError> {
    check(budget, cancelled)?;
    match relations {
        Relations::Single { table, alias } if position == 0 => Ok(Expected::LocalTable {
            native_id,
            table,
            alias,
            ordinal: 1,
        }),
        Relations::Forest { sources, nodes, .. } => {
            if let Some(source) = sources.get(position) {
                return Ok(Expected::LocalTable {
                    native_id,
                    table: source.table(),
                    alias: source.alias(),
                    ordinal: ordinal(position)?,
                });
            }
            let selected = position - sources.len();
            let mut joins = 0;
            for node in nodes {
                check(budget, cancelled)?;
                let crate::NativeRelationalSelectNode::Join {
                    left_endpoint_occurrence,
                    right_endpoint_occurrence,
                    kind,
                    condition,
                    ..
                } = node
                else {
                    continue;
                };
                if joins != selected {
                    joins += 1;
                    continue;
                }
                let left = sources
                    .get(*left_endpoint_occurrence as usize)
                    .ok_or(QueryCreationError::Preservation)?;
                let right = sources
                    .get(*right_endpoint_occurrence as usize)
                    .ok_or(QueryCreationError::Preservation)?;
                return Ok(Expected::LocalJoin {
                    native_id,
                    left: left.label(),
                    right: right.label(),
                    expression: condition,
                    flag: kind.native_flag(),
                    ordinal: ordinal(selected)?,
                });
            }
            Err(QueryCreationError::Preservation)
        }
        _ => Err(QueryCreationError::Preservation),
    }
}
