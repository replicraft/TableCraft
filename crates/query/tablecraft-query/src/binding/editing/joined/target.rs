//! Metadata selects one written occurrence; original row handles remain separate.
use crate::{
    QueryError, Source,
    binding::{Binder, mutation_relation, resolve},
    plan::{Relation, RelationNode},
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_sql::{
    query::{Query, Statement},
    select::{Table, TableSource},
};

/// One metadata-resolved written UPDATE occurrence, without write authority.
#[derive(Clone, Copy)]
pub struct JoinedUpdateTarget<'a> {
    /// Written local table name, distinct from its occurrence alias.
    pub table: &'a str,
    /// Effective written qualifier identifying this one occurrence.
    pub qualifier: &'a str,
}

/// Resolve all SET target fields against complete local relation metadata.
/// Qualified and bare targets must identify the same occurrence. Parameters
/// never substitute for target fields. This performs no execution or row scan.
///
/// # Errors
/// Refuses missing/ambiguous fields, multiple targets, unsupported relation
/// metadata/syntax, source failures, cancellation and caller resource exhaustion.
pub fn resolve_joined_update_target<'q>(
    query: &'q Query,
    source: &dyn Source,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<JoinedUpdateTarget<'q>, QueryError> {
    let _span = tracing::debug_span!("query.update.joined_target").entered();
    crate::validate_update_read_syntax(query, budget, cancelled)?;
    let Statement::Update(update) = &query.statement else {
        return Err(QueryError::Unsupported);
    };
    if update.assignments.is_empty()
        || update.sources.is_empty()
        || matches!(update.sources.as_slice(), [TableSource::Table(_)])
    {
        return Err(QueryError::Unsupported);
    }
    crate::binding::mutation_parameters::admit(&query.parameters, Some(budget), cancelled)?;
    let mut binder = Binder::mutation(source, budget, cancelled);
    binder.parameters = binder.bind_parameters(&query.parameters)?;
    binder.parameter_scope = binder.scope_indices(binder.parameters.len())?;
    let relation = mutation_relation::bind_local_sources(&update.sources, &mut binder)?;
    admit_relation(&relation, &mut binder)?;
    let mut selected = None;
    for assignment in &update.assignments {
        binder.work()?;
        for slot in &relation.slots {
            charge_name(&slot.name, assignment.target.name.as_str(), &mut binder)?;
            if let Some(qualifier) = &assignment.target.qualifier
                && let Some(label) = &slot.qualifier
            {
                charge_name(label, qualifier.as_str(), &mut binder)?;
            }
        }
        let index = resolve(&assignment.target, &relation.slots)?.ok_or(QueryError::UnknownName)?;
        let qualifier = qualifier_at(&relation, index, &mut binder)?;
        if let Some(prior) = selected {
            charge_name(prior, qualifier, &mut binder)?;
            if !qualifier.eq_ignore_ascii_case(prior) {
                return Err(QueryError::Unsupported);
            }
        } else {
            selected = Some(qualifier);
        }
    }
    let qualifier = selected.ok_or(QueryError::UnknownName)?;
    let mut table = None;
    for source in &update.sources {
        written_table(source, qualifier, &mut table, &mut binder, 1)?;
    }
    let table = table.ok_or(QueryError::UnknownName)?;
    Ok(JoinedUpdateTarget {
        table: table.name.as_str(),
        qualifier: table.alias.as_ref().unwrap_or(&table.name).as_str(),
    })
}

fn admit_relation(relation: &Relation, binder: &mut Binder<'_>) -> Result<(), QueryError> {
    binder.work()?;
    match &relation.node {
        RelationNode::Table {
            multivalues,
            members,
            recordsets,
            ..
        } => {
            if !multivalues.is_empty()
                || !members.is_empty()
                || !recordsets.is_empty()
                || relation
                    .slots
                    .iter()
                    .any(|slot| !slot.available || slot.member.is_some())
            {
                return Err(QueryError::Unsupported);
            }
            Ok(())
        }
        RelationNode::Join {
            left,
            right,
            condition,
            ..
        } => {
            if !crate::binding::mutation_scalar::predicate_admitted(condition) {
                return Err(QueryError::Unsupported);
            }
            admit_relation(left, binder)?;
            admit_relation(right, binder)
        }
        RelationNode::Cross(left, right) => {
            admit_relation(left, binder)?;
            admit_relation(right, binder)
        }
        _ => Err(QueryError::Unsupported),
    }
}

fn qualifier_at<'r>(
    relation: &'r Relation,
    index: usize,
    binder: &mut Binder<'_>,
) -> Result<&'r str, QueryError> {
    binder.work()?;
    match &relation.node {
        RelationNode::Table { .. } => relation
            .slots
            .first()
            .and_then(|slot| slot.qualifier.as_deref())
            .filter(|_| index < relation.row_width())
            .ok_or(QueryError::Source),
        RelationNode::Join { left, right, .. } | RelationNode::Cross(left, right) => {
            if index < left.row_width() {
                qualifier_at(left, index, binder)
            } else {
                qualifier_at(right, index - left.row_width(), binder)
            }
        }
        _ => Err(QueryError::Unsupported),
    }
}

fn written_table<'q>(
    source: &'q TableSource,
    qualifier: &str,
    selected: &mut Option<&'q Table>,
    binder: &mut Binder<'_>,
    depth: usize,
) -> Result<(), QueryError> {
    binder.tick(depth)?;
    match source {
        TableSource::Table(table) if table.database.is_none() => {
            let label = table.alias.as_ref().unwrap_or(&table.name).as_str();
            charge_name(label, qualifier, binder)?;
            if label.eq_ignore_ascii_case(qualifier) && selected.replace(table).is_some() {
                return Err(QueryError::AmbiguousName);
            }
            Ok(())
        }
        TableSource::Join { left, right, .. } => {
            written_table(left, qualifier, selected, binder, depth + 1)?;
            written_table(right, qualifier, selected, binder, depth + 1)
        }
        TableSource::Group {
            source,
            alias: None,
        } => written_table(source, qualifier, selected, binder, depth + 1),
        _ => Err(QueryError::Unsupported),
    }
}

fn charge_name(left: &str, right: &str, binder: &mut Binder<'_>) -> Result<(), QueryError> {
    binder.work()?;
    if let Some(work) = &mut binder.budget {
        work.charge(Resource::Steps, left.len().max(right.len()) as u64)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
