//! One closed original-request reconstruction service, without journal or target I/O.
use super::{
    NativeIntentError, NativeRecoveryQualificationError, NativeUpdateBody, NativeUpdateIntent,
    NativeUpdateProfile,
};
use crate::{NativeEditPlan, NativeImage, format::page::PAGE_BYTES, header::check};
use tablecraft_core::limits::ResourceBudget;

pub(super) fn rebuild(
    image: NativeImage,
    intent: &NativeUpdateIntent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeEditPlan, NativeRecoveryQualificationError> {
    check(budget, cancelled)?;
    intent.verify_before(image.as_bytes(), budget, cancelled)?;
    rebuild_verified_binding(image, intent, budget, cancelled)
}

/// The caller verified this intent against the exact bytes used to capture
/// `image`, before allocation. Recovery retains that ordering without charging
/// the same digest traversal a second time.
pub(super) fn rebuild_verified_binding(
    image: NativeImage,
    intent: &NativeUpdateIntent,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeEditPlan, NativeRecoveryQualificationError> {
    // Validate the original's immutable data language before borrowed_groups
    // can erase descriptor metadata while constructing native request views.
    intent.require_fitted_original_profile()?;

    let plan = match (intent.profile(), intent.body()) {
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedMultiColumnRows, NativeUpdateBody::Fitted(original)) => {
            original.require_retained_multi_column()?;
            let kinds = original.retained_multi_column_kinds(budget, cancelled)?;
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_multi_column_updates(
                original.table(),
                &groups,
                &kinds,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (
            NativeUpdateProfile::Ace16RetainedFixedScalarColumnBatch,
            NativeUpdateBody::Fitted(original),
        ) => {
            let kind = original.require_retained_fixed_scalar_column_batch()?;
            let [group] = original.groups() else {
                return Err(NativeIntentError::InvalidRecord.into());
            };
            let actual = image.retained_fixed_scalar_column_kind(
                original.table(),
                group.column(),
                budget,
                cancelled,
            )?;
            if actual != kind {
                return Err(NativeIntentError::InvalidRecord.into());
            }
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_fixed_scalar_column_batch_updates(
                original.table(),
                &groups,
                kind,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (
            NativeUpdateProfile::Ace16RetainedCurrencyColumnBatch,
            NativeUpdateBody::Fitted(original),
        ) => {
            original.require_retained_currency_column_batch()?;
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_currency_column_batch_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedIndexedLongRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_indexed_long_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedLongColumnBatch, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_long_column_batch_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedEmptyRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_empty_row_updates(original.table(), &groups, budget, cancelled)?
        }

        #[cfg(feature = "ace16-create")]
        (
            NativeUpdateProfile::Ace16RetainedBooleanMaterialization,
            NativeUpdateBody::Fitted(original),
        ) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_boolean_materialization(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedWideValueRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_wide_value_row_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedFixedScalarRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_fixed_scalar_row_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedBooleanRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_boolean_row_updates(original.table(), &groups, budget, cancelled)?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedCurrencyRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_currency_row_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedOpaqueRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_opaque_row_updates(original.table(), &groups, budget, cancelled)?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16RetainedRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_retained_row_updates(original.table(), &groups, budget, cancelled)?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16CurrentRows, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_current_row_updates(original.table(), &groups, budget, cancelled)?
        }
        #[cfg(feature = "ace16-create")]
        (
            NativeUpdateProfile::Ace16HistoricalShortTextUpdates,
            NativeUpdateBody::Fitted(original),
        ) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_historical_short_text_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (
            NativeUpdateProfile::Ace16HistoricalForwardedNumberMaterialization,
            NativeUpdateBody::Fixed(original),
        ) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_historical_forwarded_number_materialization(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (
            NativeUpdateProfile::Ace16HistoricalMixedNumberMaterialization,
            NativeUpdateBody::Fixed(original),
        ) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_historical_mixed_number_materialization(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (
            NativeUpdateProfile::Ace16HistoricalNumberMaterialization,
            NativeUpdateBody::Fixed(original),
        ) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_historical_number_materialization(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        #[cfg(feature = "ace16-create")]
        (NativeUpdateProfile::Ace16HistoricalPresentFixed, NativeUpdateBody::Fixed(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_historical_present_fixed_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?
        }
        (NativeUpdateProfile::Jet4Int32, NativeUpdateBody::Int32(original)) => image
            .plan_int32_updates(
                original.table(),
                original.column(),
                original.updates(),
                budget,
                cancelled,
            )?,
        (NativeUpdateProfile::Ace16BeforeChangeInt32, NativeUpdateBody::Int32(original)) => image
            .plan_before_change_int32_updates(
            original.table(),
            original.column(),
            original.updates(),
            budget,
            cancelled,
        )?,
        (NativeUpdateProfile::Ace16BeforeChangeFixed, NativeUpdateBody::Fixed(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_before_change_fixed_updates(original.table(), &groups, budget, cancelled)?
        }
        (NativeUpdateProfile::Ace16OrdinaryFixed, NativeUpdateBody::Fixed(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_ordinary_fixed_updates(original.table(), &groups, budget, cancelled)?
        }
        (NativeUpdateProfile::Ace16OrdinaryIeeeFixed, NativeUpdateBody::Fixed(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_ordinary_ieee_updates(original.table(), &groups, budget, cancelled)?
        }
        (NativeUpdateProfile::Ace16OrdinaryScalarFixed, NativeUpdateBody::Fixed(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_ordinary_scalar_updates(original.table(), &groups, budget, cancelled)?
        }
        (NativeUpdateProfile::Ace16OrdinaryGuidFixed, NativeUpdateBody::Fixed(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_ordinary_guid_updates(original.table(), &groups, budget, cancelled)?
        }
        (NativeUpdateProfile::Ace16OrdinaryFitted, NativeUpdateBody::Fitted(original)) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            image.plan_ordinary_fitted_updates(original.table(), &groups, budget, cancelled)?
        }
        (
            NativeUpdateProfile::Ace16OrdinaryOwnedGrowth,
            NativeUpdateBody::OwnedGrowth(original),
        ) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            let plan = image.plan_ordinary_owned_growth_updates(
                original.table(),
                &groups,
                budget,
                cancelled,
            )?;
            if plan.before_bytes().len() != plan.after_bytes().len() {
                return Err(NativeIntentError::UnsupportedProfile.into());
            }
            plan
        }
        (
            NativeUpdateProfile::Ace16OrdinaryEofAllocation,
            NativeUpdateBody::EofAllocation(original),
        ) => {
            let groups = original.borrowed_groups(budget, cancelled)?;
            let plan =
                image.plan_ordinary_eof_updates(original.table(), &groups, budget, cancelled)?;
            if plan.before_bytes().len().checked_add(PAGE_BYTES) != Some(plan.after_bytes().len()) {
                return Err(NativeRecoveryQualificationError::ImageMismatch);
            }
            plan
        }
        _ => return Err(NativeIntentError::UnsupportedProfile.into()),
    };
    Ok(plan)
}
