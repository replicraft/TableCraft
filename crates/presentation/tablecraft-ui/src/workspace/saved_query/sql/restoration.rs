//! Source-neutral authored input for a same-document row-action refresh.
use super::SavedQuerySqlEligibility;
use super::draft::{Draft, EligibilityObservation};
use crate::workspace::query_creation::QueryCreationBodyKind;
use crate::workspace::{
    objects::memory::Counter,
    query::parameters::copy_text,
    saved_query::{SavedQueryState, SavedQueryTarget},
};

pub(in crate::workspace) struct Inputs {
    target: SavedQueryTarget,
    body_kind: Option<QueryCreationBodyKind>,
    original: Option<String>,
    proposed: String,
    revision: u64,
    observation: EligibilityObservation,
}

pub(in crate::workspace) enum CaptureError {
    Allocation,
}

impl Inputs {
    pub(in crate::workspace) fn capture_bytes(state: &SavedQueryState) -> Option<usize> {
        let Some(draft) = &state.sql else {
            return Some(0);
        };
        if draft.original.is_none() && draft.proposed.is_empty() {
            return Some(0);
        }
        // copy_text reserves the payload length, not the mutable source's
        // spare capacity. Charge those copies and real controls here; the
        // completed snapshot is checked against its actual capacities below.
        let mut count = Counter::new(size_of::<Self>());
        count.text(&draft.target.name);
        if let Some(original) = &draft.original {
            count.text(original);
        }
        count.text(&draft.proposed);
        if let EligibilityObservation::CreatedObserved(Some(text))
        | EligibilityObservation::ActionRefreshObserved(Some(text)) =
            &draft.eligibility_observation
        {
            count.text(text);
        }
        count.finish()
    }

    pub(in crate::workspace) fn capture(
        state: &SavedQueryState,
    ) -> Result<Option<Self>, CaptureError> {
        let Some(draft) = &state.sql else {
            return Ok(None);
        };
        // A never-observed empty draft contains no authored input or baseline.
        // Its fresh ordinary inspection must still initialize the saved editor.
        if draft.original.is_none() && draft.proposed.is_empty() {
            return Ok(None);
        }
        let copy_optional = |text: &Option<String>| {
            text.as_ref()
                .map(|text| copy_text(text).ok_or(CaptureError::Allocation))
                .transpose()
        };
        let observation = match &draft.eligibility_observation {
            EligibilityObservation::CreatedUnobserved
            | EligibilityObservation::ActionRefreshUnobserved => {
                EligibilityObservation::ActionRefreshUnobserved
            }
            EligibilityObservation::CreatedObserved(text)
            | EligibilityObservation::ActionRefreshObserved(text) => {
                EligibilityObservation::ActionRefreshObserved(copy_optional(text)?)
            }
            _ => EligibilityObservation::ActionRefreshOriginal,
        };
        // NO_CLONE: The completed actor can still refuse ACK while this independent
        // restoration input is admitted. Mutable live Strings cannot be borrowed
        // across the subsequent document reset, and changing all draft storage to
        // shared text would change its editing ownership. Copy only bounded input;
        // pending requests, eligibility and native capabilities never transfer.
        Ok(Some(Self {
            target: SavedQueryTarget {
                document_revision: draft.target.document_revision,
                object_id: draft.target.object_id,
                name: copy_text(&draft.target.name).ok_or(CaptureError::Allocation)?,
            },
            body_kind: draft.body_kind,
            original: copy_optional(&draft.original)?,
            proposed: copy_text(&draft.proposed).ok_or(CaptureError::Allocation)?,
            revision: draft.revision,
            observation,
        }))
    }

    pub(in crate::workspace) fn retained_bytes(&self) -> Option<usize> {
        let mut count = Counter::new(size_of::<Self>());
        count.string(&self.target.name);
        count.optional(&self.original);
        count.string(&self.proposed);
        if let EligibilityObservation::ActionRefreshObserved(text) = &self.observation {
            count.optional(text);
        }
        count.finish()
    }

    pub(in crate::workspace) fn restore(self, state: &mut SavedQueryState) -> bool {
        let Some(target) = &state.target else {
            return false;
        };
        if target.object_id != self.target.object_id || target.name != self.target.name {
            return false;
        }
        state.sql = Some(Draft {
            target: SavedQueryTarget {
                document_revision: target.document_revision,
                ..self.target
            },
            body_kind: self.body_kind,
            original: self.original,
            proposed: self.proposed,
            revision: self.revision,
            eligibility: SavedQuerySqlEligibility::Unavailable,
            eligibility_observation: self.observation,
            pending: None,
            error: None,
        });
        true
    }
}
