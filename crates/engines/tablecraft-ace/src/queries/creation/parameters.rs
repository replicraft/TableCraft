//! Actual native prompt/type capture, shared without SQL alias grammar.
use super::{
    declaration::{prompt_error, vector},
    text::copy_text,
};
use crate::{
    NativeSelectQueryParameter, QueryCreationError, SelectQueryParameter, SelectQueryParameterType,
    format::data_type::MAX_SHORT_TEXT_UNITS, header::check,
    queries::parameter_prompt::requires_brackets,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_schema::NameComparison;

pub(crate) fn capture(
    declarations: &[SelectQueryParameter<'_>],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<NativeSelectQueryParameter>, QueryCreationError> {
    let mut parameters = vector(declarations.len(), budget, cancelled)?;
    for parameter in declarations {
        check(budget, cancelled)?;
        let bracketed =
            requires_brackets(parameter.name, budget, cancelled).map_err(prompt_error)?;
        budget.charge(Resource::Steps, parameter.name.len() as u64)?;
        let physical_units = parameter
            .name
            .encode_utf16()
            .count()
            .checked_add(if bracketed { "[]".len() } else { 0 })
            .ok_or(QueryCreationError::Definition)?;
        // This is the actual qualified MSysQueries Name1 Short Text width.
        // Preferred encoding and whole-record fit remain record-owner checks.
        if physical_units > MAX_SHORT_TEXT_UNITS {
            return Err(QueryCreationError::Definition);
        }
        if let SelectQueryParameterType::Text {
            length: Some(length),
        } = parameter.data_type
            && (length == 0 || i32::try_from(length).is_err())
        {
            return Err(QueryCreationError::Definition);
        }
        for old in &parameters {
            let old: &NativeSelectQueryParameter = old;
            budget.charge(
                Resource::Steps,
                old.name.len().max(parameter.name.len()) as u64,
            )?;
            if NameComparison::AsciiInsensitive.equals(&old.name, parameter.name) {
                return Err(QueryCreationError::Definition);
            }
        }
        parameters.push(NativeSelectQueryParameter {
            name: copy_text(parameter.name, budget, cancelled)?,
            data_type: parameter.data_type,
        });
    }
    Ok(parameters)
}
