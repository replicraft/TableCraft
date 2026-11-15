use super::{Binder, resolve};
use crate::profile::{MAX_IN_VALUES, MAX_TEXT_BYTES, PARAMETER_NAMES};
use crate::{
    QueryError,
    plan::{Expr, Slot},
};
use tablecraft_expressions::datetime::{
    parse_query_literal, parse_query_literal_with_reference_year,
};
use tablecraft_sql::select::{Expression as E, FieldReference};

impl Binder<'_> {
    pub(super) fn field_expression(
        &mut self,
        field: &FieldReference,
        scopes: &[&[Slot]],
        aggregates: bool,
        depth: usize,
    ) -> Result<Expr, QueryError> {
        for (depth, scope) in scopes.iter().enumerate() {
            let ordinary = resolve(field, scope)?;
            let member = if let Some(name) = &field.qualifier {
                super::multivalue::resolve_member(None, name.as_str(), field.name.as_str(), scope)?
            } else {
                None
            };
            if ordinary.is_some() && member.is_some() {
                return Err(QueryError::AmbiguousName);
            }
            if let Some(index) = ordinary.or(member) {
                return self.field(depth, index, scope);
            }
        }
        if field.qualifier.is_some() {
            return Err(QueryError::UnknownName);
        }
        let mut parameter = None;
        for position in 0..self.parameter_scope.len() {
            let index = self.parameter_scope[position];
            self.parameter_name_work(
                self.parameters[index].name.as_str().len(),
                field.name.as_str().len(),
            )?;
            if crate::profile::PARAMETER_NAMES
                .equals(self.parameters[index].name.as_str(), field.name.as_str())
            {
                parameter = Some(index);
                break;
            }
        }
        Ok(if let Some(index) = parameter {
            Expr::Parameter(index)
        } else {
            if aggregates
                && let Some(alias) = self.projection_alias(field.name.as_str(), depth + 1)?
            {
                return Ok(alias);
            }
            self.implicit_parameter(field.name.as_str())?
                .ok_or(QueryError::UnknownName)?
        })
    }

    pub(super) fn expression(
        &mut self,
        expr: &E,
        scopes: &[&[Slot]],
        aggregates: bool,
        depth: usize,
    ) -> Result<Expr, QueryError> {
        self.tick(depth)?;
        Ok(match expr {
            E::Field(field) => self.field_expression(field, scopes, aggregates, depth)?,
            E::Member {
                expression,
                member,
                bang: false,
            } => {
                let E::Field(field) = expression.as_ref() else {
                    return Err(QueryError::Unsupported);
                };
                for (depth, scope) in scopes.iter().enumerate() {
                    if let Some(index) = super::multivalue::resolve_member(
                        field.qualifier.as_ref().map(|q| q.as_str()),
                        field.name.as_str(),
                        member.as_str(),
                        scope,
                    )? {
                        return self.field(depth, index, scope);
                    }
                }
                return Err(QueryError::UnknownName);
            }
            E::Null
            | E::Boolean(_)
            | E::Integer(_)
            | E::Text(_)
            | E::Number(_)
            | E::DateLiteral(_)
            | E::GuidLiteral(_) => {
                if matches!(expr, E::Text(t) | E::Number(t) | E::DateLiteral(t) | E::GuidLiteral(t) if t.len() > MAX_TEXT_BYTES)
                {
                    return Err(QueryError::StructureLimit);
                }
                if let E::Text(t) | E::Number(t) | E::DateLiteral(t) | E::GuidLiteral(t) = expr {
                    self.charge(t.len())?;
                }
                // Reject unmaterializable literal spellings even on empty sources.
                if let E::Integer(value) = expr
                    && self.declared_arithmetic
                {
                    self.integer_literal(*value)?
                } else if let E::Number(text) = expr
                    && self.declared_arithmetic
                    && !text.is_empty()
                    && text.bytes().all(|byte| byte.is_ascii_digit())
                {
                    self.wide_integer_literal(text)?
                } else if let E::DateLiteral(text) = expr {
                    let value = match self.reference_year {
                        Some(year) => parse_query_literal_with_reference_year(text, year),
                        None => parse_query_literal(text),
                    }?;
                    Expr::DateLiteral(super::literals::owned_text(text)?, value)
                } else {
                    if matches!(expr, E::Number(_) | E::GuidLiteral(_)) {
                        super::literals::checked(expr)?;
                    }
                    // Retain an independent scalar leaf for the plan, without
                    // cloning arbitrary recursive syntax or infallible payload allocation.
                    Expr::Literal(super::literals::owned_literal(expr)?)
                }
            }
            E::Unary {
                operator,
                expression,
            } => Expr::Unary(
                *operator,
                Box::new(self.expression(expression, scopes, aggregates, depth + 1)?),
            ),
            E::Binary {
                left,
                operator,
                right,
            } => Expr::Binary(
                *operator,
                Box::new(self.expression(left, scopes, aggregates, depth + 1)?),
                Box::new(self.expression(right, scopes, aggregates, depth + 1)?),
            ),
            E::Like {
                expression,
                pattern,
                negated,
            } => Expr::Like(
                Box::new(self.expression(expression, scopes, aggregates, depth + 1)?),
                Box::new(self.expression(pattern, scopes, aggregates, depth + 1)?),
                *negated,
            ),
            E::IsNull {
                expression,
                negated,
            } => {
                if let Some(presence) =
                    self.collection_null_test(expression, scopes, *negated, depth + 1)?
                {
                    presence
                } else {
                    Expr::IsNull(
                        Box::new(self.expression(expression, scopes, aggregates, depth + 1)?),
                        *negated,
                    )
                }
            }
            E::Between {
                expression,
                first_bound,
                second_bound,
                negated,
            } => Expr::Between(
                Box::new(self.expression(expression, scopes, aggregates, depth + 1)?),
                Box::new(self.expression(first_bound, scopes, aggregates, depth + 1)?),
                Box::new(self.expression(second_bound, scopes, aggregates, depth + 1)?),
                *negated,
            ),
            E::InList {
                expression,
                values,
                negated,
            } => {
                if values.is_empty() || values.len() > MAX_IN_VALUES {
                    return Err(QueryError::StructureLimit);
                }
                Expr::InList(
                    Box::new(self.expression(expression, scopes, aggregates, depth + 1)?),
                    values
                        .iter()
                        .map(|e| self.expression(e, scopes, aggregates, depth + 1))
                        .collect::<Result<_, _>>()?,
                    *negated,
                )
            }
            E::Call {
                qualifier,
                name,
                arguments,
            } => self.call(qualifier, name, arguments, scopes, aggregates, depth)?,
            E::Subquery(q) => {
                let plan = self.read(q, scopes, depth + 1)?;
                if plan.has_collections() {
                    return Err(QueryError::Unsupported);
                }
                if plan.names.len() != 1 {
                    return Err(QueryError::Width);
                }
                Expr::Subquery(Box::new(plan))
            }
            E::Exists(q) => {
                let plan = self.read(q, scopes, depth + 1)?;
                if plan.has_collections() {
                    return Err(QueryError::Unsupported);
                }
                Expr::Exists(Box::new(plan))
            }
            E::InQuery {
                expression,
                query,
                negated,
            } => {
                let plan = self.read(query, scopes, depth + 1)?;
                if plan.has_collections() {
                    return Err(QueryError::Unsupported);
                }
                if plan.names.len() != 1 {
                    return Err(QueryError::Width);
                }
                Expr::InQuery(
                    Box::new(self.expression(expression, scopes, aggregates, depth + 1)?),
                    Box::new(plan),
                    *negated,
                )
            }
            E::Quantified {
                expression,
                operator,
                quantifier,
                query,
            } => {
                let plan = self.read(query, scopes, depth + 1)?;
                if plan.has_collections() {
                    return Err(QueryError::Unsupported);
                }
                if plan.names.len() != 1 {
                    return Err(QueryError::Width);
                }
                Expr::Quantified(
                    Box::new(self.expression(expression, scopes, aggregates, depth + 1)?),
                    *operator,
                    *quantifier,
                    Box::new(plan),
                )
            }
            _ => return Err(QueryError::Unsupported),
        })
    }
}
