//! Revision-bound inert saved-query inspection and explicitly requested execution.

use crate::query::context::Environment;
use crate::{
    Error, QueryRunOptions, Response,
    controls::{SCOPE, budget, check},
    display::Presentation,
    document::Document,
    query::{
        RunSettings,
        parameters::{self, ParameterInput},
    },
};
use std::cell::RefCell;
#[cfg(feature = "offline-edit")]
use tablecraft_access::SavedQueryInspection;
use tablecraft_access::{NativeSource, SavedRead};
use tablecraft_core::ids::ObjectId;
use tablecraft_sql::ParseLimits;

/// Body reconstructed by the actual inert saved-definition owner. This metadata
/// grants neither execution authority nor native mutation eligibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedQueryBodyKind {
    /// Retrieval definition under the existing saved-read metadata owner.
    Read,
    /// Inert UPDATE definition; execution requires an explicit consuming review.
    Update,
    /// Inert DELETE definition; execution requires an explicit consuming review.
    Delete,
}

impl SavedQueryBodyKind {
    #[cfg(feature = "offline-edit")]
    pub(crate) fn from_inspection(actual: &SavedQueryInspection) -> Self {
        match actual {
            SavedQueryInspection::Read(_) => Self::Read,
            SavedQueryInspection::Update(_) => Self::Update,
            SavedQueryInspection::Delete(_) => Self::Delete,
        }
    }
}

/// Native query identity belongs to one worker's retained document revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedQueryTarget {
    pub document_revision: u64,
    pub object_id: u128,
    pub name: String,
}

/// An inert catalog declaration; presence does not establish executable support.
pub struct SavedQuery {
    pub name: String,
    pub object_id: u128,
    pub system: bool,
}

impl Document {
    pub(super) fn inspect_saved_query(
        &mut self,
        target: &SavedQueryTarget,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        require_revision(self, target, cancelled)?;
        let mut source = NativeSource::new(&mut self.source, SCOPE, budget(), cancelled)?;
        let saved = source.read_saved_query(&target.name, ParseLimits::default())?;
        let mut output = Presentation::new(cancelled);
        require_object(&saved, target, &mut output)?;
        let parameters = parameters::specs(saved.query(), &mut output)?;
        let target = copy_target(target, &mut output)?;
        Ok(Response::SavedQuery { target, parameters })
    }

    pub(super) fn run_saved_query(
        &mut self,
        target: &SavedQueryTarget,
        inputs: &[ParameterInput],
        options: QueryRunOptions,
        environment: Environment<'_>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Response, Error> {
        require_revision(self, target, cancelled)?;
        let mut output = Presentation::with_budget(options.presentation().budget(), cancelled);
        parameters::validate_input_limits(inputs, &mut output)
            .map_err(crate::query::options::presentation_error)?;
        let issuer = self.query_result_issuer();
        let source = NativeSource::new_with_snapshot_limits(
            &mut self.source,
            SCOPE,
            options.native().budget(),
            cancelled,
            options.snapshot(),
        )
        .map_err(crate::query::options::native_error)?
        .with_collections();
        let comparison_pool = RefCell::new(options.comparison().budget());
        let (mut source, resolver) =
            source.with_deferred_database_collation_resolver(&comparison_pool)?;
        let saved = source.read_saved_query(&target.name, ParseLimits::default())?;
        require_object(&saved, target, &mut output)
            .map_err(crate::query::options::presentation_error)?;
        let bindings = parameters::bindings(saved.query(), inputs, &mut output)
            .map_err(crate::query::options::presentation_error)?;
        crate::query::execute(
            saved.query(),
            &mut source,
            &resolver,
            &bindings,
            RunSettings {
                options,
                title: &target.name,
                environment,
                cancelled,
                issuer,
            },
            output,
        )
    }
}

pub(crate) fn require_revision(
    document: &Document,
    target: &SavedQueryTarget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(cancelled)?;
    if document.revision != target.document_revision {
        return Err(Error::StaleSavedQuery);
    }
    Ok(())
}

pub(crate) fn require_object(
    saved: &SavedRead,
    target: &SavedQueryTarget,
    output: &mut Presentation<'_>,
) -> Result<(), Error> {
    let object = saved.definition().object();
    require_identity(object.id(), object.name().as_str(), target, output)
}

pub(crate) fn require_identity(
    object_id: ObjectId,
    canonical_name: &str,
    target: &SavedQueryTarget,
    output: &mut Presentation<'_>,
) -> Result<(), Error> {
    output.work(1 + canonical_name.len() as u64 + target.name.len() as u64)?;
    if object_id.as_u128() != target.object_id || canonical_name != target.name {
        return Err(Error::StaleSavedQuery);
    }
    Ok(())
}

pub(crate) fn copy_target(
    target: &SavedQueryTarget,
    output: &mut Presentation<'_>,
) -> Result<SavedQueryTarget, Error> {
    Ok(SavedQueryTarget {
        document_revision: target.document_revision,
        object_id: target.object_id,
        name: output.text(&target.name)?,
    })
}
