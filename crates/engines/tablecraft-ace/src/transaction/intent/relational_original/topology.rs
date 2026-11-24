//! Complete borrowed forest checks use paid rescans, never scratch allocations.
use super::{
    Error,
    frame::{Frame, Node},
};
use crate::header::check;
use tablecraft_core::limits::ResourceBudget;

pub(super) fn validate<'a>(
    bytes: &'a [u8],
    frame: &Frame<'a>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    for occurrence in 0..frame.sources {
        leaf(bytes, frame, occurrence, budget, cancelled)?;
    }
    for index in 0..frame.nodes {
        check(budget, cancelled)?;
        parent(bytes, frame, index, frame.nodes, budget, cancelled)?;
        if let Node::Join {
            left,
            right,
            left_endpoint,
            right_endpoint,
            ..
        } = frame.node(bytes, index, budget, cancelled)?
        {
            if endpoint_root(
                bytes,
                frame,
                left_endpoint as usize,
                index,
                budget,
                cancelled,
            )? != left as usize
                || endpoint_root(
                    bytes,
                    frame,
                    right_endpoint as usize,
                    index,
                    budget,
                    cancelled,
                )? != right as usize
            {
                return Err(Error::InvalidRecord);
            }
        }
    }

    let mut root = 0;
    for occurrence in 0..frame.sources {
        let index = leaf(bytes, frame, occurrence, budget, cancelled)?;
        if parent(bytes, frame, index, frame.nodes, budget, cancelled)?.is_none() {
            if frame.root(bytes, root)? != index {
                return Err(Error::InvalidRecord);
            }
            root += 1;
        }
    }
    for index in 0..frame.nodes {
        check(budget, cancelled)?;
        if matches!(
            frame.node(bytes, index, budget, cancelled)?,
            Node::Join { .. }
        ) && parent(bytes, frame, index, frame.nodes, budget, cancelled)?.is_none()
        {
            if frame.root(bytes, root)? != index {
                return Err(Error::InvalidRecord);
            }
            root += 1;
        }
    }
    if root != frame.roots {
        return Err(Error::InvalidRecord);
    }
    Ok(())
}

fn leaf<'a>(
    bytes: &'a [u8],
    frame: &Frame<'a>,
    occurrence: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<usize, Error> {
    if occurrence >= frame.sources {
        return Err(Error::InvalidRecord);
    }
    let mut selected = None;
    for index in 0..frame.nodes {
        check(budget, cancelled)?;
        if let Node::Source {
            occurrence: current,
            ..
        } = frame.node(bytes, index, budget, cancelled)?
        {
            if current as usize >= frame.sources {
                return Err(Error::InvalidRecord);
            }
            if current as usize == occurrence && selected.replace(index).is_some() {
                return Err(Error::InvalidRecord);
            }
        }
    }
    selected.ok_or(Error::InvalidRecord)
}

fn parent<'a>(
    bytes: &'a [u8],
    frame: &Frame<'a>,
    child: usize,
    before: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Option<usize>, Error> {
    let mut selected = None;
    for index in 0..before {
        check(budget, cancelled)?;
        if let Node::Join { left, right, .. } = frame.node(bytes, index, budget, cancelled)? {
            for candidate in [left, right] {
                if candidate as usize == child && selected.replace(index).is_some() {
                    return Err(Error::InvalidRecord);
                }
            }
        }
    }
    Ok(selected)
}

fn endpoint_root<'a>(
    bytes: &'a [u8],
    frame: &Frame<'a>,
    occurrence: usize,
    before: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<usize, Error> {
    let mut current = leaf(bytes, frame, occurrence, budget, cancelled)?;
    while let Some(next) = parent(bytes, frame, current, before, budget, cancelled)? {
        check(budget, cancelled)?;
        if next <= current {
            return Err(Error::InvalidRecord);
        }
        current = next;
    }
    Ok(current)
}
