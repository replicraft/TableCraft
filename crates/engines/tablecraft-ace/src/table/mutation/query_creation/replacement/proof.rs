//! Fresh target/source census, decoded role proof and complete literal complement.
use super::super::memo::proof::MemoProof;
use super::super::{append, local_source, proof::verify_record, source};
use super::{
    binding,
    body::Body,
    relational::{self, Proposal},
};
use crate::{
    NativeImage, QueryCreationError, SelectQueryReplacementDefinition,
    format::{
        data_append::Page,
        layout::RECORD_COUNT_OFFSET,
        page::PAGE_BYTES,
        row::{ROW_COUNT_OFFSET, SLOT_BYTES, slot_offset},
    },
    header::check,
    queries::creation::kind::QueryFamily,
    queries::creation::source_identity::QuerySourceIdentity,
};
use tablecraft_core::limits::{Resource, ResourceBudget};

const FREE_BYTES_OFFSET: usize = size_of::<u16>();

pub(super) fn verify(
    before: &NativeImage,
    after: &NativeImage,
    definition: &SelectQueryReplacementDefinition,
    submitted: &QuerySourceIdentity,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    verify_body(
        before,
        after,
        Body::Select(definition.declaration()),
        Some(submitted),
        Profile::Select,
        budget,
        cancelled,
    )
}

pub(super) fn verify_definition(
    before: &NativeImage,
    after: &NativeImage,
    body: Body<'_>,
    submitted: &QuerySourceIdentity,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    verify_body(
        before,
        after,
        body,
        Some(submitted),
        Profile::Definition,
        budget,
        cancelled,
    )
}

#[derive(Clone, Copy)]
enum Profile {
    Select,
    Definition,
    Complete,
    Preserved,
    Recoverable,
    Relational,
}

impl Profile {
    fn storage(
        self,
        image: &NativeImage,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<source::CheckedStorage, QueryCreationError> {
        match self {
            Self::Select => source::capture_after(image, budget, cancelled),
            Self::Definition => {
                source::capture_after_for_family(image, QueryFamily::Update, budget, cancelled)
            }
            Self::Complete => {
                source::capture_after_for_family(image, QueryFamily::Delete, budget, cancelled)
            }
            Self::Preserved => source::capture_preserved(image, budget, cancelled),
            Self::Recoverable | Self::Relational => {
                source::capture_normal_definitions(image, budget, cancelled)
            }
        }
    }

    fn target(
        self,
        image: &NativeImage,
        storage: &source::CheckedStorage,
        name: &str,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<binding::Target, QueryCreationError> {
        match self {
            Self::Select => binding::capture(image, storage, name, budget, cancelled),
            Self::Definition => {
                binding::capture_definition(image, storage, name, budget, cancelled)
            }
            Self::Relational => {
                binding::capture_relational(image, storage, name, budget, cancelled)
            }
            Self::Complete | Self::Preserved | Self::Recoverable => {
                binding::capture_complete(image, storage, name, budget, cancelled)
            }
        }
    }
}

fn verify_body(
    before: &NativeImage,
    after: &NativeImage,
    body: Body<'_>,
    submitted: Option<&QuerySourceIdentity>,
    profile: Profile,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    verify_requested(
        before,
        after,
        body,
        profile,
        |image, budget, cancelled| {
            let observed = body.capture_source(image, budget, cancelled)?;
            match (submitted, observed.as_ref()) {
                (Some(submitted), Some(observed)) => {
                    local_source::equal(submitted, observed, budget, cancelled)
                }
                (None, None) => Ok(()),
                _ => Err(QueryCreationError::Preservation),
            }
        },
        budget,
        cancelled,
    )
}

fn verify_requested<'a>(
    before: &NativeImage,
    after: &NativeImage,
    body: impl Requested<'a>,
    profile: Profile,
    mut verify_source: impl FnMut(
        &NativeImage,
        &mut ResourceBudget,
        &dyn Fn() -> bool,
    ) -> Result<(), QueryCreationError>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    let old = profile.storage(before, budget, cancelled)?;
    let new = profile.storage(after, budget, cancelled)?;
    let original = profile.target(before, &old, body.name(), budget, cancelled)?;
    let final_target = profile.target(after, &new, body.name(), budget, cancelled)?;
    let mut memo = MemoProof::new(before, after, &old.queries);
    if old.cohort != new.cohort
        || old.parent != new.parent
        || old.catalog_page != new.catalog_page
        || old.query_page != new.query_page
        || old.catalog.definition_page() != new.catalog.definition_page()
        || old.queries.definition_page() != new.queries.definition_page()
        || old.catalog.declared_rows() != new.catalog.declared_rows()
        || original.native_id != final_target.native_id
        || original.catalog_slot != final_target.catalog_slot
        || final_target.family != body.family()
        || final_target.fragments != body.fragment_count()?
    {
        return Err(QueryCreationError::Preservation);
    }
    for image in [before, after] {
        verify_source(image, budget, cancelled)?;
    }
    let old_page = append::page(before.as_bytes(), old.query_page)?;
    let new_page = append::page(after.as_bytes(), new.query_page)?;
    let old_frame = Page::capture(old_page, old.queries.definition_page(), budget, cancelled)?;
    let new_frame = Page::capture(new_page, new.queries.definition_page(), budget, cancelled)?;
    let count = old_frame
        .count
        .checked_sub(original.fragments)
        .and_then(|count| count.checked_add(final_target.fragments))
        .ok_or(QueryCreationError::Preservation)?;
    if new_frame.count != count || usize::try_from(new.queries.declared_rows()).ok() != Some(count)
    {
        return Err(QueryCreationError::Preservation);
    }
    let mut cursor = 0;
    let mut removed = 0;
    for range in &old_frame.records {
        check(budget, cancelled)?;
        let record = &old_page[range.start..range.end];
        if binding::object_id(&old.queries, record)? == original.native_id {
            if removed == 0 {
                for ordinal in 0..final_target.fragments {
                    check(budget, cancelled)?;
                    let fresh = new_frame
                        .records
                        .get(cursor)
                        .ok_or(QueryCreationError::Preservation)?;
                    verify_record(
                        after,
                        &new.queries,
                        &new_page[fresh.start..fresh.end],
                        body.expected_at(original.native_id, ordinal, budget, cancelled)?,
                        Some(&mut memo),
                        budget,
                        cancelled,
                    )?;
                    cursor += 1;
                }
            }
            removed += 1;
        } else {
            let fresh = new_frame
                .records
                .get(cursor)
                .ok_or(QueryCreationError::Preservation)?;
            budget.charge(Resource::Steps, record.len() as u64)?;
            if &new_page[fresh.start..fresh.end] != record {
                return Err(QueryCreationError::Preservation);
            }
            cursor += 1;
        }
    }
    if removed != original.fragments || cursor != count {
        return Err(QueryCreationError::Preservation);
    }
    // The independent framing parser checks count/free/directory boundaries.
    // Outside live output records, the recipe clears only abandoned directory
    // words/payload bytes and preserves the old free-area complement.
    let old_directory = slot_offset(old_frame.count);
    let new_directory = slot_offset(new_frame.count);
    let affected_directory = old_directory.max(new_directory);
    let affected_payload = old_frame.start.min(new_frame.start);
    for offset in 0..PAGE_BYTES {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        if (FREE_BYTES_OFFSET..FREE_BYTES_OFFSET + SLOT_BYTES).contains(&offset)
            || (ROW_COUNT_OFFSET..ROW_COUNT_OFFSET + SLOT_BYTES).contains(&offset)
            || (slot_offset(0)..new_directory).contains(&offset)
            || offset >= new_frame.start
        {
            continue;
        }
        let cleared =
            (slot_offset(0)..affected_directory).contains(&offset) || offset >= affected_payload;
        let expected = if cleared { 0 } else { old_page[offset] };
        if new_page[offset] != expected {
            return Err(QueryCreationError::Preservation);
        }
    }

    memo.finish(budget, cancelled)?;
    let old_catalog = append::page(before.as_bytes(), old.catalog_page)?;
    let catalog_frame = Page::capture(
        old_catalog,
        old.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let target_row = catalog_frame
        .records
        .get(original.catalog_slot)
        .ok_or(QueryCreationError::Preservation)?;
    let (date, mask, bit) = binding::update_span(
        &old.catalog,
        &old_catalog[target_row.start..target_row.end],
        budget,
    )?;
    let flags = if matches!(
        profile,
        Profile::Definition
            | Profile::Complete
            | Profile::Preserved
            | Profile::Recoverable
            | Profile::Relational
    ) {
        let span = binding::flags_span(
            &old.catalog,
            &old_catalog[target_row.start..target_row.end],
            budget,
        )?;
        let base = old.catalog_page as usize * PAGE_BYTES + target_row.start;
        Some(base + span.start..base + span.end)
    } else {
        None
    };
    let flags_bytes = u32::from(body.family().catalog_flags()).to_le_bytes();
    let date_start = old.catalog_page as usize * PAGE_BYTES + target_row.start + date.start;
    let date_end = old.catalog_page as usize * PAGE_BYTES + target_row.start + date.end;
    let mask = old.catalog_page as usize * PAGE_BYTES + target_row.start + mask;
    let query_start = old.query_page as usize * PAGE_BYTES;
    let query_end = query_start + PAGE_BYTES;
    let count_start = old.queries.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    let count_end = count_start + size_of::<u32>();
    let date_bytes = body.captured_update().to_bits().to_le_bytes();
    let count_bytes = u32::try_from(count)
        .map_err(|_| QueryCreationError::Preservation)?
        .to_le_bytes();
    for (offset, (&original, &actual)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate()
    {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        if (query_start..query_end).contains(&offset) {
            continue;
        }
        let expected = if (date_start..date_end).contains(&offset) {
            date_bytes[offset - date_start]
        } else if offset == mask {
            original | bit
        } else if let Some(span) = flags.as_ref().filter(|span| span.contains(&offset)) {
            flags_bytes[offset - span.start]
        } else if (count_start..count_end).contains(&offset) {
            count_bytes[offset - count_start]
        } else {
            original
        };
        if actual != expected && !memo.allows(offset, budget, cancelled)? {
            return Err(QueryCreationError::Preservation);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod definition_tests;

pub(super) fn verify_complete(
    before: &NativeImage,
    after: &NativeImage,
    body: Body<'_>,
    submitted: Option<&QuerySourceIdentity>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    verify_body(
        before,
        after,
        body,
        submitted,
        Profile::Complete,
        budget,
        cancelled,
    )
}

#[cfg(test)]
mod body_tests;

pub(super) fn verify_preserved(
    before: &NativeImage,
    after: &NativeImage,
    body: Body<'_>,
    submitted: Option<&QuerySourceIdentity>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    verify_body(
        before,
        after,
        body,
        submitted,
        Profile::Preserved,
        budget,
        cancelled,
    )
}

#[cfg(test)]
mod preservation_tests;

pub(super) fn verify_recoverable(
    before: &NativeImage,
    after: &NativeImage,
    body: Body<'_>,
    submitted: Option<&QuerySourceIdentity>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    verify_body(
        before,
        after,
        body,
        submitted,
        Profile::Recoverable,
        budget,
        cancelled,
    )
}

trait Requested<'a>: Copy {
    fn name(self) -> &'a str;
    fn captured_update(self) -> tablecraft_core::values::LegacyDateTime;
    fn family(self) -> QueryFamily;
    fn fragment_count(self) -> Result<usize, QueryCreationError>;
    fn expected_at(
        self,
        native_id: i32,
        position: usize,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<super::super::proof::Expected<'a>, QueryCreationError>;
}

impl<'a> Requested<'a> for Body<'a> {
    fn name(self) -> &'a str {
        Body::name(self)
    }

    fn captured_update(self) -> tablecraft_core::values::LegacyDateTime {
        Body::captured_update(self)
    }

    fn family(self) -> QueryFamily {
        Body::family(self)
    }

    fn fragment_count(self) -> Result<usize, QueryCreationError> {
        Body::fragment_count(self)
    }

    fn expected_at(
        self,
        native_id: i32,
        position: usize,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<super::super::proof::Expected<'a>, QueryCreationError> {
        Body::expected_at(self, native_id, position, budget, cancelled)
    }
}

impl<'a> Requested<'a> for Proposal<'a> {
    fn name(self) -> &'a str {
        Proposal::name(self)
    }

    fn captured_update(self) -> tablecraft_core::values::LegacyDateTime {
        Proposal::captured_update(self)
    }

    fn family(self) -> QueryFamily {
        Proposal::family(self)
    }

    fn fragment_count(self) -> Result<usize, QueryCreationError> {
        Proposal::fragment_count(self)
    }

    fn expected_at(
        self,
        native_id: i32,
        position: usize,
        budget: &mut ResourceBudget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<super::super::proof::Expected<'a>, QueryCreationError> {
        match self {
            Proposal::Ordinary(value) => value.expected_at(native_id, position, budget, cancelled),
            Proposal::RelationalSelect(value) => super::super::select::proof::expected_at(
                value, native_id, position, budget, cancelled,
            ),
        }
    }
}

pub(super) fn verify_relational(
    before: &NativeImage,
    after: &NativeImage,
    body: Proposal<'_>,
    submitted: &crate::queries::replacement::relational::source::SourceFacts,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    verify_requested(
        before,
        after,
        body,
        Profile::Relational,
        |image, budget, cancelled| {
            let observed = body.capture_source(image, budget, cancelled)?;
            relational::equal_sources(submitted, &observed, budget, cancelled)
        },
        budget,
        cancelled,
    )
}
