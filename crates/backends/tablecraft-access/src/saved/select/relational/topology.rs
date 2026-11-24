//! Borrowed SQL relations retain ordered occurrences and postorder topology.
use super::super::{SavedSelectQueryDeclarationError as Error, vector};
use crate::saved::{SavedReadError, context::Context, declaration::comparison_text, render};
use tablecraft_ace::{RelationalSelectJoinKind, RelationalSelectQueryNode, SelectQuerySource};
use tablecraft_schema::NameComparison;
use tablecraft_sql::select::{JoinKind, Name, TableSource};

enum Node {
    Source {
        occurrence: u32,
    },
    Join {
        left_node: u32,
        right_node: u32,
        left_endpoint_occurrence: u32,
        right_endpoint_occurrence: u32,
        kind: RelationalSelectJoinKind,
        condition: String,
    },
}

#[derive(Clone, Copy)]
struct Subtree {
    node: u32,
    first_occurrence: u32,
}

struct Counts {
    sources: usize,
    nodes: usize,
}

pub(super) struct Topology<'a> {
    pub sources: Vec<SelectQuerySource<'a>>,
    nodes: Vec<Node>,
    pub roots: Vec<u32>,
}

impl<'a> Topology<'a> {
    pub(super) fn capture(
        relations: &'a [TableSource],
        context: &mut Context<'_>,
    ) -> Result<Self, Error> {
        if relations.is_empty() {
            return Err(Error::Unsupported);
        }
        let mut counts = Counts {
            sources: 0,
            nodes: 0,
        };
        for source in relations {
            count(source, 1, &mut counts, context)?;
        }
        u32::try_from(counts.sources).map_err(|_| Error::Unsupported)?;
        u32::try_from(counts.nodes).map_err(|_| Error::Unsupported)?;
        let mut topology = Self {
            sources: vector(counts.sources, context)?,
            nodes: vector(counts.nodes, context)?,
            roots: vector(relations.len(), context)?,
        };
        for source in relations {
            let subtree = topology.append(source, 1, context)?;
            topology.roots.push(subtree.node);
        }
        Ok(topology)
    }

    pub(super) fn nodes(
        &self,
        context: &mut Context<'_>,
    ) -> Result<Vec<RelationalSelectQueryNode<'_>>, Error> {
        let mut nodes = vector(self.nodes.len(), context)?;
        for node in &self.nodes {
            context.check()?;
            nodes.push(match node {
                Node::Source { occurrence } => RelationalSelectQueryNode::Source {
                    occurrence: *occurrence,
                },
                Node::Join {
                    left_node,
                    right_node,
                    left_endpoint_occurrence,
                    right_endpoint_occurrence,
                    kind,
                    condition,
                } => RelationalSelectQueryNode::Join {
                    left_node: *left_node,
                    right_node: *right_node,
                    left_endpoint_occurrence: *left_endpoint_occurrence,
                    right_endpoint_occurrence: *right_endpoint_occurrence,
                    kind: *kind,
                    condition,
                },
            });
        }
        Ok(nodes)
    }

    fn append(
        &mut self,
        source: &'a TableSource,
        depth: usize,
        context: &mut Context<'_>,
    ) -> Result<Subtree, Error> {
        check_depth(depth, context)?;
        match source {
            TableSource::Table(table) if table.database.is_none() => {
                comparison_text(table.name.as_str(), context)?;
                if let Some(alias) = &table.alias {
                    comparison_text(alias.as_str(), context)?;
                }
                let label = table.alias.as_ref().unwrap_or(&table.name).as_str();
                for earlier in &self.sources {
                    let earlier = earlier.alias.unwrap_or(earlier.table);
                    comparison_text(earlier, context)?;
                    comparison_text(label, context)?;
                    if NameComparison::AsciiInsensitive.equals(label, earlier) {
                        return Err(Error::Unsupported);
                    }
                }
                let occurrence =
                    u32::try_from(self.sources.len()).map_err(|_| Error::Unsupported)?;
                let node = u32::try_from(self.nodes.len()).map_err(|_| Error::Unsupported)?;
                self.sources.push(SelectQuerySource {
                    table: table.name.as_str(),
                    alias: table.alias.as_ref().map(Name::as_str),
                });
                self.nodes.push(Node::Source { occurrence });
                Ok(Subtree {
                    node,
                    first_occurrence: occurrence,
                })
            }
            TableSource::Group {
                source,
                alias: None,
            } => self.append(source, depth + 1, context),
            TableSource::Join {
                left,
                right,
                kind,
                condition,
            } => {
                let left = self.append(left, depth + 1, context)?;
                let right = self.append(right, depth + 1, context)?;
                let condition = render::expression(condition, context)?;
                comparison_text(&condition, context)?;
                let node = u32::try_from(self.nodes.len()).map_err(|_| Error::Unsupported)?;
                self.nodes.push(Node::Join {
                    left_node: left.node,
                    right_node: right.node,
                    left_endpoint_occurrence: left.first_occurrence,
                    right_endpoint_occurrence: right.first_occurrence,
                    kind: match kind {
                        JoinKind::Inner => RelationalSelectJoinKind::Inner,
                        JoinKind::Left => RelationalSelectJoinKind::Left,
                        JoinKind::Right => RelationalSelectJoinKind::Right,
                    },
                    condition,
                });
                Ok(Subtree {
                    node,
                    first_occurrence: left.first_occurrence,
                })
            }
            TableSource::Derived { .. }
            | TableSource::Group { alias: Some(_), .. }
            | TableSource::Table(_) => Err(Error::Unsupported),
        }
    }
}

fn count(
    source: &TableSource,
    depth: usize,
    counts: &mut Counts,
    context: &mut Context<'_>,
) -> Result<(), Error> {
    check_depth(depth, context)?;
    match source {
        TableSource::Table(table) if table.database.is_none() => {
            counts.sources = counts.sources.checked_add(1).ok_or(Error::Unsupported)?;
            counts.nodes = counts.nodes.checked_add(1).ok_or(Error::Unsupported)?;
        }
        TableSource::Group {
            source,
            alias: None,
        } => count(source, depth + 1, counts, context)?,
        TableSource::Join { left, right, .. } => {
            count(left, depth + 1, counts, context)?;
            count(right, depth + 1, counts, context)?;
            counts.nodes = counts.nodes.checked_add(1).ok_or(Error::Unsupported)?;
        }
        TableSource::Derived { .. }
        | TableSource::Group { alias: Some(_), .. }
        | TableSource::Table(_) => return Err(Error::Unsupported),
    }
    Ok(())
}

fn check_depth(depth: usize, context: &mut Context<'_>) -> Result<(), Error> {
    context.check()?;
    if depth > context.limits.max_depth {
        return Err(SavedReadError::SyntaxLimit.into());
    }
    Ok(())
}
