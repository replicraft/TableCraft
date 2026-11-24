//! Whole-record DELETE design uses typed target roles and existing relation/criteria owners.
pub(super) mod targets;

use super::{
    BuiltQueryDesign, DesignColumn, DesignDeleteRole, DesignDeleteTargetMode, DesignExpression,
    DesignOperation, DesignTableMetadata, DesignTotal, MAX_DESIGN_COLUMNS, QueryDesignDraft,
    QueryDesignError, build,
    build::{source_name, visit},
    import::{grid_criteria, relation, strip_groups},
};
use tablecraft_sql::query::{Delete, Query, Statement};
pub use targets::{
    delete_baseline_mode, set_delete_role, set_delete_target_mode, validate_delete_operand,
    validate_delete_restore,
};

pub(super) fn build_ast(
    draft: &QueryDesignDraft,
    metadata: &[DesignTableMetadata],
) -> Result<Query, QueryDesignError> {
    super::validate_operation(draft, DesignOperation::Delete)?;
    let targets = targets::names(draft)?;
    let sources = super::build::relations(draft, metadata)?;
    let selection = super::criteria::selection(draft, metadata)?;
    Ok(Query {
        // NO_CLONE: The returned owned SQL AST outlives this borrowed mutable
        // design. Its declaration namespace must remain independently immutable.
        parameters: draft.parameters.clone(),
        statement: Statement::Delete(Box::new(Delete {
            distinct_row: draft.delete_distinct_row,
            targets,
            sources,
            selection,
        })),
    })
}

pub(super) fn imported(query: Query) -> Result<QueryDesignDraft, QueryDesignError> {
    let Statement::Delete(delete) = query.statement else {
        return Err(QueryDesignError::Unsupported);
    };
    let mut draft = QueryDesignDraft {
        operation: DesignOperation::Delete,
        delete_target_mode: if delete.targets.is_empty() {
            DesignDeleteTargetMode::Global
        } else {
            DesignDeleteTargetMode::Explicit
        },
        delete_distinct_row: delete.distinct_row,
        parameters: query.parameters,
        ..QueryDesignDraft::default()
    };
    if delete.targets.len() > MAX_DESIGN_COLUMNS {
        return Err(QueryDesignError::Limit);
    }
    for source in &delete.sources {
        relation(source, &mut draft)?;
    }
    draft
        .columns
        .try_reserve_exact(delete.targets.len())
        .map_err(|_| QueryDesignError::Limit)?;
    for target in delete.targets {
        let mut matching = draft
            .sources
            .iter()
            .filter(|source| source_name(source).eq_ignore_ascii_case(target.as_str()));
        let source = matching.next().ok_or(QueryDesignError::InvalidReference)?;
        if matching.next().is_some() {
            return Err(QueryDesignError::InvalidReference);
        }
        let source_id = source.id;
        draft.columns.push(DesignColumn {
            delete_role: DesignDeleteRole::From,
            update_to: String::new(),
            total: DesignTotal::GroupBy,
            expression: DesignExpression::AllFields(Some(source_id)),
            alias: None,
            show: true,
            sort: None,
            criteria: Vec::new(),
        });
    }
    if let Some(mut selection) = delete.selection {
        visit(&mut selection, &mut |_| Ok(()))?;
        grid_criteria(&mut draft, selection, DesignTotal::GroupBy)?;
    }
    super::build::validate_shape(&draft)?;
    targets::validate_complete(&draft)?;
    Ok(draft)
}

pub(super) fn import(
    mut query: Query,
    metadata: &[DesignTableMetadata],
) -> Result<BuiltQueryDesign, QueryDesignError> {
    let Statement::Delete(delete) = &mut query.statement else {
        return Err(QueryDesignError::Unsupported);
    };
    for index in 0..delete.sources.len() {
        // Move each relation through the shared normalizer and restore its
        // position without a placeholder source or cloned relation tree.
        let source = delete.sources.swap_remove(index);
        delete.sources.push(strip_groups(source));
        let last = delete.sources.len() - 1;
        delete.sources.swap(index, last);
    }
    let canonical = query.to_string();
    let draft = imported(query)?;
    let built = build(&draft, metadata)?;
    if canonical != built.sql {
        return Err(QueryDesignError::Unsupported);
    }
    Ok(built)
}
