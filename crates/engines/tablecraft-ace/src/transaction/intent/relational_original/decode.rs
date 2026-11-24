//! Retain owned data only after complete borrowed framing and topology admission.
use super::{
    Data, Error, Original, View,
    frame::{self, Node},
    validate,
};
use crate::transaction::intent::select_original::body;
use crate::{
    InspectError, LocalSelectField, NativeLocalSelectProjection, NativeRelationalProjectionBinding,
    NativeRelationalSelectDeclaration, NativeRelationalSelectNode, NativeRelationalSelectSource,
    NativeRelationalSourceObservation, NativeSelectQueryParameter, NativeSelectQueryProjection,
    NativeSelectQuerySort, SelectQueryProjection, header::check, queries::select::clauses::Clauses,
};
use tablecraft_core::limits::ResourceBudget;

pub(in crate::transaction::intent) fn decode<T: Original>(
    bytes: &[u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<T, Error> {
    let frame = frame::preflight::<T>(bytes, budget, cancelled)?;
    let mut sources = vector(frame.sources, budget, cancelled)?;
    let mut occurrences = vector(frame.sources, budget, cancelled)?;
    for index in 0..frame.sources {
        let source = frame.source(bytes, index, budget, cancelled)?;
        sources.push(NativeRelationalSelectSource {
            table: own(source.table, budget, cancelled)?,
            alias: optional(source.alias, budget, cancelled)?,
        });
        occurrences.push(NativeRelationalSourceObservation {
            native_id: source.native_id,
            definition: source.definition,
        });
    }
    let mut nodes = vector(frame.nodes, budget, cancelled)?;
    for index in 0..frame.nodes {
        nodes.push(match frame.node(bytes, index, budget, cancelled)? {
            Node::Source { occurrence, .. } => NativeRelationalSelectNode::Source { occurrence },
            Node::Join {
                left,
                right,
                left_endpoint,
                right_endpoint,
                kind,
                condition,
                ..
            } => NativeRelationalSelectNode::Join {
                left_node: left,
                right_node: right,
                left_endpoint_occurrence: left_endpoint,
                right_endpoint_occurrence: right_endpoint,
                kind,
                condition: own(condition, budget, cancelled)?,
            },
        });
    }
    let mut roots = vector(frame.roots, budget, cancelled)?;
    for index in 0..frame.roots {
        check(budget, cancelled)?;
        roots.push(u32::try_from(frame.root(bytes, index)?).map_err(|_| Error::InvalidRecord)?);
    }
    let mut parameters = vector(frame.parameters, budget, cancelled)?;
    let mut cursor = frame.parameters_at;
    for _ in 0..frame.parameters {
        let parameter = body::parameter(bytes, cursor, budget, cancelled)?;
        parameters.push(NativeSelectQueryParameter {
            name: own(parameter.name, budget, cancelled)?,
            data_type: parameter.data_type,
        });
        cursor = parameter.end;
    }
    let mut projections = vector(frame.projections, budget, cancelled)?;
    let mut bindings = vector(frame.projections, budget, cancelled)?;
    cursor = frame.projections_at;
    for _ in 0..frame.projections {
        let projection = frame.projection(bytes, cursor, budget, cancelled)?;
        projections.push(match projection.value {
            SelectQueryProjection::Field(LocalSelectField {
                name,
                qualifier,
                alias,
            }) => NativeSelectQueryProjection::Source(NativeLocalSelectProjection::field(
                own(name, budget, cancelled)?,
                optional(qualifier, budget, cancelled)?,
                optional(alias, budget, cancelled)?,
            )),
            SelectQueryProjection::Wildcard { qualifier } => NativeSelectQueryProjection::Source(
                NativeLocalSelectProjection::wildcard(optional(qualifier, budget, cancelled)?),
            ),
            SelectQueryProjection::Expression { expression, alias } => {
                NativeSelectQueryProjection::Expression {
                    expression: own(expression, budget, cancelled)?,
                    alias: optional(alias, budget, cancelled)?,
                }
            }
        });
        bindings.push(match (projection.occurrence, projection.number) {
            (Some(occurrence), Some(number)) => {
                Some(NativeRelationalProjectionBinding { occurrence, number })
            }
            (None, None) => None,
            _ => return Err(Error::InvalidRecord),
        });
        cursor = projection.end;
    }
    let mut groups = vector(frame.groups, budget, cancelled)?;
    cursor = frame.groups_at;
    for _ in 0..frame.groups {
        let (group, end) = body::group(bytes, cursor, budget, cancelled)?;
        groups.push(own(group, budget, cancelled)?);
        cursor = end;
    }
    let mut sorts = vector(frame.sorts, budget, cancelled)?;
    cursor = frame.sorts_at;
    for _ in 0..frame.sorts {
        let sort = body::sort(bytes, cursor, budget, cancelled)?;
        sorts.push(NativeSelectQuerySort {
            expression: own(sort.expression, budget, cancelled)?,
            descending: sort.descending,
        });
        cursor = sort.end;
    }
    let declaration = NativeRelationalSelectDeclaration {
        name: own(frame.name, budget, cancelled)?,
        sources,
        nodes,
        roots,
        clauses: Clauses {
            predicate: frame.predicate,
            parameters,
            projections,
            selection: optional(frame.selection, budget, cancelled)?,
            group_by: groups,
            having: optional(frame.having, budget, cancelled)?,
            order_by: sorts,
        },
        captured_at: frame.captured_at,
    };
    validate::<T>(
        &View {
            declaration: &declaration,
            occurrences: &occurrences,
            bindings: &bindings,
            native_id: frame.native_id,
            before_length: frame.before_length,
            before_binding: &frame.before_binding,
        },
        budget,
        cancelled,
    )?;
    check(budget, cancelled)?;
    Ok(T::from_data(Data {
        declaration,
        occurrences,
        bindings,
        native_id: frame.native_id,
        before_length: frame.before_length,
        before_binding: frame.before_binding,
    }))
}

fn vector<T>(
    count: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<T>, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(count as u64, size_of::<T>() as u64)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    Ok(result)
}

fn own(
    text: &str,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<String, Error> {
    check(budget, cancelled)?;
    budget.charge_allocation(text.len() as u64, 1)?;
    let mut result = String::new();
    result
        .try_reserve_exact(text.len())
        .map_err(|_| InspectError::Allocation)?;
    result.push_str(text);
    Ok(result)
}

fn optional(
    text: Option<&str>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<String>, Error> {
    text.map(|text| own(text, budget, cancelled)).transpose()
}
