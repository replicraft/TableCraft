//! Return/uniqueness edits use the owned SQL predicate and strict parser.
use super::{MAX_DESIGN_TEXT_BYTES, QueryDesignError};
use tablecraft_sql::{ParseLimits, parse_select_predicate_strict, select::SelectPredicate};

pub(super) fn validate(predicate: SelectPredicate) -> Result<(), QueryDesignError> {
    if return_values(predicate)
        .is_some_and(|(count, percent)| count == 0 || (percent && count > 100))
    {
        return Err(QueryDesignError::Unsupported);
    }
    Ok(())
}

/// Parse only a SELECT predicate, never a query body or declaration.
/// # Errors
/// Refuses malformed/injected syntax, zero counts and invalid percentages.
pub fn parse_select_predicate(text: &str) -> Result<SelectPredicate, QueryDesignError> {
    if text.len() > MAX_DESIGN_TEXT_BYTES {
        return Err(QueryDesignError::Limit);
    }
    let predicate = parse_select_predicate_strict(text, ParseLimits::default())?;
    validate(predicate)?;
    Ok(predicate)
}

/// Canonical transport spelling from the SQL formatting owner; All is empty.
/// # Errors
/// Refuses zero counts and invalid percentages.
pub fn render_select_predicate(predicate: SelectPredicate) -> Result<String, QueryDesignError> {
    validate(predicate)?;
    Ok(predicate.to_string())
}

/// Parse native Return numeric/percent input; All is a typed presentation choice.
/// # Errors
/// Refuses incomplete, injected, nonpositive or out-of-range input.
pub fn parse_return_values(text: &str) -> Result<(u32, bool), QueryDesignError> {
    if text.len() > MAX_DESIGN_TEXT_BYTES {
        return Err(QueryDesignError::Limit);
    }
    let text = text.trim();
    let predicate = if let Some(count) = text.strip_suffix('%') {
        parse_select_predicate(&format!("TOP {count} PERCENT"))?
    } else {
        parse_select_predicate(&format!("TOP {text}"))?
    };
    match predicate {
        SelectPredicate::Top { count, percent } => Ok((count, percent)),
        _ => Err(QueryDesignError::Unsupported),
    }
}

/// Current Return facts, independent of unique-value/record selection.
pub fn return_values(predicate: SelectPredicate) -> Option<(u32, bool)> {
    match predicate {
        SelectPredicate::Top { count, percent }
        | SelectPredicate::DistinctTop { count, percent }
        | SelectPredicate::DistinctRowTop { count, percent } => Some((count, percent)),
        _ => None,
    }
}

/// Replace Return while preserving the exact membership mode.
pub fn with_return_values(predicate: SelectPredicate, top: Option<(u32, bool)>) -> SelectPredicate {
    match (unique_values(predicate), unique_records(predicate), top) {
        (true, _, Some((count, percent))) => SelectPredicate::DistinctTop { count, percent },
        (_, true, Some((count, percent))) => SelectPredicate::DistinctRowTop { count, percent },
        (_, _, Some((count, percent))) => SelectPredicate::Top { count, percent },
        (true, _, None) => SelectPredicate::Distinct,
        (_, true, None) => SelectPredicate::DistinctRow,
        _ => SelectPredicate::All,
    }
}

/// Whether Unique Values is Yes.
pub fn unique_values(predicate: SelectPredicate) -> bool {
    matches!(
        predicate,
        SelectPredicate::Distinct | SelectPredicate::DistinctTop { .. }
    )
}

/// Whether Unique Records is Yes.
pub fn unique_records(predicate: SelectPredicate) -> bool {
    matches!(
        predicate,
        SelectPredicate::DistinctRow | SelectPredicate::DistinctRowTop { .. }
    )
}

/// Apply the native mutually exclusive property, preserving Return.
pub fn set_unique_values(predicate: SelectPredicate, enabled: bool) -> SelectPredicate {
    let membership = if enabled {
        SelectPredicate::Distinct
    } else if unique_values(predicate) {
        SelectPredicate::All
    } else {
        predicate
    };
    with_return_values(membership, return_values(predicate))
}

/// Apply the native mutually exclusive property, preserving Return.
pub fn set_unique_records(predicate: SelectPredicate, enabled: bool) -> SelectPredicate {
    let membership = if enabled {
        SelectPredicate::DistinctRow
    } else if unique_records(predicate) {
        SelectPredicate::All
    } else {
        predicate
    };
    with_return_values(membership, return_values(predicate))
}
