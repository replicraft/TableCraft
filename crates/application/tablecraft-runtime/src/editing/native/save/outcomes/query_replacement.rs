//! TCQR retains nested native resource and cancellation diagnostics.
use super::{SaveFailureKind, inspection_failure, intent_failure, qualification_failure};
#[cfg(feature = "ace16-create")]
use tablecraft_ace::QueryReplacementError;
use tablecraft_ace::{QueryDefinitionReplacementIntentError, SelectQueryReplacementIntentError};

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
        QueryDefinitionReplacementIntentError::Native(error) => match error {
            tablecraft_ace::QueryDefinitionReplacementError::Inspect(error) => {
                inspection_failure(error)
            }
            _ => None,
        },
        _ => None,
    }
}
