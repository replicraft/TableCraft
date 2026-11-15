//! Paid native declaration parameters and exact owned-model comparison.
mod observation;
use super::{SavedReadError, context::Context};
pub use observation::{SavedQueryObservationError, saved_query_original_matches};
use tablecraft_ace::{SelectQueryParameter, SelectQueryParameterType};
use tablecraft_core::limits::Resource;
use tablecraft_query::{
    ParameterDeclarationFamily, ParameterType, ResolvedParameterDeclaration,
    resolve_parameter_declaration,
};
use tablecraft_sql::query::{Parameter, Query};

#[derive(Debug)]
pub(super) enum Error {
    Metadata(SavedReadError),
    Unsupported,
}

impl From<SavedReadError> for Error {
    fn from(error: SavedReadError) -> Self {
        Self::Metadata(error)
    }
}

pub(in crate::saved) fn parameters<'a>(
    declarations: &'a [Parameter],
    context: &mut Context<'_>,
) -> Result<Vec<SelectQueryParameter<'a>>, Error> {
    let mut parameters = context.reserve(declarations.len())?;
    for declaration in declarations {
        let resolved = resolve(declaration, context)?;
        let data_type = match resolved.family().ok_or(Error::Unsupported)? {
            ParameterDeclarationFamily::Value => SelectQueryParameterType::Value,
            ParameterDeclarationFamily::Boolean => SelectQueryParameterType::Boolean,
            ParameterDeclarationFamily::Byte => SelectQueryParameterType::Byte,
            ParameterDeclarationFamily::Int16 => SelectQueryParameterType::Int16,
            ParameterDeclarationFamily::Int32 => SelectQueryParameterType::Int32,
            ParameterDeclarationFamily::Single => SelectQueryParameterType::Single,
            ParameterDeclarationFamily::Double => SelectQueryParameterType::Double,
            ParameterDeclarationFamily::Currency => SelectQueryParameterType::Currency,
            ParameterDeclarationFamily::Text => {
                let ParameterType::Scalar(descriptor) = resolved.parameter_type() else {
                    return Err(Error::Unsupported);
                };
                let length = descriptor
                    .max_text_characters()
                    .map(u32::try_from)
                    .transpose()
                    .map_err(|_| Error::Unsupported)?;
                SelectQueryParameterType::Text { length }
            }
            ParameterDeclarationFamily::Guid => SelectQueryParameterType::Guid,
            ParameterDeclarationFamily::DateTime => SelectQueryParameterType::DateTime,
            ParameterDeclarationFamily::Binary => SelectQueryParameterType::Binary,
            ParameterDeclarationFamily::LongBinary => SelectQueryParameterType::LongBinary,
            ParameterDeclarationFamily::Int64
            | ParameterDeclarationFamily::Decimal
            | ParameterDeclarationFamily::DateTimeExtended => return Err(Error::Unsupported),
        };
        parameters.push(SelectQueryParameter {
            name: declaration.name.as_str(),
            data_type,
        });
    }
    Ok(parameters)
}

fn resolve(
    declaration: &Parameter,
    context: &mut Context<'_>,
) -> Result<ResolvedParameterDeclaration, Error> {
    comparison_text(declaration.name.as_str(), context)?;
    comparison_text(&declaration.data_type.name, context)?;
    for _ in &declaration.data_type.arguments {
        context.check()?;
    }
    resolve_parameter_declaration(&declaration.data_type).map_err(|_| Error::Unsupported)
}

pub(in crate::saved) fn comparison_text(
    text: &str,
    context: &mut Context<'_>,
) -> Result<(), Error> {
    context.check()?;
    context
        .budget
        .charge(Resource::Steps, text.len() as u64)
        .map_err(SavedReadError::from)?;
    Ok(())
}

pub(in crate::saved) fn matches(
    expected: &Query,
    actual: &Query,
    context: &mut Context<'_>,
) -> Result<bool, Error> {
    context.check()?;
    if expected.parameters.len() != actual.parameters.len() {
        return Ok(false);
    }
    for (expected, actual) in expected.parameters.iter().zip(&actual.parameters) {
        let expected_type = resolve(expected, context)?;
        let actual_type = resolve(actual, context)?;
        if expected.name != actual.name
            || expected_type.family().is_none()
            || expected_type.family() != actual_type.family()
            || expected_type.parameter_type() != actual_type.parameter_type()
        {
            return Ok(false);
        }
    }
    // Lowering already paid every expected statement node/string through bounded
    // leaf formatting, source names and aliases. Native reconstruction separately
    // paid its actual model. Only ordered parameter type spelling is normalized;
    // every SELECT/UPDATE statement component and written order stay exact.
    context.check()?;
    Ok(expected.statement == actual.statement)
}
