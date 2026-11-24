//! Atomic retained mixed fixed fields share original-row custody and placement.
mod binding;
mod proof;
mod records;
#[cfg(test)]
mod tests;

use super::{Family, fixed_records};
use crate::{
    EditError, FittedColumnUpdates, InspectError, NativeEditPlan, NativeImage,
    NativeRetainedFixedKind as Kind, WriteBlocker,
    format::{
        page::PAGE_BYTES,
        row::{OFFSET_MASK, RELOCATED_MASK},
    },
    header::check,
    table::mutation::record_placement::{
        audit,
        forward::Plan,
        owned::{Reservation, Reservations},
    },
};
use tablecraft_core::limits::{Resource, ResourceBudget};

fn family(kind: Kind) -> Family {
    match kind {
        Kind::Int32 => Family::Retained,
        Kind::Currency => Family::RetainedCurrency,
        Kind::Scalar(_) => Family::RetainedFixedScalars,
        Kind::Guid => Family::RetainedWideValues,
    }
}

impl NativeImage {
    pub(crate) fn plan_retained_multi_column_updates(
        self,
        table: &str,
        groups: &[FittedColumnUpdates<'_>],
        kinds: &[Kind],
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeEditPlan, EditError> {
        let _span = tracing::debug_span!("native.retained_multi_column.plan").entered();
        if groups.len() < 2 || groups.len() != kinds.len() {
            return Err(EditError::Unsupported(WriteBlocker::Column));
        }
        let source = Family::Retained.capture(&self, table, budget, cancelled)?;
        let bound = binding::capture(&self, &source, groups, kinds, budget, cancelled)?;
        let schema = source.facts().table.schema();
        let captured = Family::Retained.roots(&self, schema, &bound.rows, budget, cancelled)?;
        let mut records = vector(captured.selected.len(), budget)?;
        let mut changed_rows = 0_usize;
        for root in &captured.selected {
            check(budget, cancelled)?;
            if !matches!(root.word & !OFFSET_MASK, 0 | RELOCATED_MASK) {
                return Err(EditError::Unsupported(WriteBlocker::RowLayout));
            }
            let original = source
                .facts()
                .records
                .get(root.update.ordinal)
                .ok_or(EditError::Conflict)?;
            if original.offset != root.final_record.offset
                || original.data != root.final_record.data
            {
                return Err(EditError::Preservation);
            }
            let record = if root.update.changed {
                changed_rows = changed_rows
                    .checked_add(1)
                    .ok_or(InspectError::StructureLimit)?;
                Some(records::build(
                    schema,
                    &original.data,
                    &bound.assignments[root.update.assignments.start..root.update.assignments.end],
                    budget,
                    cancelled,
                )?)
            } else {
                None
            };
            records.push(record);
        }
        let space = Family::Retained.space(&self, schema, &captured.owned, budget, cancelled)?;
        let mut reservations =
            Reservations::capture(&self, &space, &captured.owned, budget, cancelled)?;
        let mut reserved: Vec<Option<Reservation>> = vector(records.len(), budget)?;
        for (root, record) in captured.selected.iter().zip(&records) {
            check(budget, cancelled)?;
            reserved.push(match record {
                Some(record) => {
                    Some(reservations.reserve(&self, root, record.len(), budget, cancelled)?)
                }
                None => None,
            });
        }
        let mut placement = Plan::new();
        for ((root, record), reservation) in captured.selected.iter().zip(&records).zip(&reserved) {
            check(budget, cancelled)?;
            if let (Some(record), Some(reservation)) = (record, reservation) {
                placement.apply_reserved(
                    &self,
                    root,
                    record,
                    &space,
                    reservation,
                    budget,
                    cancelled,
                )?;
            }
        }
        audit::pages(&placement, budget, cancelled)?;
        let mut after = fixed_records::copy(self.as_bytes(), budget, cancelled)?;
        for page in &placement.pages {
            check(budget, cancelled)?;
            let start = usize::try_from(page.number)
                .ok()
                .and_then(|number| number.checked_mul(PAGE_BYTES))
                .ok_or(EditError::Preservation)?;
            let end = start
                .checked_add(PAGE_BYTES)
                .ok_or(EditError::Preservation)?;
            let target = after.get_mut(start..end).ok_or(EditError::Preservation)?;
            if target != page.before.as_slice() || page.after.len() != PAGE_BYTES {
                return Err(EditError::Preservation);
            }
            budget
                .charge(Resource::Steps, PAGE_BYTES as u64)
                .map_err(InspectError::from)?;
            target.copy_from_slice(&page.after);
        }
        audit::final_pages(&placement, &after, budget, cancelled)?;
        space.audit(self.as_bytes(), &after, budget, cancelled)?;
        proof::prove(&self, table, groups, kinds, &after, budget, cancelled)?;
        drop(source);
        Ok(NativeEditPlan {
            before: self.bytes,
            after,
            changed_rows,
        })
    }
}

fn vector<T>(count: usize, budget: &mut ResourceBudget) -> Result<Vec<T>, EditError> {
    budget
        .charge_allocation(count as u64, size_of::<T>() as u64)
        .map_err(InspectError::from)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| InspectError::Allocation)?;
    Ok(result)
}
