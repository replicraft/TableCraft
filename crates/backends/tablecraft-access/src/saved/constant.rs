//! Borrowed syntax admission for the native signed-LONG constant declaration.
use tablecraft_sql::{
    query::{Query, ReadBody, Statement},
    select::{Expression, Projection, SelectPredicate},
};

pub(super) fn declaration(query: &Query) -> Option<(&Projection, &str, i32)> {
    if !query.parameters.is_empty() {
        return None;
    }
    let Statement::Read(read) = &query.statement else {
        return None;
    };
    let ReadBody::Select(select) = &read.body else {
        return None;
    };
    if !read.order_by.is_empty()
        || read.owner_access
        || select.predicate != SelectPredicate::All
        || !select.from.is_empty()
        || select.selection.is_some()
        || !select.group_by.is_empty()
        || select.having.is_some()
        || !select.order_by.is_empty()
        || select.owner_access
        || select.into.is_some()
        || select.into_external.is_some()
        || select.external.is_some()
    {
        return None;
    }
    let [
        projection @ Projection::Expression {
            expression: Expression::Integer(value),
            alias: Some(alias),
        },
    ] = select.projection.as_slice()
    else {
        return None;
    };
    let value = i32::try_from(*value).ok()?;
    Some((projection, alias.as_str(), value))
}
