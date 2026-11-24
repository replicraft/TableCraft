//! Shared fresh append geometry and literal protected-byte proof.
use super::super::{SourcePolicy, memo::proof::MemoProof};
use super::{self as proof, Expected};
use crate::queries::creation::kind::QueryFamily;
use crate::{
    NativeImage, QueryCreationError,
    format::{layout::RECORD_COUNT_OFFSET, page::PAGE_BYTES},
    header::check,
    table::mutation::query_creation::source,
};
use tablecraft_core::{
    limits::{Resource, ResourceBudget},
    values::LegacyDateTime,
};

pub(in crate::table::mutation::query_creation) struct QueryAppend<'a> {
    pub family: QueryFamily,
    pub source_policy: SourcePolicy,
    pub native_id: i32,
    pub name: &'a str,
    pub captured_at: LegacyDateTime,
    pub added: usize,
}

pub(in crate::table::mutation::query_creation) fn verify<'a>(
    before: &NativeImage,
    after: &NativeImage,
    request: QueryAppend<'a>,
    mut expected: impl FnMut(
        usize,
        &mut ResourceBudget,
        &dyn Fn() -> bool,
    ) -> Result<Expected<'a>, QueryCreationError>,
    budget: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), QueryCreationError> {
    check(budget, cancelled)?;
    let native_id = request.native_id;
    let original = source::capture_for_policy(
        before,
        request.name,
        request.family,
        request.source_policy,
        budget,
        cancelled,
    )?;
    let fresh = source::capture_after_for_policy(
        after,
        request.family,
        request.source_policy,
        budget,
        cancelled,
    )?;
    let old = &original.storage;
    let mut memo = MemoProof::new(before, after, &old.queries);
    let added = request.added;
    let native_added = u32::try_from(added).map_err(|_| QueryCreationError::Preservation)?;
    if fresh.cohort != old.cohort
        || original.native_id != native_id
        || fresh.parent != old.parent
        || fresh.catalog_page != old.catalog_page
        || fresh.query_page != old.query_page
        || fresh.catalog.definition_page() != old.catalog.definition_page()
        || fresh.queries.definition_page() != old.queries.definition_page()
        || old.catalog.declared_rows().checked_add(1) != Some(fresh.catalog.declared_rows())
        || old.queries.declared_rows().checked_add(native_added)
            != Some(fresh.queries.declared_rows())
    {
        return Err(QueryCreationError::Preservation);
    }

    let old_catalog = proof::capture(
        before,
        old.catalog_page,
        old.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let new_catalog = proof::capture(
        after,
        fresh.catalog_page,
        fresh.catalog.definition_page(),
        budget,
        cancelled,
    )?;
    let old_queries = proof::capture(
        before,
        old.query_page,
        old.queries.definition_page(),
        budget,
        cancelled,
    )?;
    let new_queries = proof::capture(
        after,
        fresh.query_page,
        fresh.queries.definition_page(),
        budget,
        cancelled,
    )?;
    budget.charge(
        Resource::Steps,
        (old_catalog.count + old_queries.count) as u64 * 2,
    )?;
    if new_catalog.count != old_catalog.count + 1
        || new_queries.count != old_queries.count + added
        || new_catalog.records[..old_catalog.count] != old_catalog.records
        || new_queries.records[..old_queries.count] != old_queries.records
    {
        return Err(QueryCreationError::Preservation);
    }

    proof::verify_record(
        after,
        &fresh.catalog,
        proof::record(
            after,
            fresh.catalog_page,
            &new_catalog.records[old_catalog.count],
        )?,
        Expected::QueryCatalog {
            family: request.family,
            parent: old.parent,
            native_id,
            name: request.name,
            captured_at: request.captured_at,
        },
        None,
        budget,
        cancelled,
    )?;
    for ordinal in 0..added {
        check(budget, cancelled)?;
        let expected = expected(ordinal, budget, cancelled)?;
        proof::verify_record(
            after,
            &fresh.queries,
            proof::record(
                after,
                fresh.query_page,
                &new_queries.records[old_queries.count + ordinal],
            )?,
            expected,
            Some(&mut memo),
            budget,
            cancelled,
        )?;
    }

    let actual = crate::read_saved_query_definition(
        &mut after.reader(),
        after.catalog().catalog().scope(),
        request.name,
        budget,
        cancelled,
    )?;
    budget.charge(
        Resource::Steps,
        request
            .name
            .len()
            .max(actual.object().name().as_str().len()) as u64
            + 1,
    )?;
    if actual.object().name().as_str() != request.name
        || actual.origin().native_id() != native_id
        || actual.origin().type_code() != 5
        || actual.origin().flags() != u32::from(request.family.catalog_flags())
        || actual.origin().parent_id() != old.parent
        || actual.origin().page() != fresh.catalog_page
        || usize::from(actual.origin().slot()) != old_catalog.count
        || actual.rows().len() != added
    {
        return Err(QueryCreationError::Preservation);
    }

    memo.finish(budget, cancelled)?;
    let catalog_count = old.catalog.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    let query_count = old.queries.definition_page() as usize * PAGE_BYTES + RECORD_COUNT_OFFSET;
    for (at, (&left, &right)) in before.as_bytes().iter().zip(after.as_bytes()).enumerate() {
        check(budget, cancelled)?;
        budget.charge(Resource::Steps, 1)?;
        if left == right {
            continue;
        }
        let count = (catalog_count..catalog_count + size_of::<u32>()).contains(&at)
            || (query_count..query_count + size_of::<u32>()).contains(&at);
        let page = at / PAGE_BYTES;
        let offset = at % PAGE_BYTES;
        let append = page == old.catalog_page as usize
            && proof::append_scope(offset, &old_catalog, &new_catalog)
            || page == old.query_page as usize
                && proof::append_scope(offset, &old_queries, &new_queries);
        if !count && !append && !memo.allows(at, budget, cancelled)? {
            return Err(QueryCreationError::Preservation);
        }
    }
    check(budget, cancelled)?;
    Ok(())
}
