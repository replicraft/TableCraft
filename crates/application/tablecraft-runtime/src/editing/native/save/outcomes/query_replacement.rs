//! TCQR retains nested native resource and cancellation diagnostics.
use super::{SaveFailureKind, inspection_failure, intent_failure, qualification_failure};
use tablecraft_ace::{
    QueryBodyReplacementIntentError, QueryDefinitionReplacementIntentError,
    QueryRelationalReplacementIntentError, SelectQueryReplacementIntentError,
};
#[cfg(feature = "ace16-create")]
use tablecraft_ace::{QueryDefinitionReplacementError, QueryReplacementError};

pub(super) fn intent(error: &SelectQueryReplacementIntentError) -> Option<SaveFailureKind> {
    match error {
        SelectQueryReplacementIntentError::Inspect(error) => inspection_failure(error),
        SelectQueryReplacementIntentError::Binding(error) => intent_failure(error),
        SelectQueryReplacementIntentError::Proof(error) => qualification_failure(error),
        #[cfg(feature = "ace16-create")]
        SelectQueryReplacementIntentError::Native(error) => native(error),
        _ => None,
    }
}

#[cfg(feature = "ace16-create")]
pub(super) fn native(error: &QueryReplacementError) -> Option<SaveFailureKind> {
    match error {
        QueryReplacementError::Inspect(error) => inspection_failure(error),
        _ => None,
    }
}

pub(super) fn definition_intent(
    error: &QueryDefinitionReplacementIntentError,
) -> Option<SaveFailureKind> {
    match error {
        QueryDefinitionReplacementIntentError::Inspect(error) => inspection_failure(error),
        QueryDefinitionReplacementIntentError::Binding(error) => intent_failure(error),
        QueryDefinitionReplacementIntentError::Proof(error) => qualification_failure(error),
        #[cfg(feature = "ace16-create")]
        QueryDefinitionReplacementIntentError::Native(
            QueryDefinitionReplacementError::Inspect(error),
        ) => inspection_failure(error),
        _ => None,
    }
}

pub(super) fn body_intent(error: &QueryBodyReplacementIntentError) -> Option<SaveFailureKind> {
    match error {
        QueryBodyReplacementIntentError::Inspect(error) => inspection_failure(error),
        QueryBodyReplacementIntentError::Binding(error) => intent_failure(error),
        QueryBodyReplacementIntentError::Proof(error) => qualification_failure(error),
        #[cfg(feature = "ace16-create")]
        QueryBodyReplacementIntentError::Native(QueryDefinitionReplacementError::Inspect(
            error,
        )) => inspection_failure(error),
        _ => None,
    }
}

pub(super) fn relational_intent(
    error: &QueryRelationalReplacementIntentError,
) -> Option<SaveFailureKind> {
    match error {
        QueryRelationalReplacementIntentError::Inspect(error) => inspection_failure(error),
        QueryRelationalReplacementIntentError::Binding(error) => intent_failure(error),
        QueryRelationalReplacementIntentError::Proof(error) => qualification_failure(error),
        #[cfg(feature = "ace16-create")]
        QueryRelationalReplacementIntentError::Native(
            QueryDefinitionReplacementError::Inspect(error),
        ) => inspection_failure(error),
        _ => None,
    }
}
