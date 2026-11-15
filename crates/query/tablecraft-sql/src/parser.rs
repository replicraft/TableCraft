//! The only module allowed to depend on upstream parser/token types.

use crate::select::Select;
use sqlparser::{parser::Parser, tokenizer::Token};

mod access;
mod actions;
mod calls;
mod data_type;
mod default_word;
mod definition;
mod parameter_type;
pub(crate) use default_word::parse as parse_default_word;
mod diagnostic;
mod expression;
mod identifiers;
mod integer_projection;
mod lex;
mod limits;
mod parameters;
mod predicate;
mod qbe;
mod queries;
mod reference_names;
mod relations;
mod scalar;

#[cfg(test)]
mod tests;

pub use diagnostic::{ParseError, ParseErrorKind, SourceLocation};
pub use limits::ParseLimits;
pub use parameter_type::parse_parameter_type_strict;
pub use predicate::parse_select_predicate_strict;
pub use qbe::{parse_qbe_field_prefix, qbe_identifier_is_bare};
pub use scalar::{parse_expression, parse_expression_strict, parse_field_rule};

/// Original source and its normalized syntax model, kept separately.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedSelect {
    source: String,
    query: Select,
}

impl ParsedSelect {
    /// The exact input, including whitespace and comments if supplied.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The supported owned model; upstream AST types never escape the adapter.
    pub fn query(&self) -> &Select {
        &self.query
    }

    /// Consume parsed input and move its owned syntax into an adapter, without
    /// cloning expression/name payloads or exposing upstream parser types.
    pub fn into_query(self) -> Select {
        self.query
    }
}

/// Parse exactly one supported SELECT, with optional trailing semicolon.
///
/// Limits are checked before parsing. Unsupported syntax is an error, never a
/// fallback to another SQL dialect. This function does not evaluate SQL.
pub fn parse_select(source: &str, limits: ParseLimits) -> Result<ParsedSelect, ParseError> {
    limits.check_input(source)?;
    let dialect = access::AccessDialect;
    let tokens = lex::tokens(source, &dialect)?;
    let tokens = limits.check_tokens(source, tokens)?;
    let mut parser = Parser::new(&dialect)
        .with_recursion_limit(128)
        .with_tokens_with_locations(tokens);
    let context = limits::ParseContext::new(limits);
    let query = access::select(&mut parser, &context)?;
    Ok(ParsedSelect {
        source: source.to_owned(),
        query,
    })
}

/// Original SQL and its complete owned query statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedQuery {
    source: String,
    statement_end: usize,
    integer_projection_spelling: Option<std::ops::Range<usize>>,
    query: crate::query::Query,
}
impl ParsedQuery {
    /// Exact original SQL, including trivia and delimiters.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Exact SQL prefix before an optional final statement terminator.
    /// Trailing trivia after that terminator is excluded. Quoted semicolons,
    /// comments before it and internal PARAMETERS delimiters remain untouched.
    /// Without a final terminator this is the complete original source.
    pub fn statement_source(&self) -> &str {
        &self.source[..self.statement_end]
    }

    /// Original canonical nonnegative Int32 spelling in a sole literal projection.
    ///
    /// This lexical observation admits only `SELECT [ALL] integer AS identifier`
    /// with an optional terminator. Parentheses, signs, leading zeros, decimal,
    /// exponent and radix spelling return None even when their lowered syntax
    /// has the same integer value. It supplies no binding or native edit authority.
    pub fn canonical_integer_projection_spelling(&self) -> Option<&str> {
        // NO_CLONE: Copy two bounds for indexing while preserving the lexical spelling range
        // inside borrowed ParsedQuery; no string or payload allocation.
        self.integer_projection_spelling
            .as_ref()
            .map(|range| &self.source[range.clone()])
    }

    /// Owned query syntax; no binding or execution has occurred.
    pub fn query(&self) -> &crate::query::Query {
        &self.query
    }
    /// Move the owned complete statement, including parameter declarations,
    /// without cloning syntax or exposing upstream parser types.
    pub fn into_query(self) -> crate::query::Query {
        self.query
    }
}
/// Parse one Access query and optional PARAMETERS declaration.
/// Pass-through statements and multiple independent queries are rejected.
pub fn parse_query(source: &str, limits: ParseLimits) -> Result<ParsedQuery, ParseError> {
    let _span = tracing::debug_span!("sql.parse", bytes = source.len()).entered();
    limits.check_input(source)?;
    let dialect = access::AccessDialect;
    let tokens = limits.check_tokens(source, lex::tokens(source, &dialect)?)?;
    let integer_projection_spelling = integer_projection::spelling(source, &tokens);
    let statement_end = tokens
        .last()
        .filter(|token| token.token == Token::SemiColon)
        .map_or(source.len(), |token| {
            lex::byte_offset(source, token.span.start)
        });
    let mut parser = Parser::new(&dialect).with_tokens_with_locations(tokens);
    let context = limits::ParseContext::new(limits);
    let query = queries::query(&mut parser, &context)?;
    access::finish(&mut parser)?;
    Ok(ParsedQuery {
        source: source.to_owned(),
        statement_end,
        integer_projection_spelling,
        query,
    })
}
