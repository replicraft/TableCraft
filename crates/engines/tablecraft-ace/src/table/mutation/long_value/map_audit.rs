//! Ordinary long-value source and staged-plan checks around the shared replay.
use super::admission::Prepared;
use crate::table::mutation::owned_lval::{
    maps::EofAllocation,
    placement::{ImageEnvelope, Plan},
    replay::Replay,
};
use crate::{EditError, InspectError, NativeImage, header::check};
use tablecraft_core::limits::{Resource, ResourceBudget};

pub(super) fn prove(
    image: &NativeImage,
    prepared: &Prepared,
    plan: &Plan,
    after: &NativeImage,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), EditError> {
    let schema = prepared.structural.schema();
    let number = schema.columns()[prepared.column].number();
    let references = prepared
        .storage
        .columns()
        .iter()
        .find(|column| column.column_number() == number)
        .and_then(|column| column.maps())
        .ok_or(EditError::Preservation)?;
    let mut replay = Replay::capture(
        image,
        schema,
        references,
        EofAllocation::RequireFree,
        ImageEnvelope::Standard,
        budget,
        cancelled,
    )?;
    for event in &plan.appended {
        replay.append(event, budget, cancelled)?;
    }
    replay.verify(after, budget, cancelled)?;
    if replay.expected_length() != plan.length
        || replay.attempts().len() != plan.attempts.len()
        || replay.edits().len() != plan.maps.edits.len()
    {
        return Err(EditError::Preservation);
    }
    for (expected, actual) in replay.attempts().iter().zip(&plan.attempts) {
        check(budget, cancelled)?;
        if expected.family != actual.family
            || expected.page != actual.page
            || expected.bytes != actual.bytes
            || expected.fitted != actual.fitted
        {
            return Err(EditError::Preservation);
        }
    }
    for expected in replay.edits() {
        check(budget, cancelled)?;
        budget
            .charge(Resource::Steps, plan.maps.edits.len() as u64)
            .map_err(InspectError::from)?;
        let actual = plan
            .maps
            .edits
            .iter()
            .find(|edit| edit.offset == expected.offset)
            .ok_or(EditError::Preservation)?;
        if actual.before != expected.before || actual.after != expected.after {
            return Err(EditError::Preservation);
        }
    }
    Ok(())
}
