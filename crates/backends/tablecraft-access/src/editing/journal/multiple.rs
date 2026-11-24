//! Convert actual snapshot columns into one closed retained mixed fixed original.
use super::{
    Error, JournalRoute, NativeJournalEditor,
    fitted::exact_request,
    fixed::{check, matched_rows, vector},
};
use crate::editing::NativeEditError;
use tablecraft_ace::{
    FixedScalarUpdate, InspectError, NativeFittedIntentGroup, NativeFittedUpdates,
    NativeRetainedFixedKind, RecoverableEditError, RecoverableNativeEditPlan,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
use tablecraft_db::{ColumnUpdates, EditableTable, UpdateProfile};

impl NativeJournalEditor {
    pub(super) fn plan_retained_multi_columns(
        self,
        columns: &[ColumnUpdates<'_>],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<(RecoverableNativeEditPlan, usize), Error> {
        let _span = tracing::debug_span!("access.journal.retained_multi_column").entered();
        check(budget, cancelled)?;
        if self.route != JournalRoute::RetainedRows
            || self.profile != UpdateProfile::StoredScalar
            || columns.len() < 2
        {
            return Err(NativeEditError::Unsupported.into());
        }
        let mut total = 0_usize;
        for column in columns {
            check(budget, cancelled)?;
            total = total
                .checked_add(column.updates.len())
                .ok_or(InspectError::StructureLimit)
                .map_err(NativeEditError::from)?;
        }
        let mut positions = vector(columns.len(), budget)?;
        let mut groups = vector(columns.len(), budget)?;
        let mut rows = vector(total, budget)?;
        for column in columns {
            check(budget, cancelled)?;
            let position = self.fixed_position(column.column, budget, cancelled)?;
            budget
                .charge(Resource::Steps, positions.len() as u64)
                .map_err(InspectError::from)
                .map_err(NativeEditError::from)?;
            if positions.contains(&position) {
                return Err(NativeEditError::Unsupported.into());
            }
            positions.push(position);
            let target = &self.snapshot().columns()[position];
            let kind = NativeRetainedFixedKind::from_scalar_type(target.data_type())
                .ok_or(NativeEditError::Unsupported)?;
            let mut requests: Vec<FixedScalarUpdate> = vector(column.updates.len(), budget)?;
            for update in column.updates {
                check(budget, cancelled)?;
                let ordinal = self
                    .snapshot()
                    .ordinal(update.row())
                    .map_err(NativeEditError::from)?;
                let original = self
                    .snapshot()
                    .resolve(update.row())
                    .map_err(NativeEditError::from)?
                    .get(position)
                    .ok_or(NativeEditError::Unsupported)?;
                // The moved original group performs paid ordinal uniqueness once;
                // snapshot ordinal/expected-value validation remains local here.
                requests.push(FixedScalarUpdate::new(
                    ordinal,
                    exact_request(original, target.data_type(), self.route)?,
                    exact_request(update.value(), target.data_type(), self.route)?,
                ));
                rows.push(ordinal);
            }
            groups.push(
                NativeFittedIntentGroup::new_retained_multi_column(
                    target.name(),
                    kind,
                    NativeFittedUpdates::Fixed(requests),
                    budget,
                    cancelled,
                )
                .map_err(RecoverableEditError::from)?,
            );
        }
        let matched = matched_rows(rows, budget, cancelled)?;
        let plan = self
            .editor
            .plan_recoverable_retained_multi_column(groups, budget, cancelled)?;
        Ok((plan, matched))
    }
}
