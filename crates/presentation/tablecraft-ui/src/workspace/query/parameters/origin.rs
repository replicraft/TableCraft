//! Exact written owner shared by parameter acquisition and action review.
use crate::workspace::{ObjectKind, QueryDesignRequest, State};

pub(in crate::workspace) enum Origin {
    Scratch { revision: u64 },
    Design(QueryDesignRequest),
    SavedSql { revision: u64 },
}

impl Origin {
    pub(in crate::workspace) fn capture(state: &State) -> Option<Self> {
        if let Some(request) = state.query_design_parameter_origin() {
            return Some(Self::Design(request));
        }
        if let Some((_, revision)) = state.saved_query_sql_action_origin() {
            return Some(Self::SavedSql { revision });
        }
        if state.saved_query.active {
            return None;
        }
        Some(Self::Scratch {
            revision: state.query_sql_revision()?,
        })
    }

    pub(in crate::workspace) fn current(&self, state: &State, sql: &str) -> bool {
        match self {
            Self::Scratch { revision } => {
                !state.saved_query.active
                    && !state.query_design_visible()
                    && !state.query_design_results_visible()
                    && state.query_sql_witness_current(*revision, sql)
            }
            Self::Design(request) => {
                state.query_design_parameter_origin_current(request)
                    && state.query_design_sql() == Some(sql)
            }
            Self::SavedSql { revision } => {
                state
                    .saved_query_sql_action_origin()
                    .is_some_and(|(_, current)| current == *revision)
                    && state
                        .saved_query_sql()
                        .is_some_and(|(_, current, _, _)| current == sql)
            }
        }
    }

    pub(in crate::workspace) fn extra_name_bytes(&self) -> usize {
        match self {
            Self::Design(request) => match &request.tab.target.kind {
                ObjectKind::SavedQuery { name, .. } => name.capacity(),
                _ => 0,
            },
            Self::Scratch { .. } | Self::SavedSql { .. } => 0,
        }
    }

    pub(in crate::workspace) fn is_design(&self) -> bool {
        matches!(self, Self::Design(_))
    }

    pub(in crate::workspace) fn saved_revision(&self) -> Option<u64> {
        match self {
            Self::SavedSql { revision } => Some(*revision),
            _ => None,
        }
    }

    pub(in crate::workspace) fn owns_saved_input(&self) -> bool {
        matches!(self, Self::Design(_) | Self::SavedSql { .. })
    }
}
