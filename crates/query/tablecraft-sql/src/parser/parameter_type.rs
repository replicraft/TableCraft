//! Parameter datatype cells consume only the existing parameter type grammar.
use super::{ParseError, ParseErrorKind, ParseLimits, access, data_type, lex};
use crate::query::DataType;
use sqlparser::{parser::Parser, tokenizer::Token};

/// Parse exactly one parameter-context datatype and its optional arguments.
/// Column-only generated types and any trailing declaration or statement refuse.
/// This syntax-only operation does not select runtime carriers or storage tags.
///
/// # Errors
/// Returns input/token limits, invalid datatype syntax or trailing tokens.
pub fn parse_parameter_type_strict(
    source: &str,
    limits: ParseLimits,
) -> Result<DataType, ParseError> {
    limits.check_input(source)?;
    let dialect = access::AccessDialect;
    let tokens = limits.check_tokens(source, lex::tokens(source, &dialect)?)?;
    let mut parser = Parser::new(&dialect)
        .with_recursion_limit(super::limits::MAX_RECURSION)
        .with_tokens_with_locations(tokens);
    let value = data_type::parse(&mut parser, false)?;
    if parser.peek_token().token != Token::EOF {
        return Err(ParseError::at(
            &parser,
            ParseErrorKind::Syntax,
            "unexpected text after parameter datatype",
        ));
    }
    Ok(value)
}

#[cfg(test)]
mod tests;
