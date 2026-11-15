use super::{SavedSelectQueryDeclarationError as Error, comparison_text, vector};
use crate::saved::context::Context;
use tablecraft_ace::{SelectQueryParameter, SelectQueryParameterType};
use tablecraft_query::{
    ParameterDeclarationFamily, ParameterType, ResolvedParameterDeclaration,
    resolve_parameter_declaration,
};
use tablecraft_sql::query::Parameter;

pub(in crate::saved) fn lower<'a>(
    declarations: &'a [Parameter],
    context: &mut Context<'_>,
) -> Result<Vec<SelectQueryParameter<'a>>, Error> {
    let mut parameters = vector(declarations.len(), context)?;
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

pub(super) fn resolve(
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
