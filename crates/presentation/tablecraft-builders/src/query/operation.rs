//! Staged operation conversion preserves dormant input and native DELETE grid roles.
use super::{
    DesignDeleteRole, DesignDeleteTargetMode, DesignExpression, DesignOperation, QueryDesignDraft,
    QueryDesignError, delete::targets,
};
use tablecraft_sql::select::SelectPredicate;

/// Native DELETE role for a typed grid operand during explicit conversion.
/// Whole-table wildcards are From; scalar fields and expressions are Where.
pub fn delete_default_role(expression: &DesignExpression) -> DesignDeleteRole {
    match expression {
        DesignExpression::AllFields(_) => DesignDeleteRole::From,
        _ => DesignDeleteRole::Where,
    }
}

fn transition(
    draft: &QueryDesignDraft,
    operation: DesignOperation,
) -> Result<Option<DesignDeleteTargetMode>, QueryDesignError> {
    match operation {
        DesignOperation::Select => Ok(None),
        DesignOperation::Update | DesignOperation::Delete => {
            if draft.totals || draft.predicate != SelectPredicate::All {
                return Err(QueryDesignError::Unsupported);
            }
            super::totals::validate_totals_off(draft)?;
            if operation != DesignOperation::Delete || draft.operation == DesignOperation::Delete {
                return Ok(None);
            }
            if draft.operation == DesignOperation::Select {
                targets::conversion_mode(draft).map(Some)
            } else {
                // Broader UPDATE conversion defaults remain unconfirmed. Retain
                // genuine existing DELETE facts only when they still fit.
                targets::validate_complete(draft)?;
                Ok(None)
            }
        }
    }
}

/// Qualify the same complete operation transition used by the consuming setter.
/// SELECT/UPDATE inputs remain dormant; entering DELETE from SELECT assigns
/// From to whole-table wildcards and Where to scalar criterion operands.
///
/// # Errors
/// Refuses incompatible totals/TOP/uniqueness, aggregate operands, ambiguous
/// targets, wildcard criteria and unsupported source geometry without mutation.
pub fn validate_operation(
    draft: &QueryDesignDraft,
    operation: DesignOperation,
) -> Result<(), QueryDesignError> {
    transition(draft, operation).map(|_| ())
}

/// Atomically publish a qualified query-kind conversion and its typed grid roles.
/// All fallible checks finish before operation, roles or target mode change.
/// Parameters, criteria, aliases, show/sort and Update To inputs are retained;
/// DELETE DISTINCTROW is never inferred from a SELECT predicate.
///
/// # Errors
/// Refuses the same incompatible input as `validate_operation` without mutation.
pub fn set_operation(
    draft: &mut QueryDesignDraft,
    operation: DesignOperation,
) -> Result<(), QueryDesignError> {
    let mode = transition(draft, operation)?;
    if let Some(mode) = mode {
        for column in &mut draft.columns {
            column.delete_role = delete_default_role(&column.expression);
        }
        draft.delete_target_mode = mode;
    }
    draft.operation = operation;
    Ok(())
}
