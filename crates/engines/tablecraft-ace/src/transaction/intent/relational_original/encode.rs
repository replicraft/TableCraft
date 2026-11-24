//! Encode only validated nominal data after complete size and resource admission.
use super::{
    Error, Original, View,
    layout::{
        ALIAS, BINDING_HEADER, FIELD_BINDING, HAVING, HEADER, JOIN_NODE, NO_BINDING, NODE_HEADER,
        PROFILE, SOURCE_HEADER, SOURCE_NODE, WHERE,
    },
    validate,
};
use crate::transaction::intent::select_original::{
    body,
    layout::{GROUP_HEADER, PARAMETER_HEADER, PROJECTION_HEADER, SORT_HEADER},
    records,
};
use crate::{InspectError, NativeRelationalSelectNode, header::check};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(in crate::transaction::intent) fn encode<T: Original>(
    view: View<'_>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<u8>, Error> {
    validate::<T>(&view, budget, cancelled)?;
    let declaration = view.declaration;
    let mut length = add(HEADER, declaration.name().len())?;
    for source in declaration.sources() {
        check(budget, cancelled)?;
        length = add(add(length, SOURCE_HEADER)?, source.table().len())?;
        length = add(length, source.alias().map_or(0, str::len))?;
    }
    for node in declaration.nodes() {
        check(budget, cancelled)?;
        length = add(length, NODE_HEADER)?;
        if let NativeRelationalSelectNode::Join { condition, .. } = node {
            length = add(length, condition.len())?;
        }
    }
    length = add(
        length,
        declaration
            .roots()
            .len()
            .checked_mul(size_of::<u32>())
            .ok_or(Error::InvalidRecord)?,
    )?;
    for parameter in declaration.parameters() {
        check(budget, cancelled)?;
        length = add(add(length, PARAMETER_HEADER)?, parameter.name().len())?;
    }
    for (projection, binding) in declaration.projections().iter().zip(view.bindings) {
        check(budget, cancelled)?;
        let projection = records::parts(projection, binding.map(|field| field.native_number()))?;
        length = add(add(length, BINDING_HEADER)?, PROJECTION_HEADER)?;
        for text in [
            Some(projection.body),
            projection.qualifier,
            projection.alias,
        ]
        .into_iter()
        .flatten()
        {
            length = add(length, text.len())?;
        }
    }
    for text in [declaration.selection(), declaration.having()]
        .into_iter()
        .flatten()
    {
        length = add(length, text.len())?;
    }
    for group in declaration.group_by() {
        length = add(add(length, GROUP_HEADER)?, group.len())?;
    }
    for sort in declaration.order_by() {
        length = add(add(length, SORT_HEADER)?, sort.expression().len())?;
    }
    let total = u32::try_from(length).map_err(|_| Error::InvalidRecord)?;
    budget.charge_allocation(length as u64, 1)?;
    budget.charge(Resource::Steps, length as u64)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(length)
        .map_err(|_| InspectError::Allocation)?;
    let presence = if declaration.selection().is_some() {
        WHERE
    } else {
        0
    } | if declaration.having().is_some() {
        HAVING
    } else {
        0
    };
    bytes.extend_from_slice(T::MAGIC);
    bytes.extend_from_slice(&total.to_le_bytes());
    bytes.extend_from_slice(&T::PROFILE.to_le_bytes());
    bytes.extend_from_slice(&presence.to_le_bytes());
    bytes.extend_from_slice(&view.before_length.to_le_bytes());
    bytes.extend_from_slice(view.before_binding);
    bytes.extend_from_slice(&view.native_id.to_le_bytes());
    bytes.extend_from_slice(&declaration.captured_at().to_bits().to_le_bytes());
    bytes.extend_from_slice(&body::flags(declaration.predicate()).to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(
        &declaration
            .predicate()
            .top
            .map_or(0, |top| top.count)
            .to_le_bytes(),
    );
    for count in [
        declaration.sources().len(),
        declaration.nodes().len(),
        declaration.roots().len(),
        declaration.parameters().len(),
        declaration.projections().len(),
        declaration.group_by().len(),
        declaration.order_by().len(),
    ] {
        bytes.extend_from_slice(
            &u32::try_from(count)
                .map_err(|_| Error::InvalidRecord)?
                .to_le_bytes(),
        );
    }
    for text in [declaration.selection(), declaration.having()] {
        bytes.extend_from_slice(&(text.map_or(0, str::len) as u32).to_le_bytes());
    }
    bytes.extend_from_slice(&(declaration.name().len() as u16).to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(declaration.name().as_bytes());

    for (source, observed) in declaration.sources().iter().zip(view.occurrences) {
        check(budget, cancelled)?;
        bytes.extend_from_slice(&observed.native_id().to_le_bytes());
        bytes.extend_from_slice(&observed.definition_page().to_le_bytes());
        bytes.extend_from_slice(&(source.table().len() as u16).to_le_bytes());
        bytes.extend_from_slice(&(source.alias().map_or(0, str::len) as u16).to_le_bytes());
        bytes.extend_from_slice(&if source.alias().is_some() { ALIAS } else { 0 }.to_le_bytes());
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(source.table().as_bytes());
        if let Some(alias) = source.alias() {
            bytes.extend_from_slice(alias.as_bytes());
        }
    }
    for node in declaration.nodes() {
        check(budget, cancelled)?;
        match node {
            NativeRelationalSelectNode::Source { occurrence } => {
                bytes.extend_from_slice(&[SOURCE_NODE, 0]);
                bytes.extend_from_slice(&0_u16.to_le_bytes());
                bytes.extend_from_slice(&occurrence.to_le_bytes());
                bytes.extend_from_slice(&[0; 5 * size_of::<u32>()]);
            }
            NativeRelationalSelectNode::Join {
                left_node,
                right_node,
                left_endpoint_occurrence,
                right_endpoint_occurrence,
                kind,
                condition,
            } => {
                bytes.extend_from_slice(&[JOIN_NODE, kind.native_flag() as u8]);
                bytes.extend_from_slice(&0_u16.to_le_bytes());
                bytes.extend_from_slice(&0_u32.to_le_bytes());
                for ordinal in [
                    left_node,
                    right_node,
                    left_endpoint_occurrence,
                    right_endpoint_occurrence,
                ] {
                    bytes.extend_from_slice(&ordinal.to_le_bytes());
                }
                bytes.extend_from_slice(&(condition.len() as u32).to_le_bytes());
                bytes.extend_from_slice(condition.as_bytes());
            }
        }
    }
    for root in declaration.roots() {
        check(budget, cancelled)?;
        bytes.extend_from_slice(&root.to_le_bytes());
    }
    for parameter in declaration.parameters() {
        check(budget, cancelled)?;
        records::parameter(&mut bytes, parameter);
    }
    for (projection, binding) in declaration.projections().iter().zip(view.bindings) {
        check(budget, cancelled)?;
        bytes.extend_from_slice(
            &if binding.is_some() {
                FIELD_BINDING
            } else {
                NO_BINDING
            }
            .to_le_bytes(),
        );
        bytes.extend_from_slice(&0_u16.to_le_bytes());
        bytes.extend_from_slice(&binding.map_or(0, |field| field.occurrence()).to_le_bytes());
        records::projection(
            &mut bytes,
            records::parts(projection, binding.map(|field| field.native_number()))?,
        );
    }
    if let Some(selection) = declaration.selection() {
        bytes.extend_from_slice(selection.as_bytes());
    }
    for group in declaration.group_by() {
        check(budget, cancelled)?;
        records::group(&mut bytes, group);
    }
    if let Some(having) = declaration.having() {
        bytes.extend_from_slice(having.as_bytes());
    }
    for sort in declaration.order_by() {
        check(budget, cancelled)?;
        records::sort(&mut bytes, sort);
    }
    if bytes.len() != length {
        return Err(Error::InvalidRecord);
    }
    check(budget, cancelled)?;
    Ok(bytes)
}

fn add(length: usize, extra: usize) -> Result<usize, Error> {
    length.checked_add(extra).ok_or(Error::InvalidRecord)
}
