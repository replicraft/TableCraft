//! ORDER output names have their own namespace and never expand an expression.
use super::{
    DesignColumn, DesignExpression, DesignTableMetadata, DesignTotal, QueryDesignDraft,
    QueryDesignError,
    build::{expression, resolve_symbol, source_name},
};
use tablecraft_sql::select::{Expression, Projection, SortKey};

/// An imported output-name key stays an honest hidden, sort-only grid row.
/// Do not resolve it as a projection, filter, HAVING operand or general alias
/// expression. Validation waits until the actual full output namespace exists.
pub(super) fn hidden_key(
    draft: &QueryDesignDraft,
    column: &DesignColumn,
) -> Result<Option<Expression>, QueryDesignError> {
    let expected_role = if draft.totals {
        DesignTotal::Expression
    } else {
        DesignTotal::GroupBy
    };
    if column.show
        || column.sort.is_none()
        || column.total != expected_role
        || column.criteria.iter().any(|value| !value.trim().is_empty())
        || matches!(column.expression, DesignExpression::AllFields(_))
    {
        return Ok(None);
    }
    let value = expression(draft, &column.expression)?;
    Ok(matches!(&value, Expression::Field(field) if field.qualifier.is_none()).then_some(value))
}

/// Mirror retrieval's bare ORDER key rule: complete output names first, then
/// physical input and declared parameters. Qualified and composed keys retain
/// the ordinary validation performed at their written grid position.
pub(super) fn validate(
    draft: &QueryDesignDraft,
    metadata: &[DesignTableMetadata],
    projection: &[Projection],
    order: &[SortKey],
) -> Result<(), QueryDesignError> {
    for key in order {
        let Expression::Field(field) = &key.expression else {
            continue;
        };
        if field.qualifier.is_some() {
            continue;
        }
        let count = output_matches(draft, metadata, projection, field.name.as_str())?;
        if count > 1 {
            return Err(QueryDesignError::InvalidReference);
        }
        if count == 0 {
            resolve_symbol(draft, metadata, field)?;
        }
    }
    Ok(())
}

fn output_matches(
    draft: &QueryDesignDraft,
    metadata: &[DesignTableMetadata],
    projection: &[Projection],
    name: &str,
) -> Result<usize, QueryDesignError> {
    let mut count = 0;
    let mut ordinal = 0;
    for item in projection {
        match item {
            Projection::Wildcard(qualifier) => {
                for source in &draft.sources {
                    if qualifier.as_ref().is_some_and(|qualifier| {
                        !qualifier.as_str().eq_ignore_ascii_case(source_name(source))
                    }) {
                        continue;
                    }
                    let table = metadata
                        .iter()
                        .find(|table| table.table.eq_ignore_ascii_case(&source.table))
                        .ok_or(QueryDesignError::InvalidReference)?;
                    for field in &table.fields {
                        count += usize::from(field.name.eq_ignore_ascii_case(name));
                        ordinal += 1;
                    }
                }
            }
            Projection::Field { field, alias } => {
                let output = alias.as_ref().unwrap_or(&field.name);
                count += usize::from(output.as_str().eq_ignore_ascii_case(name));
                ordinal += 1;
            }
            Projection::Expression { expression, alias } => {
                ordinal += 1;
                let matches = if let Some(alias) = alias {
                    alias.as_str().eq_ignore_ascii_case(name)
                } else if let Expression::Field(field) = expression {
                    // SQL publication reparses a bare field as Projection::Field.
                    field.name.as_str().eq_ignore_ascii_case(name)
                } else {
                    name.eq_ignore_ascii_case(&format!("Expr{ordinal}"))
                };
                count += usize::from(matches);
            }
        }
    }
    Ok(count)
}
