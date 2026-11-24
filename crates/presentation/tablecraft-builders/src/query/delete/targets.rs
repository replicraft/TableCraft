//! One target owner: grid roles retain ordered wildcards and genuine global absence.
use super::super::{
    DesignDeleteRole, DesignDeleteTargetMode, DesignExpression, QueryDesignDraft, QueryDesignError,
    build::{name, source_name},
    operation::delete_default_role,
};
use tablecraft_sql::select::Name;

struct Proposed<'a> {
    index: usize,
    role: DesignDeleteRole,
    expression: &'a DesignExpression,
}

fn mode(expression: &DesignExpression) -> Result<DesignDeleteTargetMode, QueryDesignError> {
    match expression {
        DesignExpression::AllFields(Some(_)) => Ok(DesignDeleteTargetMode::Explicit),
        DesignExpression::AllFields(None) => Ok(DesignDeleteTargetMode::Global),
        _ => Err(QueryDesignError::InvalidReference),
    }
}

fn role_at<'a>(
    draft: &'a QueryDesignDraft,
    index: usize,
    proposed: Option<&'a Proposed<'a>>,
    conversion: bool,
) -> (DesignDeleteRole, &'a DesignExpression) {
    if let Some(proposed) = proposed.filter(|proposed| proposed.index == index) {
        (proposed.role, proposed.expression)
    } else {
        let column = &draft.columns[index];
        let role = if conversion {
            delete_default_role(&column.expression)
        } else {
            column.delete_role
        };
        (role, &column.expression)
    }
}

fn validate_roles(
    draft: &QueryDesignDraft,
    target_mode: DesignDeleteTargetMode,
    proposed: Option<&Proposed<'_>>,
    conversion: bool,
) -> Result<usize, QueryDesignError> {
    let mut count = 0;
    for (index, column) in draft.columns.iter().enumerate() {
        let (role, expression) = role_at(draft, index, proposed, conversion);
        if role != DesignDeleteRole::From {
            continue;
        }
        if column.criteria.iter().any(|text| !text.trim().is_empty())
            || mode(expression)? != target_mode
        {
            return Err(QueryDesignError::InvalidReference);
        }
        match expression {
            DesignExpression::AllFields(Some(id)) => {
                if draft
                    .sources
                    .iter()
                    .filter(|source| source.id == *id)
                    .count()
                    != 1
                {
                    return Err(QueryDesignError::InvalidReference);
                }
                for previous in 0..index {
                    let (role, expression) = role_at(draft, previous, proposed, conversion);
                    if role == DesignDeleteRole::From
                        && matches!(expression, DesignExpression::AllFields(Some(old)) if old == id)
                    {
                        return Err(QueryDesignError::InvalidReference);
                    }
                }
            }
            DesignExpression::AllFields(None) if count == 0 => {}
            _ => return Err(QueryDesignError::InvalidReference),
        }
        count += 1;
    }
    Ok(count)
}

/// Choose a DELETE role atomically without discarding other targets or criteria.
/// From requires a whole-table wildcard; Where retains the current target mode.
///
/// # Errors
/// Refuses scalar/missing/duplicate targets, conflicting modes and From criteria.
pub fn set_delete_role(
    draft: &mut QueryDesignDraft,
    index: usize,
    role: DesignDeleteRole,
) -> Result<(), QueryDesignError> {
    let column = draft
        .columns
        .get(index)
        .ok_or(QueryDesignError::InvalidReference)?;
    let target_mode = validate_delete_operand(draft, index, role, &column.expression)?;

    draft.columns[index].delete_role = role;
    draft.delete_target_mode = target_mode;
    Ok(())
}

/// Qualify a proposed role and operand without moving or copying the design owner.
/// A From wildcard edit returns its coherent target mode for the consuming
/// field-input owner to publish together with the role, operand and revision.
/// A cancelled field edit can supply its actual retained baseline role.
///
/// # Errors
/// Refuses scalar/missing/duplicate targets, conflicting modes and From criteria.
pub fn validate_delete_operand(
    draft: &QueryDesignDraft,
    index: usize,
    role: DesignDeleteRole,
    expression: &DesignExpression,
) -> Result<DesignDeleteTargetMode, QueryDesignError> {
    if index >= draft.columns.len() {
        return Err(QueryDesignError::InvalidReference);
    }
    let target_mode = if role == DesignDeleteRole::From {
        mode(expression)?
    } else {
        draft.delete_target_mode
    };
    let proposed = Proposed {
        index,
        role,
        expression,
    };
    validate_roles(draft, target_mode, Some(&proposed), false)?;
    Ok(target_mode)
}

/// Qualify cancellation using the actual retained baseline and current other targets.
/// A Where baseline may regain Global only when that scope remains coherent
/// with the complete current one-source design. Otherwise the current mode
/// survives; an emptied Explicit target list remains incomplete.
///
/// # Errors
/// Refuses missing columns or conflicting restored From operands atomically.
pub fn validate_delete_restore(
    draft: &QueryDesignDraft,
    index: usize,
    role: DesignDeleteRole,
    expression: &DesignExpression,
    baseline_mode: DesignDeleteTargetMode,
) -> Result<DesignDeleteTargetMode, QueryDesignError> {
    let current_mode = validate_delete_operand(draft, index, role, expression)?;
    if role != DesignDeleteRole::Where
        || baseline_mode != DesignDeleteTargetMode::Global
        || draft.sources.len() != 1
        || !draft.joins.is_empty()
    {
        return Ok(current_mode);
    }
    let proposed = Proposed {
        index,
        role,
        expression,
    };
    if validate_roles(
        draft,
        DesignDeleteTargetMode::Global,
        Some(&proposed),
        false,
    )
    .is_ok()
    {
        Ok(DesignDeleteTargetMode::Global)
    } else {
        // Restoring the old mode is optional; a later target's valid intent
        // takes precedence over broadening deletion to a global operation.
        Ok(current_mode)
    }
}

/// Select only a coherent mode; never clear From roles to make it fit.
/// Explicit may remain incomplete until the user supplies a target.
///
/// # Errors
/// Refuses conflicting, missing or duplicate wildcard roles and From criteria.
pub fn set_delete_target_mode(
    draft: &mut QueryDesignDraft,
    target_mode: DesignDeleteTargetMode,
) -> Result<(), QueryDesignError> {
    validate_roles(draft, target_mode, None, false)?;
    draft.delete_target_mode = target_mode;
    Ok(())
}

fn validate_mode(
    draft: &QueryDesignDraft,
    mode: DesignDeleteTargetMode,
    count: usize,
) -> Result<(), QueryDesignError> {
    match mode {
        DesignDeleteTargetMode::Global => {
            if draft.sources.len() != 1 || !draft.joins.is_empty() {
                return Err(QueryDesignError::InvalidReference);
            }
        }
        DesignDeleteTargetMode::Explicit if count == 0 => {
            return Err(QueryDesignError::NoDeleteTargets);
        }
        DesignDeleteTargetMode::Explicit => {}
    }
    Ok(())
}

fn converted_mode(
    draft: &QueryDesignDraft,
    proposed: Option<&Proposed<'_>>,
) -> Result<DesignDeleteTargetMode, QueryDesignError> {
    let mode = if (0..draft.columns.len()).any(|index| {
        let (_, expression) = role_at(draft, index, proposed, true);
        matches!(expression, DesignExpression::AllFields(Some(_)))
    }) {
        DesignDeleteTargetMode::Explicit
    } else {
        DesignDeleteTargetMode::Global
    };
    let count = validate_roles(draft, mode, proposed, true)?;
    validate_mode(draft, mode, count)?;
    Ok(mode)
}

pub(in crate::query) fn conversion_mode(
    draft: &QueryDesignDraft,
) -> Result<DesignDeleteTargetMode, QueryDesignError> {
    converted_mode(draft, None)
}

/// Capture the baseline's mode in the complete virtual converted grid.
/// Only this column's operand is substituted; all other current typed operands
/// retain their conversion roles. Unsupported or incomplete virtual target
/// scope stays Explicit, so intent capture cannot invent Global deletion.
/// Actual Cancel must still qualify current targets, roles and sources.
pub fn delete_baseline_mode(
    draft: &QueryDesignDraft,
    index: usize,
    original_operand: &DesignExpression,
) -> DesignDeleteTargetMode {
    if index >= draft.columns.len() {
        return DesignDeleteTargetMode::Explicit;
    }
    let proposed = Proposed {
        index,
        role: delete_default_role(original_operand),
        expression: original_operand,
    };
    // This infallible intent fact is deliberately conservative. Invalid virtual
    // scope is never promoted into a Global mode or a native write capability.
    converted_mode(draft, Some(&proposed)).unwrap_or(DesignDeleteTargetMode::Explicit)
}

pub(in crate::query) fn validate_complete(
    draft: &QueryDesignDraft,
) -> Result<(), QueryDesignError> {
    let count = validate_roles(draft, draft.delete_target_mode, None, false)?;
    validate_mode(draft, draft.delete_target_mode, count)
}

pub(super) fn names(draft: &QueryDesignDraft) -> Result<Vec<Name>, QueryDesignError> {
    validate_complete(draft)?;
    if draft.delete_target_mode == DesignDeleteTargetMode::Global {
        return Ok(Vec::new());
    }
    let mut targets = Vec::new();
    targets
        .try_reserve_exact(draft.columns.len())
        .map_err(|_| QueryDesignError::Limit)?;
    for column in &draft.columns {
        if column.delete_role != DesignDeleteRole::From {
            continue;
        }
        let DesignExpression::AllFields(Some(id)) = column.expression else {
            return Err(QueryDesignError::InvalidReference);
        };
        let source = draft
            .sources
            .iter()
            .find(|source| source.id == id)
            .ok_or(QueryDesignError::InvalidReference)?;
        targets.push(name(source_name(source))?);
    }
    Ok(targets)
}
