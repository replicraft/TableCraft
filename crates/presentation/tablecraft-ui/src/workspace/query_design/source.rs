//! Inert source selection and revision-bound metadata availability.
use crate::workspace::{Database, SavedQueryTarget, objects::memory::Counter};
use std::sync::{Arc, atomic::AtomicUsize};
use tablecraft_builders::query::DesignTableMetadata;

const SOURCE_CONTROL_BYTES: usize =
    size_of::<(AtomicUsize, AtomicUsize)>() + align_of::<QueryDesignSource>();

/// An inventoried metadata source, never a table-write or execution capability.
#[derive(Debug, PartialEq, Eq)]
pub enum QueryDesignSource {
    /// An actual local table name in the current document.
    TableName(String),
    /// Exact saved object identity, spelling and document revision.
    SavedQuery(SavedQueryTarget),
}

impl QueryDesignSource {
    /// Logical source spelling retained by the query graph.
    pub fn name(&self) -> &str {
        match self {
            Self::TableName(name) => name,
            Self::SavedQuery(target) => &target.name,
        }
    }

    pub(super) fn current(&self, database: &Database) -> bool {
        match self {
            Self::TableName(name) => database
                .tables
                .iter()
                .any(|table| table.local && !table.system && table.name == *name),
            Self::SavedQuery(target) => {
                target.document_revision == database.document_revision
                    && database.queries.iter().any(|query| {
                        !query.system
                            && query.object_id == target.object_id
                            && query.name == target.name
                    })
            }
        }
    }

    fn count(&self, count: &mut Counter) {
        count.add(size_of::<Self>() + SOURCE_CONTROL_BYTES);
        match self {
            Self::TableName(name) => count.string(name),
            Self::SavedQuery(target) => count.string(&target.name),
        }
    }
}

/// Static metadata result observed by the actual Runtime service.
pub enum QueryDesignSourceAvailability {
    /// Complete ordered output names/types; no records establish them.
    Available(DesignTableMetadata),
    /// Unsupported for this exact source snapshot; no source was added.
    Unavailable(QueryDesignSourceUnavailable),
}

/// Known metadata restrictions, distinct from operational failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryDesignSourceUnavailable {
    /// The source cannot provide the required static read metadata.
    Unsupported,
    /// Direct or transitive query parameters are required.
    Parameters,
    /// The output needs execution-phase schema discovery.
    NeedsSchemaDiscovery,
}

impl QueryDesignSourceUnavailable {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Unsupported => "qbe-source-unsupported",
            Self::Parameters => "qbe-source-parameters",
            Self::NeedsSchemaDiscovery => "qbe-source-needs-schema",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Filter {
    #[default]
    Tables,
    Queries,
    Both,
}

impl Filter {
    pub(super) fn tables(self) -> bool {
        matches!(self, Self::Tables | Self::Both)
    }

    pub(super) fn queries(self) -> bool {
        matches!(self, Self::Queries | Self::Both)
    }

    pub(super) fn contains(self, source: &QueryDesignSource) -> bool {
        match source {
            QueryDesignSource::TableName(_) => self.tables(),
            QueryDesignSource::SavedQuery(_) => self.queries(),
        }
    }
}

pub(super) struct Unavailable {
    pub document_revision: u64,
    pub source: Arc<QueryDesignSource>,
    pub reason: QueryDesignSourceUnavailable,
}

#[derive(Default)]
pub(super) struct Picker {
    pub filter: Filter,
    pub selected: Option<Arc<QueryDesignSource>>,
    pub unavailable: Vec<Unavailable>,
}

impl Picker {
    pub(super) fn reason(
        &self,
        source: &QueryDesignSource,
        revision: u64,
    ) -> Option<QueryDesignSourceUnavailable> {
        self.unavailable
            .iter()
            .find(|entry| entry.document_revision == revision && entry.source.as_ref() == source)
            .map(|entry| entry.reason)
    }

    pub(super) fn retains(&self, source: &Arc<QueryDesignSource>) -> bool {
        self.selected
            .as_ref()
            .is_some_and(|selected| Arc::ptr_eq(selected, source))
            || self
                .unavailable
                .iter()
                .any(|entry| Arc::ptr_eq(&entry.source, source))
    }

    pub(super) fn count(&self, count: &mut Counter) {
        count.vector(&self.unavailable);
        if let Some(selected) = &self.selected {
            selected.count(count);
        }
        for (index, entry) in self.unavailable.iter().enumerate() {
            if self
                .selected
                .as_ref()
                .is_some_and(|selected| Arc::ptr_eq(selected, &entry.source))
                || self.unavailable[..index]
                    .iter()
                    .any(|previous| Arc::ptr_eq(&previous.source, &entry.source))
            {
                continue;
            }
            entry.source.count(count);
        }
    }
}

pub(super) fn count_pending(source: &Arc<QueryDesignSource>, picker: &Picker, count: &mut Counter) {
    if !picker.retains(source) {
        source.count(count);
    }
}
