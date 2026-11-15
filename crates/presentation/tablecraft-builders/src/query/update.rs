//! Actual UPDATE design uses SQL assignments and the shared criteria/source owners.
use super::{
    BuiltQueryDesign, DesignColumn, DesignExpression, DesignOperation, DesignTableMetadata,
    DesignTotal, MAX_DESIGN_COLUMNS, QueryDesignDraft, QueryDesignError, build,
    build::{expression, relations, resolve_optional_field, validated_with_aggregates, visit},
    import::{grid_criteria, relation, strip_groups},
};
use tablecraft_sql::{
    ParseLimits, parse_expression_strict,
    query::{Assignment, Query, Statement, Update},
    select::{Expression, SelectPredicate},
};

pub(super) fn build_ast(
    draft: &QueryDesignDraft,
    metadata: &[DesignTableMetadata],
) -> Result<Query, QueryDesignError> {
    if draft.totals || draft.predicate != SelectPredicate::All {
        return Err(QueryDesignError::Unsupported);
    }
    super::totals::validate_totals_off(draft)?;
    let mut assignments = Vec::new();
    let mut targets: Vec<(u64, &str)> = Vec::new();
    assignments
        .try_reserve_exact(draft.columns.len())
        .map_err(|_| QueryDesignError::Limit)?;
    targets
        .try_reserve_exact(draft.columns.len())
        .map_err(|_| QueryDesignError::Limit)?;

    for column in &draft.columns {
        if column.update_to.trim().is_empty() {
            continue;
        }
        let Expression::Field(target) = expression(draft, &column.expression)? else {
            return Err(QueryDesignError::InvalidReference);
        };
        let (source, field) = resolve_optional_field(draft, metadata, &target)?
            .ok_or(QueryDesignError::InvalidReference)?;
        if targets
            .iter()
            .any(|&(id, name)| id == source.id && name.eq_ignore_ascii_case(&field.name))
        {
            return Err(QueryDesignError::InvalidReference);
        }
        targets.push((source.id, field.name.as_str()));
        let value = parse_expression_strict(&column.update_to, ParseLimits::default())?;
        assignments.push(Assignment {
            target,
            value: validated_with_aggregates(draft, metadata, value, false)?,
        });
    }
    if assignments.is_empty() {
        return Err(QueryDesignError::NoAssignments);
    }
    Ok(Query {
        // NO_CLONE: The owned SQL AST retains its own declaration namespace
        // after this borrowed mutable design owner changes or is released.
        parameters: draft.parameters.clone(),
        statement: Statement::Update(Box::new(Update {
            sources: relations(draft, metadata)?,
            assignments,
            selection: super::criteria::selection(draft, metadata)?,
        })),
    })
}

pub(super) fn imported(query: Query) -> Result<QueryDesignDraft, QueryDesignError> {
    let Statement::Update(update) = query.statement else {
        return Err(QueryDesignError::Unsupported);
    };
    let mut draft = QueryDesignDraft {
        operation: DesignOperation::Update,
        parameters: query.parameters,
        ..QueryDesignDraft::default()
    };
    if update.assignments.len() > MAX_DESIGN_COLUMNS {
        return Err(QueryDesignError::Limit);
    }
    draft
        .columns
        .try_reserve_exact(update.assignments.len())
        .map_err(|_| QueryDesignError::Limit)?;

    for source in &update.sources {
        relation(source, &mut draft)?;
    }
    for mut assignment in update.assignments {
        visit(&mut assignment.value, &mut |_| Ok(()))?;
        draft.columns.push(DesignColumn {
            update_to: assignment.value.to_string(),
            total: DesignTotal::GroupBy,
            expression: DesignExpression::Expression(assignment.target.to_string()),
            alias: None,
            show: true,
            sort: None,
            criteria: Vec::new(),
        });
    }
    if let Some(mut selection) = update.selection {
        visit(&mut selection, &mut |_| Ok(()))?;
        grid_criteria(&mut draft, selection, DesignTotal::GroupBy)?;
    }
    super::build::validate_shape(&draft)?;
    Ok(draft)
}

pub(super) fn import(
    mut query: Query,
    metadata: &[DesignTableMetadata],
) -> Result<BuiltQueryDesign, QueryDesignError> {
    let Statement::Update(update) = &mut query.statement else {
        return Err(QueryDesignError::Unsupported);
    };
    for index in 0..update.sources.len() {
        // Move one real relation through the existing semantic normalizer,
        // then restore its slot. Removing before pushing preserves capacity;
        // swapping back preserves order without a dummy relation or a copy.
        let source = update.sources.swap_remove(index);
        update.sources.push(strip_groups(source));
        let last = update.sources.len() - 1;
        update.sources.swap(index, last);
    }
    let canonical = query.to_string();
    let draft = imported(query)?;
    let built = build(&draft, metadata)?;
    if canonical != built.sql {
        return Err(QueryDesignError::Unsupported);
    }
    Ok(built)
}
