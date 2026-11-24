//! Borrowed SELECT roles shared by distinct one-source and relational data owners.
use crate::{
    NativeRelationalSelectDeclaration, NativeRelationalSelectNode, NativeRelationalSelectSource,
    NativeSelectQueryDeclaration, NativeSelectQueryParameter, NativeSelectQueryProjection,
    NativeSelectQuerySort, QueryAttribute, SelectQueryPredicate,
};

#[derive(Clone, Copy)]
pub(crate) enum Relations<'a> {
    Single {
        table: &'a str,
        alias: Option<&'a str>,
    },
    Forest {
        sources: &'a [NativeRelationalSelectSource],
        nodes: &'a [NativeRelationalSelectNode],
    },
}

#[derive(Clone, Copy)]
pub(crate) struct SelectView<'a> {
    pub relations: Relations<'a>,
    predicate: SelectQueryPredicate,
    parameters: &'a [NativeSelectQueryParameter],
    projections: &'a [NativeSelectQueryProjection],
    selection: Option<&'a str>,
    group_by: &'a [String],
    having: Option<&'a str>,
    order_by: &'a [NativeSelectQuerySort],
}

impl<'a> From<&'a NativeSelectQueryDeclaration> for SelectView<'a> {
    fn from(declaration: &'a NativeSelectQueryDeclaration) -> Self {
        Self {
            relations: Relations::Single {
                table: declaration.table(),
                alias: declaration.source_alias(),
            },
            predicate: declaration.predicate(),
            parameters: declaration.parameters(),
            projections: declaration.projections(),
            selection: declaration.selection(),
            group_by: declaration.group_by(),
            having: declaration.having(),
            order_by: declaration.order_by(),
        }
    }
}

impl<'a> From<&'a NativeRelationalSelectDeclaration> for SelectView<'a> {
    fn from(declaration: &'a NativeRelationalSelectDeclaration) -> Self {
        Self {
            relations: Relations::Forest {
                sources: declaration.sources(),
                nodes: declaration.nodes(),
            },
            predicate: declaration.predicate(),
            parameters: declaration.parameters(),
            projections: declaration.projections(),
            selection: declaration.selection(),
            group_by: declaration.group_by(),
            having: declaration.having(),
            order_by: declaration.order_by(),
        }
    }
}

impl<'a> SelectView<'a> {
    pub const fn predicate(self) -> SelectQueryPredicate {
        self.predicate
    }

    pub const fn parameters(self) -> &'a [NativeSelectQueryParameter] {
        self.parameters
    }

    pub const fn projections(self) -> &'a [NativeSelectQueryProjection] {
        self.projections
    }

    pub const fn selection(self) -> Option<&'a str> {
        self.selection
    }

    pub const fn group_by(self) -> &'a [String] {
        self.group_by
    }

    pub const fn having(self) -> Option<&'a str> {
        self.having
    }

    pub const fn order_by(self) -> &'a [NativeSelectQuerySort] {
        self.order_by
    }

    pub fn relation_count(self) -> Option<usize> {
        match self.relations {
            Relations::Single { .. } => Some(1),
            // Capture proves one Source node per occurrence, so the native
            // Table plus Join role count is exactly the node count.
            Relations::Forest { nodes, .. } => Some(nodes.len()),
        }
    }

    pub fn fragment_count(self) -> Option<usize> {
        let boundaries = [
            QueryAttribute::Start,
            QueryAttribute::Type,
            QueryAttribute::Flags,
            QueryAttribute::End,
        ]
        .len();
        let base = self.relation_count()?.checked_add(boundaries)?;
        let count = [
            self.parameters.len(),
            self.projections.len(),
            self.group_by.len(),
            self.order_by.len(),
            usize::from(self.selection.is_some()),
            usize::from(self.having.is_some()),
        ]
        .into_iter()
        .try_fold(base, usize::checked_add)?;
        u32::try_from(count).ok()?;
        Some(count)
    }
}
