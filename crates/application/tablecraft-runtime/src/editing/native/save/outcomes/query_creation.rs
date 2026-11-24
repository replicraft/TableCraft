//! TCQC preserves its typed failure owners through the new query-created axis.
use super::{SaveFailureKind, inspection_failure, intent_failure, qualification_failure};
#[cfg(feature = "ace16-create")]
use tablecraft_ace::QueryCreationError;
use tablecraft_ace::{
    DeleteQueryCreationIntentError, LocalSelectQueryCreationIntentError, QueryCreationIntentError,
    RelationalSelectQueryCreationIntentError, SelectQueryCreationIntentError,
    UpdateQueryCreationIntentError,
};

#[cfg(feature = "ace16-create")]
pub(super) fn native(error: &QueryCreationError) -> Option<SaveFailureKind> {
    match error {
        QueryCreationError::Inspect(error) => inspection_failure(error),
        _ => None,
    }
}

pub(super) fn intent(error: &QueryCreationIntentError) -> Option<SaveFailureKind> {
    match error {
        QueryCreationIntentError::Inspect(error) => inspection_failure(error),
        QueryCreationIntentError::Binding(error) => intent_failure(error),
        #[cfg(feature = "ace16-create")]
        QueryCreationIntentError::Native(error) => native(error),
        QueryCreationIntentError::Proof(error) => qualification_failure(error),
        _ => None,
    }
}

pub(super) fn local_intent(error: &LocalSelectQueryCreationIntentError) -> Option<SaveFailureKind> {
    match error {
        LocalSelectQueryCreationIntentError::Inspect(error) => inspection_failure(error),
        LocalSelectQueryCreationIntentError::Binding(error) => intent_failure(error),
        #[cfg(feature = "ace16-create")]
        LocalSelectQueryCreationIntentError::Native(error) => native(error),
        LocalSelectQueryCreationIntentError::Proof(error) => qualification_failure(error),
        _ => None,
    }
}

pub(super) fn select_intent(error: &SelectQueryCreationIntentError) -> Option<SaveFailureKind> {
    match error {
        SelectQueryCreationIntentError::Inspect(error) => inspection_failure(error),
        SelectQueryCreationIntentError::Binding(error) => intent_failure(error),
        #[cfg(feature = "ace16-create")]
        SelectQueryCreationIntentError::Native(error) => native(error),
        SelectQueryCreationIntentError::Proof(error) => qualification_failure(error),
        _ => None,
    }
}

pub(super) fn relational_intent(
    error: &RelationalSelectQueryCreationIntentError,
) -> Option<SaveFailureKind> {
    match error {
        RelationalSelectQueryCreationIntentError::Inspect(error) => inspection_failure(error),
        RelationalSelectQueryCreationIntentError::Binding(error) => intent_failure(error),
        #[cfg(feature = "ace16-create")]
        RelationalSelectQueryCreationIntentError::Native(error) => native(error),
        RelationalSelectQueryCreationIntentError::Proof(error) => qualification_failure(error),
        _ => None,
    }
}

pub(super) fn update_intent(error: &UpdateQueryCreationIntentError) -> Option<SaveFailureKind> {
    match error {
        UpdateQueryCreationIntentError::Inspect(error) => inspection_failure(error),
        UpdateQueryCreationIntentError::Binding(error) => intent_failure(error),
        #[cfg(feature = "ace16-create")]
        UpdateQueryCreationIntentError::Native(error) => native(error),
        UpdateQueryCreationIntentError::Proof(error) => qualification_failure(error),
        _ => None,
    }
}

pub(super) fn delete_intent(error: &DeleteQueryCreationIntentError) -> Option<SaveFailureKind> {
    match error {
        DeleteQueryCreationIntentError::Inspect(error) => inspection_failure(error),
        DeleteQueryCreationIntentError::Binding(error) => intent_failure(error),
        #[cfg(feature = "ace16-create")]
        DeleteQueryCreationIntentError::Native(error) => native(error),
        DeleteQueryCreationIntentError::Proof(error) => qualification_failure(error),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
