use super::super::SavedQueryTarget;
use crate::workspace::{objects::memory::Counter, query::parameters::copy_text};

/// Actual stored definition class observed under the exact native target.
/// This inert metadata selects a service route, never execution authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedQueryBodyKind {
    Read,
    Update,
}

/// Host-reported eligibility observation, without an editing capability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SavedQuerySqlEligibility {
    QualifiedExpressionSelect,
    QualifiedSelect,
    #[default]
    Unavailable,
}

impl SavedQuerySqlEligibility {
    /// A host source observation permits authoring and review, never a native
    /// write by itself. The consuming Runtime review remains authoritative.
    pub(super) fn is_qualified(self) -> bool {
        matches!(
            self,
            Self::QualifiedExpressionSelect | Self::QualifiedSelect
        )
    }
}

/// Exact submitted presentation snapshot. A host must acquire native authority.
#[derive(Debug, PartialEq, Eq)]
pub struct SavedQuerySqlRequest {
    pub target: SavedQueryTarget,
    pub draft_revision: u64,
    pub original_sql: Option<String>,
    pub proposed_sql: String,
}

/// Failures never replace the draft's original or proposed SQL.
#[derive(Debug, PartialEq, Eq)]
pub enum SavedQuerySqlError {
    SourceChanged,
    MemoryLimit,
    Host(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    Inspection,
    CreatedEligibilityInspection,
    ActionRefreshInspection,
    Review,
    Reviewed(u64),
}

/// Created publication owns its authored text but has not observed whether
/// the separate ordinary expression editor admits this exact new source.
#[derive(PartialEq, Eq)]
pub(super) enum EligibilityObservation {
    Initial,
    CreatedUnobserved,
    CreatedObservedOriginal,
    CreatedObserved(Option<String>),
    Observed,
    ActionRefreshOriginal,
    ActionRefreshUnobserved,
    ActionRefreshObserved(Option<String>),
}

pub(super) struct Pending {
    pub(super) request_id: u64,
    pub(super) snapshot: SavedQuerySqlRequest,
    pub(super) phase: Phase,
}

pub(in crate::workspace) struct Draft {
    pub(super) target: SavedQueryTarget,
    pub(super) body_kind: Option<SavedQueryBodyKind>,
    pub(super) original: Option<String>,
    pub(super) proposed: String,
    pub(super) revision: u64,
    pub(super) eligibility: SavedQuerySqlEligibility,
    pub(super) eligibility_observation: EligibilityObservation,
    pub(super) pending: Option<Pending>,
    pub(super) error: Option<SavedQuerySqlError>,
}

impl SavedQuerySqlRequest {
    pub(super) fn retained_bytes(&self) -> Option<usize> {
        let mut count = Counter::new(size_of::<Self>());
        count.string(&self.target.name);
        count.optional(&self.original_sql);
        count.string(&self.proposed_sql);
        count.finish()
    }
}

impl Draft {
    pub(in crate::workspace) fn created(
        target: SavedQueryTarget,
        sql: &str,
        revision: u64,
        body_kind: SavedQueryBodyKind,
    ) -> Option<Self> {
        // NO_CLONE: The saved baseline and independently editable authored text
        // have different mutation lifetimes. Their bounded copies retain exact
        // source text; normal fresh inspection supplies actual eligibility.
        Some(Self {
            target,
            body_kind: Some(body_kind),
            original: Some(copy_text(sql)?),
            proposed: copy_text(sql)?,
            revision,
            eligibility: SavedQuerySqlEligibility::Unavailable,
            eligibility_observation: EligibilityObservation::CreatedUnobserved,
            pending: None,
            error: None,
        })
    }

    pub(super) fn new(target: SavedQueryTarget) -> Self {
        Self {
            target,
            body_kind: None,
            original: None,
            proposed: String::new(),
            revision: 0,
            eligibility: SavedQuerySqlEligibility::Unavailable,
            eligibility_observation: EligibilityObservation::Initial,
            pending: None,
            error: None,
        }
    }

    pub(in crate::workspace) fn is_update(&self) -> bool {
        self.body_kind == Some(SavedQueryBodyKind::Update)
    }

    pub(in crate::workspace) fn text_capacity(&self) -> usize {
        self.proposed.capacity()
    }

    pub(in crate::workspace) fn text(&self) -> &str {
        &self.proposed
    }

    pub(in crate::workspace) fn target(&self) -> &SavedQueryTarget {
        &self.target
    }

    pub(in crate::workspace) fn dirty(&self) -> bool {
        self.original
            .as_ref()
            .is_some_and(|original| *original != self.proposed)
    }

    pub(in crate::workspace) fn revision(&self) -> u64 {
        self.revision
    }

    pub(in crate::workspace) fn retained_bytes(&self) -> Option<usize> {
        let mut count = Counter::new(size_of::<Self>());
        count.string(&self.target.name);
        count.optional(&self.original);
        count.string(&self.proposed);
        if let EligibilityObservation::CreatedObserved(sql)
        | EligibilityObservation::ActionRefreshObserved(sql) = &self.eligibility_observation
        {
            count.optional(sql);
        }
        if let Some(pending) = &self.pending {
            count.add(pending.snapshot.retained_bytes()?);
        }
        if let Some(SavedQuerySqlError::Host(error)) = &self.error {
            count.string(error);
        }
        count.finish()
    }

    pub(super) fn snapshot(&self) -> Option<SavedQuerySqlRequest> {
        Some(SavedQuerySqlRequest {
            target: SavedQueryTarget {
                document_revision: self.target.document_revision,
                object_id: self.target.object_id,
                name: copy_text(&self.target.name)?,
            },
            draft_revision: self.revision,
            original_sql: match &self.original {
                Some(sql) => Some(copy_text(sql)?),
                None => None,
            },
            proposed_sql: copy_text(&self.proposed)?,
        })
    }

    pub(super) fn matches(&self, snapshot: &SavedQuerySqlRequest) -> bool {
        self.target == snapshot.target
            && self.revision == snapshot.draft_revision
            && self.original == snapshot.original_sql
            && self.proposed == snapshot.proposed_sql
    }

    pub(super) fn accepts(
        &self,
        request_id: u64,
        snapshot: &SavedQuerySqlRequest,
        phase: Phase,
    ) -> bool {
        self.matches(snapshot)
            && self.pending.as_ref().is_some_and(|pending| {
                pending.request_id == request_id
                    && pending.phase == phase
                    && pending.snapshot == *snapshot
            })
    }

    pub(in crate::workspace) fn replace_text(&mut self, text: String) -> bool {
        if self.proposed == text {
            return true;
        }
        let Some(revision) = self.revision.checked_add(1) else {
            return false;
        };
        self.proposed = text;
        self.revision = revision;
        self.pending = None;
        self.error = None;
        true
    }

    pub(super) fn saved_baseline_replaced(&mut self) {
        if matches!(
            self.eligibility_observation,
            EligibilityObservation::CreatedUnobserved
                | EligibilityObservation::CreatedObservedOriginal
                | EligibilityObservation::CreatedObserved(_)
                | EligibilityObservation::ActionRefreshOriginal
                | EligibilityObservation::ActionRefreshUnobserved
                | EligibilityObservation::ActionRefreshObserved(_)
        ) {
            // Actual native publication replaces the stored baseline. Old
            // canonical spelling is no longer an observation of that definition.
            self.eligibility_observation = EligibilityObservation::CreatedUnobserved;
            self.eligibility = SavedQuerySqlEligibility::Unavailable;
        }
    }

    pub(in crate::workspace) fn interrupt(&mut self) {
        self.pending = None;
    }
}
