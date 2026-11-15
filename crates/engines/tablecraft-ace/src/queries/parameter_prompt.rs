//! Literal native parameter prompts, without application/control resolution.
#[cfg(all(feature = "journal", feature = "ace16-create"))]
use std::borrow::Cow;
use tablecraft_core::limits::{LimitError, Resource, ResourceBudget};
use thiserror::Error;

/// A prompt is metadata, never a capability to inspect application controls.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum QueryParameterPromptError {
    /// Empty names, controls or unmatched/embedded bracket delimiters.
    #[error("native parameter prompt is invalid")]
    Invalid,
    /// Unquoted metadata has the native qualified-control-reference shape.
    #[error("native parameter control references are unsupported")]
    RuntimeReference,
    /// Cooperative cancellation was observed before publication.
    #[error("native parameter prompt inspection cancelled")]
    Cancelled,
    /// Cumulative caller work or allocation allowance was exhausted.
    #[error(transparent)]
    Limit(#[from] LimitError),
    /// Required literal framing could not be allocated.
    #[error("native parameter prompt allocation failed")]
    Allocation,
}

/// Decode one literal stored prompt without allocating or resolving a control.
/// One complete bracket pair protects punctuation from runtime interpretation.
///
/// # Errors
/// Refuses invalid names, native control-reference shapes, cancellation or limits.
pub fn decode_query_parameter_prompt<'a>(
    stored: &'a str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<&'a str, QueryParameterPromptError> {
    check(cancelled)?;
    let bracketed = stored
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'));
    let logical = bracketed.unwrap_or(stored);
    validate(logical, budget, cancelled)?;
    if bracketed.is_none() && control_shape(logical, budget, cancelled)? {
        return Err(QueryParameterPromptError::RuntimeReference);
    }
    Ok(logical)
}

/// Frame only a literal that otherwise has the native control-reference shape.
/// Bare prompts borrow their logical storage; required brackets are paid before
/// allocation. The actual Short Text column codec still owns native width and
/// preferred representation admission, including a leading-marker escape.
///
/// # Errors
/// Refuses invalid logical names, cancellation, allocation or cumulative limits.
#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub fn encode_query_parameter_prompt<'a>(
    logical: &'a str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Cow<'a, str>, QueryParameterPromptError> {
    if !requires_brackets(logical, budget, cancelled)? {
        return Ok(Cow::Borrowed(logical));
    }
    let length = logical
        .len()
        .checked_add("[]".len())
        .ok_or(QueryParameterPromptError::Invalid)?;
    budget.charge_allocation(length as u64, 1)?;
    // NO_CLONE: Required native bracket markers are absent from the borrowed
    // logical name. This temporary encoded representation cannot be borrowed.
    let mut stored = String::new();
    stored
        .try_reserve_exact(length)
        .map_err(|_| QueryParameterPromptError::Allocation)?;
    stored.push('[');
    stored.push_str(logical);
    stored.push(']');
    check(cancelled)?;
    Ok(Cow::Owned(stored))
}

#[cfg(all(feature = "journal", feature = "ace16-create"))]
pub(crate) fn requires_brackets(
    logical: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, QueryParameterPromptError> {
    validate(logical, budget, cancelled)?;
    control_shape(logical, budget, cancelled)
}

fn validate(
    logical: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryParameterPromptError> {
    check(cancelled)?;
    budget.charge(Resource::Steps, 1)?;
    budget.charge(Resource::Steps, logical.len() as u64)?;
    if logical.is_empty() {
        return Err(QueryParameterPromptError::Invalid);
    }
    for character in logical.chars() {
        check(cancelled)?;
        if character.is_control() || "[]".contains(character) {
            return Err(QueryParameterPromptError::Invalid);
        }
    }
    Ok(())
}

fn control_shape(
    logical: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<bool, QueryParameterPromptError> {
    check(cancelled)?;
    budget.charge(Resource::Steps, logical.len() as u64)?;
    if !logical.contains('!') {
        return Ok(false);
    }
    budget.charge(Resource::Steps, logical.len() as u64)?;
    for part in logical.split(['!', '.']) {
        check(cancelled)?;
        if part.is_empty() || part.starts_with(' ') || part.ends_with(' ') {
            return Ok(false);
        }
    }
    Ok(true)
}

fn check(cancelled: &dyn Fn() -> bool) -> Result<(), QueryParameterPromptError> {
    if cancelled() {
        Err(QueryParameterPromptError::Cancelled)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests;
