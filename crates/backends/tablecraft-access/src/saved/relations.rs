//! Bounded native join forests, independent of binding and user-row reads.
mod conditions;
mod forest;
mod render;
mod source;
use super::{SavedSelectError as E, context::Context};
use source::Source;
use tablecraft_ace::SavedQueryRow;
use tablecraft_sql::select::{JoinKind, TableSource};

pub(super) type SourceMembers = u32;
pub(super) const MAX_SOURCES: usize = SourceMembers::BITS as usize;
// Qualified consumer ceiling; not a universal native engine condition limit.
pub(super) const MAX_JOIN_PARTS: usize = 16;

pub(super) struct Relations<'a> {
    pub tables: [Option<&'a SavedQueryRow>; MAX_SOURCES],
    pub table_count: usize,
    pub joins: [Option<&'a SavedQueryRow>; MAX_JOIN_PARTS],
    pub join_count: usize,
}

impl Default for Relations<'_> {
    fn default() -> Self {
        Self {
            tables: [None; MAX_SOURCES],
            table_count: 0,
            joins: [None; MAX_JOIN_PARTS],
            join_count: 0,
        }
    }
}

const INNER: i16 = 1;
const LEFT: i16 = 2;
const RIGHT: i16 = 3;

fn kind(row: &SavedQueryRow) -> Result<JoinKind, E> {
    match row.flag() {
        Some(INNER) => Ok(JoinKind::Inner),
        Some(LEFT) => Ok(JoinKind::Left),
        Some(RIGHT) => Ok(JoinKind::Right),
        None => Err(E::InvalidMetadata),
        _ => Err(E::Unsupported),
    }
}
pub(super) fn read(
    fragments: &Relations<'_>,
    context: &mut Context<'_>,
) -> Result<Vec<TableSource>, E> {
    context.check()?;
    if fragments.table_count == 0 {
        if fragments.join_count != 0 {
            return Err(E::InvalidMetadata);
        }
        return context.reserve(0);
    }
    let forest = forest::Forest::build(fragments, context)?;
    render::read(&forest, context)
}
