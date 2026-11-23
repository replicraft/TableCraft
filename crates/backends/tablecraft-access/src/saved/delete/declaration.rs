//! Paid DELETE model lowering retains native target mode without source binding.
use crate::saved::{SavedReadError, context::Context, declaration, render};
use tablecraft_ace::{DeleteQuerySpec, DeleteQueryTargets};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::{
    query::{Query, Statement},
    select::{Name, Projection, TableSource},
};

#[derive(Debug, thiserror::Error)]
pub(in crate::saved) enum Error {
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    #[error("query is outside the one-table DELETE declaration profile")]
    Unsupported,
    #[error("DELETE declaration does not retain the supplied owned model")]
    Roundtrip,
}

impl From<render::Error> for Error {
    fn from(error: render::Error) -> Self {
        match error {
            render::Error::Metadata(error) => Self::Metadata(error),
            render::Error::Unsupported => Self::Unsupported,
            render::Error::Roundtrip => Self::Roundtrip,
        }
    }
}

impl From<declaration::Error> for Error {
    fn from(error: declaration::Error) -> Self {
        match error {
            declaration::Error::Metadata(error) => Self::Metadata(error),
            declaration::Error::Unsupported => Self::Unsupported,
        }
    }
}

pub(in crate::saved) fn with_spec<T>(
    query: &Query,
    native: &mut ResourceBudget,
    context: &mut Context<'_>,
    capture: impl FnOnce(DeleteQuerySpec<'_>, &mut ResourceBudget, &dyn Fn() -> bool) -> T,
) -> Result<T, Error> {
    let Statement::Delete(delete) = &query.statement else {
        return Err(Error::Unsupported);
    };
    let [TableSource::Table(table)] = delete.sources.as_slice() else {
        return Err(Error::Unsupported);
    };
    if table.database.is_some() {
        return Err(Error::Unsupported);
    }
    declaration::comparison_text(table.name.as_str(), context)?;
    if let Some(alias) = &table.alias {
        declaration::comparison_text(alias.as_str(), context)?;
    }
    let parameters = declaration::parameters(&query.parameters, context)?;
    let mut expressions = context.reserve(delete.targets.len())?;
    for target in &delete.targets {
        context.check()?;
        let name = render::text(target, context)?;
        let expression = context.text(&[&name, ".*"])?;
        let Projection::Wildcard(Some(actual)) = context.projection(&expression)? else {
            return Err(Error::Roundtrip);
        };
        if actual != *target {
            return Err(Error::Roundtrip);
        }
        declaration::comparison_text(&expression, context)?;
        expressions.push(expression);
    }
    let mut targets = context.reserve(expressions.len())?;
    for expression in &expressions {
        context.check()?;
        targets.push(expression.as_str());
    }
    let selection = delete
        .selection
        .as_ref()
        .map(|value| {
            let text = render::expression(value, context)?;
            declaration::comparison_text(&text, context)?;
            Ok::<_, Error>(text)
        })
        .transpose()?;
    let spec = DeleteQuerySpec {
        table: table.name.as_str(),
        source_alias: table.alias.as_ref().map(Name::as_str),
        parameters: &parameters,
        targets: if targets.is_empty() {
            DeleteQueryTargets::All
        } else {
            DeleteQueryTargets::Expressions(&targets)
        },
        distinct_row: delete.distinct_row,
        selection: selection.as_deref(),
    };
    Ok(capture(spec, native, context.cancelled))
}
