//! Allocation-free complete framing and borrowed scalar role admission.
use super::{
    Error, Original, declaration_error, identity,
    layout::{
        ALIAS, BEFORE_LENGTH, BINDING, BINDING_HEADER, BINDING_OCCURRENCE_AT, BINDING_RESERVED_AT,
        DATE, FIELD_BINDING, GROUPS, HAVING, HAVING_LENGTH, HEADER, JOIN_NODE, NAME_LENGTH,
        NO_BINDING, NODE_HEADER, NODE_KIND_AT, NODE_LEFT_AT, NODE_LEFT_ENDPOINT_AT,
        NODE_OCCURRENCE_AT, NODE_RESERVED_AT, NODE_RIGHT_AT, NODE_RIGHT_ENDPOINT_AT, NODE_TEXT_AT,
        NODES, PARAMETERS, PREDICATE, PRESENCE, PROFILE, PROJECTIONS, QUERY_ID, RESERVED, ROOTS,
        SORTS, SOURCE_ALIAS_AT, SOURCE_DEFINITION_AT, SOURCE_FLAGS_AT, SOURCE_HEADER, SOURCE_ID_AT,
        SOURCE_NAME_AT, SOURCE_NODE, SOURCE_RESERVED_AT, SOURCES, TAIL_RESERVED, TOP, TOTAL, WHERE,
        WHERE_LENGTH,
    },
    read, source_identity,
};
use crate::transaction::intent::select_original::{
    self, body,
    layout::{GROUP_HEADER, PARAMETER_HEADER, PROJECTION_HEADER, SORT_HEADER},
};
use crate::{
    QueryAttribute, RelationalSelectJoinKind, SelectQueryPredicate, SelectQueryProjection,
    header::check, queries::select::validation,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};
use tablecraft_schema::NameComparison;

pub(super) struct Frame<'a> {
    pub name: &'a str,
    pub predicate: SelectQueryPredicate,
    pub captured_at: LegacyDateTime,
    pub before_length: u64,
    pub before_binding: [u8; super::binding::DIGEST_BYTES],
    pub native_id: i32,
    pub sources: usize,
    pub sources_at: usize,
    pub nodes: usize,
    pub nodes_at: usize,
    pub roots: usize,
    pub roots_at: usize,
    pub parameters: usize,
    pub parameters_at: usize,
    pub projections: usize,
    pub projections_at: usize,
    pub selection: Option<&'a str>,
    pub groups: usize,
    pub groups_at: usize,
    pub having: Option<&'a str>,
    pub sorts: usize,
    pub sorts_at: usize,
}

pub(super) struct Source<'a> {
    pub native_id: i32,
    pub definition: u32,
    pub table: &'a str,
    pub alias: Option<&'a str>,
    pub end: usize,
}

impl Source<'_> {
    pub fn label(&self) -> &str {
        self.alias.unwrap_or(self.table)
    }
}

#[derive(Clone, Copy)]
pub(super) enum Node<'a> {
    Source {
        occurrence: u32,
        end: usize,
    },
    Join {
        left: u32,
        right: u32,
        left_endpoint: u32,
        right_endpoint: u32,
        kind: RelationalSelectJoinKind,
        condition: &'a str,
        end: usize,
    },
}

impl Node<'_> {
    pub fn end(self) -> usize {
        match self {
            Self::Source { end, .. } | Self::Join { end, .. } => end,
        }
    }
}

pub(super) struct Projection<'a> {
    pub value: SelectQueryProjection<'a>,
    pub number: Option<u16>,
    pub occurrence: Option<u32>,
    pub end: usize,
}

pub(super) fn preflight<'a, T: Original>(
    bytes: &'a [u8],
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Frame<'a>, Error> {
    check(budget, cancelled)?;
    if bytes.len() < HEADER
        || u32::try_from(bytes.len()).is_err()
        || bytes.get(..T::PREFIX.len()) != Some(T::PREFIX)
    {
        return Err(Error::InvalidRecord);
    }
    if bytes.get(..T::MAGIC.len()) != Some(T::MAGIC) {
        return Err(Error::UnsupportedVersion);
    }
    budget.charge(Resource::Steps, bytes.len() as u64)?;
    let presence = u16::from_le_bytes(read(bytes, PRESENCE)?);
    if u32::from_le_bytes(read(bytes, TOTAL)?) as usize != bytes.len()
        || u16::from_le_bytes(read(bytes, PROFILE)?) != T::PROFILE
        || presence & !(WHERE | HAVING) != 0
        || u16::from_le_bytes(read(bytes, RESERVED)?) != 0
        || u16::from_le_bytes(read(bytes, TAIL_RESERVED)?) != 0
    {
        return Err(Error::InvalidRecord);
    }
    let before_length = u64::from_le_bytes(read(bytes, BEFORE_LENGTH)?);
    let native_id = i32::from_le_bytes(read(bytes, QUERY_ID)?);
    identity::<T>(before_length, native_id)?;
    let captured_at = LegacyDateTime::from_bits(u64::from_le_bytes(read(bytes, DATE)?))
        .map_err(|_| Error::InvalidRecord)?;
    let predicate = body::predicate(
        u16::from_le_bytes(read(bytes, PREDICATE)?),
        u32::from_le_bytes(read(bytes, TOP)?),
    )?;
    let mut cursor = HEADER;
    let name = body::text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, NAME_LENGTH)?) as usize,
    )?;
    validation::name(name, budget, cancelled).map_err(declaration_error)?;
    let mut frame = Frame {
        name,
        predicate,
        captured_at,
        before_length,
        before_binding: read(bytes, BINDING)?,
        native_id,
        sources: u32::from_le_bytes(read(bytes, SOURCES)?) as usize,
        sources_at: cursor,
        nodes: u32::from_le_bytes(read(bytes, NODES)?) as usize,
        nodes_at: 0,
        roots: u32::from_le_bytes(read(bytes, ROOTS)?) as usize,
        roots_at: 0,
        parameters: u32::from_le_bytes(read(bytes, PARAMETERS)?) as usize,
        parameters_at: 0,
        projections: u32::from_le_bytes(read(bytes, PROJECTIONS)?) as usize,
        projections_at: 0,
        selection: None,
        groups: u32::from_le_bytes(read(bytes, GROUPS)?) as usize,
        groups_at: 0,
        having: None,
        sorts: u32::from_le_bytes(read(bytes, SORTS)?) as usize,
        sorts_at: 0,
    };
    if frame.sources == 0
        || frame.nodes < frame.sources
        || frame.roots == 0
        || frame.roots > frame.sources
        || frame.projections == 0
    {
        return Err(Error::InvalidRecord);
    }
    let minimum = [
        (frame.sources, SOURCE_HEADER),
        (frame.nodes, NODE_HEADER),
        (frame.roots, size_of::<u32>()),
        (frame.parameters, PARAMETER_HEADER),
        (frame.projections, BINDING_HEADER + PROJECTION_HEADER),
        (frame.groups, GROUP_HEADER),
        (frame.sorts, SORT_HEADER),
    ]
    .into_iter()
    .try_fold(0usize, |sum, (count, width)| {
        sum.checked_add(count.checked_mul(width)?)
    })
    .ok_or(Error::InvalidRecord)?;
    if minimum > bytes.len() - cursor {
        return Err(Error::InvalidRecord);
    }
    let rows = [
        frame.nodes,
        frame.parameters,
        frame.projections,
        frame.groups,
        frame.sorts,
        usize::from(presence & WHERE != 0),
        usize::from(presence & HAVING != 0),
    ]
    .into_iter()
    .try_fold(
        [
            QueryAttribute::Start,
            QueryAttribute::Type,
            QueryAttribute::Flags,
            QueryAttribute::End,
        ]
        .len(),
        usize::checked_add,
    )
    .ok_or(Error::InvalidRecord)?;
    u32::try_from(rows).map_err(|_| Error::InvalidRecord)?;

    for index in 0..frame.sources {
        let current = source(bytes, cursor, budget, cancelled)?;
        source_identity(
            before_length,
            native_id,
            current.native_id,
            current.definition,
        )?;
        for prior in 0..index {
            let prior = frame.source(bytes, prior, budget, cancelled)?;
            budget.charge(
                Resource::Steps,
                current.label().len().max(prior.label().len()) as u64,
            )?;
            if NameComparison::AsciiInsensitive.equals(current.label(), prior.label()) {
                return Err(Error::InvalidRecord);
            }
        }
        cursor = current.end;
    }
    frame.nodes_at = cursor;
    for index in 0..frame.nodes {
        cursor = node(bytes, cursor, index, budget, cancelled)?.end();
    }
    frame.roots_at = cursor;
    cursor = body::end(
        bytes,
        cursor,
        frame
            .roots
            .checked_mul(size_of::<u32>())
            .ok_or(Error::InvalidRecord)?,
    )?;
    frame.parameters_at = cursor;
    for position in 0..frame.parameters {
        let current = body::parameter(bytes, cursor, budget, cancelled)?;
        let mut earlier_at = frame.parameters_at;
        for _ in 0..position {
            let earlier = body::parameter(bytes, earlier_at, budget, cancelled)?;
            budget.charge(
                Resource::Steps,
                current.name.len().max(earlier.name.len()) as u64,
            )?;
            if NameComparison::AsciiInsensitive.equals(current.name, earlier.name) {
                return Err(Error::InvalidRecord);
            }
            earlier_at = earlier.end;
        }
        cursor = current.end;
    }
    frame.projections_at = cursor;
    for _ in 0..frame.projections {
        cursor = frame.projection(bytes, cursor, budget, cancelled)?.end;
    }
    frame.selection = body::optional(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, WHERE_LENGTH)?) as usize,
        presence & WHERE != 0,
    )?;
    if let Some(text) = frame.selection {
        validation::expression(text, budget, cancelled).map_err(declaration_error)?;
    }
    frame.groups_at = cursor;
    for _ in 0..frame.groups {
        cursor = body::group(bytes, cursor, budget, cancelled)?.1;
    }
    frame.having = body::optional(
        bytes,
        &mut cursor,
        u32::from_le_bytes(read(bytes, HAVING_LENGTH)?) as usize,
        presence & HAVING != 0,
    )?;
    if let Some(text) = frame.having {
        validation::expression(text, budget, cancelled).map_err(declaration_error)?;
    }
    frame.sorts_at = cursor;
    for _ in 0..frame.sorts {
        cursor = body::sort(bytes, cursor, budget, cancelled)?.end;
    }
    if cursor != bytes.len() {
        return Err(Error::InvalidRecord);
    }
    super::topology::validate(bytes, &frame, budget, cancelled)?;
    Ok(frame)
}

impl<'a> Frame<'a> {
    pub fn source(
        &self,
        bytes: &'a [u8],
        index: usize,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Source<'a>, Error> {
        if index >= self.sources {
            return Err(Error::InvalidRecord);
        }
        let mut cursor = self.sources_at;
        for position in 0..=index {
            let value = source(bytes, cursor, budget, cancelled)?;
            if position == index {
                return Ok(value);
            }
            cursor = value.end;
        }
        Err(Error::InvalidRecord)
    }

    pub fn node(
        &self,
        bytes: &'a [u8],
        index: usize,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Node<'a>, Error> {
        if index >= self.nodes {
            return Err(Error::InvalidRecord);
        }
        let mut cursor = self.nodes_at;
        for position in 0..=index {
            let value = node(bytes, cursor, position, budget, cancelled)?;
            if position == index {
                return Ok(value);
            }
            cursor = value.end();
        }
        Err(Error::InvalidRecord)
    }

    pub fn root(&self, bytes: &[u8], index: usize) -> Result<usize, Error> {
        if index >= self.roots {
            return Err(Error::InvalidRecord);
        }
        let at = self
            .roots_at
            .checked_add(
                index
                    .checked_mul(size_of::<u32>())
                    .ok_or(Error::InvalidRecord)?,
            )
            .ok_or(Error::InvalidRecord)?;
        Ok(u32::from_le_bytes(read(bytes, at)?) as usize)
    }

    pub fn projection(
        &self,
        bytes: &'a [u8],
        at: usize,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Projection<'a>, Error> {
        let projection_at = body::end(bytes, at, BINDING_HEADER)?;
        let tag = u16::from_le_bytes(read(bytes, at)?);
        let occurrence = u32::from_le_bytes(read(bytes, at + BINDING_OCCURRENCE_AT)?);
        if u16::from_le_bytes(read(bytes, at + BINDING_RESERVED_AT)?) != 0
            || !matches!(tag, NO_BINDING | FIELD_BINDING)
            || (tag == NO_BINDING && occurrence != 0)
        {
            return Err(Error::InvalidRecord);
        }
        let projection = body::projection_with(
            bytes,
            projection_at,
            budget,
            cancelled,
            |value, budget, cancelled| {
                self.validate_projection(bytes, value, tag, occurrence, budget, cancelled)
                    .map_err(primitive_error)
            },
        )?;
        Ok(Projection {
            value: projection.value,
            number: projection.number,
            occurrence: (tag == FIELD_BINDING).then_some(occurrence),
            end: projection.end,
        })
    }

    fn validate_projection(
        &self,
        bytes: &'a [u8],
        value: SelectQueryProjection<'a>,
        tag: u16,
        occurrence: u32,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(), Error> {
        let source = match value {
            SelectQueryProjection::Field(_) if tag == FIELD_BINDING => {
                self.source(bytes, occurrence as usize, budget, cancelled)?
            }
            SelectQueryProjection::Wildcard { qualifier } if tag == NO_BINDING => {
                let mut selected = self.source(bytes, 0, budget, cancelled)?;
                if let Some(qualifier) = qualifier {
                    let mut found = false;
                    for index in 0..self.sources {
                        let current = self.source(bytes, index, budget, cancelled)?;
                        budget.charge(
                            Resource::Steps,
                            qualifier.len().max(current.label().len()) as u64,
                        )?;
                        if NameComparison::AsciiInsensitive.equals(qualifier, current.label()) {
                            if found {
                                return Err(Error::InvalidRecord);
                            }
                            found = true;
                            selected = current;
                        }
                    }
                    if !found {
                        return Err(Error::InvalidRecord);
                    }
                }
                selected
            }
            SelectQueryProjection::Expression { .. } if tag == NO_BINDING => {
                self.source(bytes, 0, budget, cancelled)?
            }
            _ => return Err(Error::InvalidRecord),
        };
        validation::projection(value, source.label(), budget, cancelled).map_err(declaration_error)
    }
}

fn source<'a>(
    bytes: &'a [u8],
    at: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Source<'a>, Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Rows, 1)?;
    let mut cursor = body::end(bytes, at, SOURCE_HEADER)?;
    let flags = u16::from_le_bytes(read(bytes, at + SOURCE_FLAGS_AT)?);
    if flags & !ALIAS != 0 || u16::from_le_bytes(read(bytes, at + SOURCE_RESERVED_AT)?) != 0 {
        return Err(Error::InvalidRecord);
    }
    let table = body::text(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at + SOURCE_NAME_AT)?) as usize,
    )?;
    let alias = body::optional(
        bytes,
        &mut cursor,
        u16::from_le_bytes(read(bytes, at + SOURCE_ALIAS_AT)?) as usize,
        flags & ALIAS != 0,
    )?;
    validation::name(table, budget, cancelled).map_err(declaration_error)?;
    if let Some(alias) = alias {
        validation::name(alias, budget, cancelled).map_err(declaration_error)?;
    }
    Ok(Source {
        native_id: i32::from_le_bytes(read(bytes, at + SOURCE_ID_AT)?),
        definition: u32::from_le_bytes(read(bytes, at + SOURCE_DEFINITION_AT)?),
        table,
        alias,
        end: cursor,
    })
}

fn node<'a>(
    bytes: &'a [u8],
    at: usize,
    position: usize,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<Node<'a>, Error> {
    check(budget, cancelled)?;
    budget.charge(Resource::Rows, 1)?;
    let mut cursor = body::end(bytes, at, NODE_HEADER)?;
    let tag = read::<1>(bytes, at)?[0];
    let kind = read::<1>(bytes, at + NODE_KIND_AT)?[0];
    if u16::from_le_bytes(read(bytes, at + NODE_RESERVED_AT)?) != 0 {
        return Err(Error::InvalidRecord);
    }
    let occurrence = u32::from_le_bytes(read(bytes, at + NODE_OCCURRENCE_AT)?);
    let left = u32::from_le_bytes(read(bytes, at + NODE_LEFT_AT)?);
    let right = u32::from_le_bytes(read(bytes, at + NODE_RIGHT_AT)?);
    let left_endpoint = u32::from_le_bytes(read(bytes, at + NODE_LEFT_ENDPOINT_AT)?);
    let right_endpoint = u32::from_le_bytes(read(bytes, at + NODE_RIGHT_ENDPOINT_AT)?);
    let length = u32::from_le_bytes(read(bytes, at + NODE_TEXT_AT)?) as usize;
    match tag {
        SOURCE_NODE
            if kind == 0
                && left == 0
                && right == 0
                && left_endpoint == 0
                && right_endpoint == 0
                && length == 0 =>
        {
            Ok(Node::Source {
                occurrence,
                end: cursor,
            })
        }
        JOIN_NODE
            if occurrence == 0
                && left != right
                && (left as usize) < position
                && (right as usize) < position =>
        {
            let kind = RelationalSelectJoinKind::from_native_flag(i16::from(kind))
                .ok_or(Error::InvalidRecord)?;
            let condition = body::text(bytes, &mut cursor, length)?;
            validation::expression(condition, budget, cancelled).map_err(declaration_error)?;
            Ok(Node::Join {
                left,
                right,
                left_endpoint,
                right_endpoint,
                kind,
                condition,
                end: cursor,
            })
        }
        _ => Err(Error::InvalidRecord),
    }
}

fn primitive_error(error: Error) -> select_original::Error {
    match error {
        Error::Inspect(error) => select_original::Error::Inspect(error),
        Error::Binding(error) => select_original::Error::Binding(error),
        Error::InvalidRecord => select_original::Error::InvalidRecord,
        Error::UnsupportedVersion => select_original::Error::UnsupportedVersion,
    }
}
