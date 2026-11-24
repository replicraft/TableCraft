//! Exact legacy local-projection policy and independent shared append proof.
use super::super::SourcePolicy;
use super::binding;
use crate::{
    LocalSelectQueryCreationDefinition, NativeImage, QueryAttribute, QueryCreationError,
    queries::creation::source_identity::QuerySourceIdentity,
    table::mutation::query_creation::{
        local_source,
        proof::{self, Expected},
    },
};
use tablecraft_core::limits::ResourceBudget;

#[expect(
    clippy::too_many_arguments,
    reason = "Keep independent images, declaration, source identity and source policy explicit."
)]
pub(super) fn verify(
    before: &NativeImage,
    after: &NativeImage,
    native_id: i32,
    definition: &LocalSelectQueryCreationDefinition,
    selected: &QuerySourceIdentity,
    policy: SourcePolicy,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let before_binding = binding::capture(before, definition, budget, cancelled)?;
    let after_binding = binding::capture(after, definition, budget, cancelled)?;
    local_source::equal(selected, &before_binding, budget, cancelled)?;
    local_source::equal(&before_binding, &after_binding, budget, cancelled)?;
    let added = definition
        .projections()
        .len()
        .checked_add(5)
        .ok_or(QueryCreationError::Preservation)?;
    proof::append::verify(
        before,
        after,
        proof::append::QueryAppend {
            family: crate::queries::creation::kind::QueryFamily::Select,
            source_policy: policy,
            native_id,
            name: definition.name(),
            captured_at: definition.captured_at(),
            added,
        },
        |ordinal, _budget, _cancelled| {
            Ok(match ordinal {
                0 => Expected::SelectBoundary {
                    native_id,
                    attribute: QueryAttribute::Start,
                },
                1 => Expected::SelectBoundary {
                    native_id,
                    attribute: QueryAttribute::Type,
                },
                2 => Expected::SelectBoundary {
                    native_id,
                    attribute: QueryAttribute::Flags,
                },
                3 => Expected::LocalTable {
                    native_id,
                    table: definition.table(),
                    alias: definition.source_alias(),
                    ordinal: 1,
                },
                value if value == added - 1 => Expected::SelectBoundary {
                    native_id,
                    attribute: QueryAttribute::End,
                },
                value => {
                    let position = value
                        .checked_sub(4)
                        .ok_or(QueryCreationError::Preservation)?;
                    let field = definition
                        .projections()
                        .get(position)
                        .ok_or(QueryCreationError::Preservation)?;
                    let ordinal = u32::try_from(position)
                        .ok()
                        .and_then(|value| value.checked_add(1))
                        .ok_or(QueryCreationError::Preservation)?;
                    Expected::LocalColumn {
                        native_id,
                        field,
                        ordinal,
                    }
                }
            })
        },
        budget,
        cancelled,
    )
}
