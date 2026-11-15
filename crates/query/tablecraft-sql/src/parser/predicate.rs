//! Predicate-only parsing shares the normal SELECT grammar and requires EOF.
use super::{ParseError, ParseErrorKind, ParseLimits, access, lex};
use crate::select::SelectPredicate;
use sqlparser::{parser::Parser, tokenizer::Token};

/// Parse only an Access SELECT predicate, with no projection or statement body.
/// Empty input represents the omitted ALL predicate. Comments remain ordinary
/// SQL trivia; a projection, semicolon, declaration or trailing clause refuses.
/// Syntax representation alone does not grant query execution admission.
///
/// # Errors
/// Returns bounded input/token errors, malformed predicate syntax or extra text.
pub fn parse_select_predicate_strict(
    source: &str,
    limits: ParseLimits,
) -> Result<SelectPredicate, ParseError> {
    limits.check_input(source)?;
    let dialect = access::AccessDialect;
    let tokens = lex::tokens(source, &dialect)?;
    let tokens = limits.check_tokens(source, tokens)?;
    let mut parser = Parser::new(&dialect)
        .with_recursion_limit(super::limits::MAX_RECURSION)
        .with_tokens_with_locations(tokens);
    let predicate = access::predicate(&mut parser)?;
    if parser.peek_token().token != Token::EOF {
        return Err(ParseError::at(
            &parser,
            ParseErrorKind::Syntax,
            "unexpected text after SELECT predicate",
        ));
    }
    Ok(predicate)
}

#[cfg(test)]
mod tests;
