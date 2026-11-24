//! One closed mixed original reconstructs through one atomic physical row plan.
use super::{RecoverableEditError, RecoverableNativeEditPlan};
use crate::{
    EditError, NativeFittedEditIntent, NativeFittedIntentGroup, NativeImage, NativeUpdateIntent,
    header::check,
};
use tablecraft_core::limits::ResourceBudget;

impl NativeImage {
    /// Bind two or more typed retained fields to one complete original image.
    /// Groups may have empty, singleton or varying original row memberships.
    /// Every descriptor and expected carrier is checked against the same source.
    ///
    /// # Errors
    /// Refuses unsupported fields/source/constraints/programs/indexes, conflicting
    /// original witnesses, malformed groups, preservation errors, cancellation,
    /// allocation or caller resource exhaustion before publishing any effect.
    pub fn plan_recoverable_retained_multi_column_updates(
        self,
        table: &str,
        groups: Vec<NativeFittedIntentGroup>,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<RecoverableNativeEditPlan, RecoverableEditError> {
        let _span = tracing::debug_span!("native.retained_multi_column.plan_recoverable").entered();
        let original = NativeFittedEditIntent::new_retained_multi_column(
            table,
            groups,
            self.as_bytes(),
            budget,
            cancelled,
        )?;
        let kinds = original.retained_multi_column_kinds(budget, cancelled)?;
        let borrowed = original.borrowed_groups(budget, cancelled)?;
        let plan =
            self.plan_retained_multi_column_updates(table, &borrowed, &kinds, budget, cancelled)?;
        if plan.before_bytes().len() != plan.after_bytes().len() {
            return Err(EditError::Preservation.into());
        }
        drop(borrowed);
        check(budget, cancelled).map_err(EditError::from)?;
        Ok(RecoverableNativeEditPlan {
            plan,
            intent: NativeUpdateIntent::from_retained_multi_column(original)?,
        })
    }
}
