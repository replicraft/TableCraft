//! The UPDATE original retains its actual resource category through Cause.
use super::super::resource_failure;
use crate::SaveFailureKind;
use tablecraft_access::editing::offline::Cause;
use tablecraft_ace::{InspectError, UpdateQueryCreationIntentError};
use tablecraft_core::limits::{LimitError, Resource};

#[test]
fn update_original_resource_failures_survive_transparent_layers() {
    for (inspection, expected) in [
        (InspectError::Cancelled, SaveFailureKind::Cancelled),
        (InspectError::Allocation, SaveFailureKind::Resource),
        (
            InspectError::Limit(LimitError {
                resource: Resource::Steps,
                remaining: 0,
            }),
            SaveFailureKind::Resource,
        ),
    ] {
        let error = UpdateQueryCreationIntentError::Inspect(inspection);
        assert_eq!(resource_failure(&error), Some(expected));
        let cause = Cause::UpdateQueryCreationIntent(error);
        assert_eq!(resource_failure(&cause), Some(expected));
    }
}
