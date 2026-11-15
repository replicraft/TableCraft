//! Paid AST-owned leaves; no query binding or native field membership is inferred.
use crate::saved::{SavedReadError, context::Context, declaration, render};
use tablecraft_ace::{UpdateQueryAssignment, UpdateQuerySpec};
use tablecraft_core::limits::ResourceBudget;
use tablecraft_sql::{
    query::{Query, Statement},
    select::{Expression, Name, TableSource},
};

/// Paid UPDATE syntax lowering, independent of native creation/replacement authority.
#[derive(Debug, thiserror::Error)]
pub(in crate::saved) enum Error {
    #[error(transparent)]
    Metadata(#[from] SavedReadError),
    #[error("query is outside the one-table UPDATE declaration profile")]
    Unsupported,
    #[error("UPDATE declaration does not retain the supplied owned model")]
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
    capture: impl FnOnce(UpdateQuerySpec<'_>, &mut ResourceBudget, &dyn Fn() -> bool) -> T,
) -> Result<T, Error> {
    let Statement::Update(update) = &query.statement else {
        return Err(Error::Unsupported);
    };
    let [TableSource::Table(table)] = update.sources.as_slice() else {
        return Err(Error::Unsupported);
    };
    if table.database.is_some() || update.assignments.is_empty() {
        return Err(Error::Unsupported);
    }
    declaration::comparison_text(table.name.as_str(), context)?;
    if let Some(alias) = &table.alias {
        declaration::comparison_text(alias.as_str(), context)?;
    }
    let parameters = declaration::parameters(&query.parameters, context)?;
    let mut targets = context.reserve(update.assignments.len())?;
    let mut values = context.reserve(update.assignments.len())?;
    for assignment in &update.assignments {
        context.check()?;
        let target = render::text(&assignment.target, context)?;
        let Expression::Field(actual) = context.expression(&target)? else {
            return Err(Error::Roundtrip);
        };
        if actual != assignment.target {
            return Err(Error::Roundtrip);
        }
        declaration::comparison_text(&target, context)?;
        targets.push(target);
        let value = render::expression(&assignment.value, context)?;
        declaration::comparison_text(&value, context)?;
        values.push(value);
    }
    let mut assignments = context.reserve(targets.len())?;
    for (target, expression) in targets.iter().zip(&values) {
        context.check()?;
        assignments.push(UpdateQueryAssignment { target, expression });
    }
    let selection = update
        .selection
        .as_ref()
        .map(|value| {
            let text = render::expression(value, context)?;
            declaration::comparison_text(&text, context)?;
            Ok::<_, Error>(text)
        })
        .transpose()?;
    let spec = UpdateQuerySpec {
        table: table.name.as_str(),
        source_alias: table.alias.as_ref().map(Name::as_str),
        parameters: &parameters,
        assignments: &assignments,
        selection: selection.as_deref(),
    };
    Ok(capture(spec, native, context.cancelled))
}
