//! Lease-free complete-SQL review over one actual immutable native image.
pub(in crate::editing) mod plan;
use crate::editing::query_syntax::{parsed, syntax_budget};
use crate::{
    Error, QuerySqlEditError, QuerySqlEligibility, QuerySqlReview, Response, SavedQueryTarget,
    controls::{SCOPE, action_review_budget, check},
    display::Presentation,
    document::Document,
    editing::{EditError, QueryExpressionReopen, ReviewedQuerySql, platform::ids::issue_id},
};
use plan::Plan;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
#[cfg(feature = "ace16-create")]
use tablecraft_access::{
    SavedQueryDefinitionReplacementError, SavedSelectQueryDeclarationError,
    SavedSelectQueryReplacementError, inspect_saved_query_definition_replacement_source,
    inspect_saved_select_query_replacement_source, prepare_saved_query_definition_replacement,
    prepare_saved_select_query_replacement,
};
use tablecraft_access::{
    SavedQuerySqlEditError, SavedReadError, is_saved_query_expression_edit,
    prepare_saved_query_sql_expression_edits,
};
use tablecraft_ace::{
    InspectError, NativeImage, QueryExpressionEditsError, QueryExpressionEditsIntentError,
};
#[cfg(feature = "ace16-create")]
use tablecraft_ace::{
    QueryDefinitionReplacementError, QueryDefinitionReplacementIntentError, QueryReplacementError,
    SelectQueryReplacementIntentError,
};
use tablecraft_core::limits::{Resource, ResourceBudget};
#[cfg(feature = "ace16-create")]
use tablecraft_core::values::Value;
use tablecraft_expressions::functions::dates::clock::Clock;
#[cfg(feature = "ace16-create")]
use tablecraft_expressions::functions::dates::clock::ClockFunction;
use tablecraft_model::ObjectKind;
use tablecraft_sql::{ParseLimits, query::Statement};

pub(in crate::editing) struct State {
    pub(in crate::editing) reopen: Arc<QueryExpressionReopen>,
    pub(in crate::editing) plan: Plan,
    pub(in crate::editing) valid: Arc<AtomicBool>,
}

fn preflight(
    document: &Document,
    target: &SavedQueryTarget,
    cancelled: &dyn Fn() -> bool,
) -> Result<(), Error> {
    check(cancelled)?;
    if target.document_revision != document.revision
        || !document.edits.valid.load(Ordering::Acquire)
    {
        return Err(Error::StaleSavedQuery);
    }
    // Reject a known read-only source before parsing untrusted editor text.
    // Retained-native capability is independent of the old standard envelope.
    #[cfg(feature = "ace16-create")]
    let writable = document.source.retained_native();
    #[cfg(not(feature = "ace16-create"))]
    let writable = document.source.editable_native();
    if !writable {
        return Err(EditError::ReadOnlySource.into());
    }
    Ok(())
}

fn capture(
    document: &Document,
    target: &SavedQueryTarget,
    expression: bool,
    work: &mut ResourceBudget,
    cancelled: &dyn Fn() -> bool,
) -> Result<NativeImage, Error> {
    preflight(document, target, cancelled)?;
    let image = if expression {
        if !document.source.editable_native() {
            return Err(EditError::ReadOnlySource.into());
        }
        // NO_CLONE: The native plan retains the immutable source independently
        // of Document; sharing its image owner avoids a full database copy.
        NativeImage::capture_shared(document.edits.image_source.clone(), SCOPE, work, cancelled)?
    } else {
        #[cfg(feature = "ace16-create")]
        {
            if !document.source.retained_native() {
                return Err(EditError::ReadOnlySource.into());
            }
            // NO_CLONE: TCQR retains the exact original while Document remains
            // live. This shares the immutable source instead of copying bytes.
            NativeImage::capture_shared_retained(
                document.edits.image_source.clone(),
                SCOPE,
                work,
                cancelled,
            )?
        }
        #[cfg(not(feature = "ace16-create"))]
        return Err(QuerySqlEditError::Unsupported.into());
    };
    let catalog = image.catalog().catalog();
    work.charge(
        Resource::Steps,
        catalog.objects().len() as u64 + target.name.len() as u64,
    )?;
    let object = catalog
        .lookup(&target.name, Some(ObjectKind::Query), None)
        .map_err(InspectError::from)?
        .ok_or(Error::StaleSavedQuery)?;
    if object.id().as_u128() != target.object_id || object.name().as_str() != target.name {
        return Err(Error::StaleSavedQuery);
    }
    Ok(image)
}

pub(in crate::editing) fn review(
    document: &mut Document,
    target: &SavedQueryTarget,
    original_sql: &str,
    proposed_sql: &str,
    clock: &dyn Clock,
    cancelled: &dyn Fn() -> bool,
) -> Result<Response, Error> {
    let _span = tracing::debug_span!("application.review_query_sql").entered();
    preflight(document, target, cancelled)?;
    let mut native = action_review_budget(document.edits.original.len())?;
    let mut syntax = syntax_budget();
    let original = parsed(original_sql, &mut syntax, cancelled)?;
    let proposed = parsed(proposed_sql, &mut syntax, cancelled)?;
    let expression = document.source.editable_native()
        && is_saved_query_expression_edit(
            &original,
            &proposed,
            ParseLimits::default(),
            &mut native,
            &mut syntax,
            cancelled,
        )
        .map_err(QuerySqlEditError::from)?;
    let image = capture(document, target, expression, &mut native, cancelled)?;
    let plan = if expression {
        Plan::Expression(
            prepare_saved_query_sql_expression_edits(
                image,
                &target.name,
                &original,
                &proposed,
                ParseLimits::default(),
                &mut native,
                &mut syntax,
                cancelled,
            )
            .map_err(QuerySqlEditError::from)?,
        )
    } else {
        #[cfg(feature = "ace16-create")]
        {
            // Eligibility is metadata only. This real review captures exactly
            // one DATE; persistence/recovery/reopening reuse the accepted value.
            check(cancelled)?;
            native.charge(Resource::Steps, 1)?;
            let Value::DateTime(captured_update) = ClockFunction::Now.apply(Some(clock))? else {
                return Err(Error::ParameterInput);
            };
            // Select the nominal protocol from the actual original and proposed
            // model families before construction; refusal never retries another writer.
            if matches!(original.query().statement, Statement::Read(_))
                && matches!(proposed.query().statement, Statement::Read(_))
            {
                Plan::Select(
                    prepare_saved_select_query_replacement(
                        image,
                        &target.name,
                        &original,
                        &proposed,
                        captured_update,
                        ParseLimits::default(),
                        &mut native,
                        &mut syntax,
                        cancelled,
                    )
                    .map_err(QuerySqlEditError::from)?,
                )
            } else {
                Plan::Definition(
                    prepare_saved_query_definition_replacement(
                        image,
                        &target.name,
                        &original,
                        &proposed,
                        captured_update,
                        ParseLimits::default(),
                        &mut native,
                        &mut syntax,
                        cancelled,
                    )
                    .map_err(QuerySqlEditError::from)?,
                )
            }
        }
        #[cfg(not(feature = "ace16-create"))]
        {
            let _ = clock;
            return Err(QuerySqlEditError::Unsupported.into());
        }
    };

    let expected = plan.expected(&mut native, cancelled)?;
    let mut output = Presentation::new(cancelled);
    let review = QuerySqlReview {
        id: issue_id()?,
        target: SavedQueryTarget {
            document_revision: target.document_revision,
            object_id: target.object_id,
            name: output.text(plan.name())?,
        },
        native_id: plan.native_id(),
        changed: plan.changed(&mut native, cancelled)?,
        original_sql: output.text(original_sql)?,
        proposed_sql: output.text(proposed_sql)?,
    };
    native.charge_allocation(document.edits.path.as_os_str().len() as u64, 1)?;
    native.charge_allocation(1, size_of::<QueryExpressionReopen>() as u64)?;
    native.charge_allocation(1, size_of::<State>() as u64)?;
    let reopen = Arc::new(QueryExpressionReopen {
        // NO_CLONE: The capability or reopen witness outlives this borrowed Document call and
        // owns its source path; the live Document keeps its own path.
        path: document.edits.path.clone(),
        expected,
        target: SavedQueryTarget {
            document_revision: target.document_revision,
            object_id: target.object_id,
            name: output.text(plan.name())?,
        },
        native_id: plan.native_id(),
        body_kind: plan.body_kind(),
    });
    let capability = ReviewedQuerySql {
        state: Box::new(State {
            reopen,
            plan,
            valid: Arc::clone(&document.edits.valid),
        }),
    };
    check(cancelled)?;
    Ok(Response::QuerySqlReviewed { review, capability })
}

pub(in crate::editing) fn eligibility(
    document: &Document,
    target: &SavedQueryTarget,
    sql: &str,
    cancelled: &dyn Fn() -> bool,
) -> Result<QuerySqlEligibility, Error> {
    check(cancelled)?;
    let mut native = action_review_budget(document.edits.original.len())?;
    let mut syntax = syntax_budget();
    let original = parsed(sql, &mut syntax, cancelled)?;
    if matches!(original.query().statement, Statement::Delete(_)) {
        return Ok(QuerySqlEligibility::Unavailable);
    }
    let expression = document.source.editable_native()
        && is_saved_query_expression_edit(
            &original,
            &original,
            ParseLimits::default(),
            &mut native,
            &mut syntax,
            cancelled,
        )
        .map_err(QuerySqlEditError::from)?;
    if expression && !document.source.editable_native() {
        return Ok(QuerySqlEligibility::Unavailable);
    }
    #[cfg(feature = "ace16-create")]
    if !expression && !document.source.retained_native() {
        return Ok(QuerySqlEligibility::Unavailable);
    }
    #[cfg(not(feature = "ace16-create"))]
    if !expression {
        return Ok(QuerySqlEligibility::Unavailable);
    }
    let image = capture(document, target, expression, &mut native, cancelled)?;
    #[cfg(feature = "ace16-create")]
    if !expression && matches!(original.query().statement, Statement::Update(_)) {
        return match inspect_saved_query_definition_replacement_source(
            &image,
            &target.name,
            original.query(),
            ParseLimits::default(),
            &mut native,
            &mut syntax,
            cancelled,
        ) {
            Ok(_) => Ok(QuerySqlEligibility::QualifiedDefinition),
            Err(error) if unsupported_definition(&error) => Ok(QuerySqlEligibility::Unavailable),
            Err(error) => Err(QuerySqlEditError::from(error).into()),
        };
    }
    #[cfg(feature = "ace16-create")]
    if !expression {
        return match inspect_saved_select_query_replacement_source(
            &image,
            &target.name,
            original.query(),
            ParseLimits::default(),
            &mut native,
            &mut syntax,
            cancelled,
        ) {
            Ok(_) => Ok(QuerySqlEligibility::QualifiedSelect),
            Err(error) if unsupported_select(&error) => Ok(QuerySqlEligibility::Unavailable),
            Err(error) => Err(QuerySqlEditError::from(error).into()),
        };
    }
    match prepare_saved_query_sql_expression_edits(
        image,
        &target.name,
        &original,
        &original,
        ParseLimits::default(),
        &mut native,
        &mut syntax,
        cancelled,
    ) {
        Ok(_) => Ok(QuerySqlEligibility::QualifiedExpressionSelect),
        Err(error) if unsupported(&error) => Ok(QuerySqlEligibility::Unavailable),
        Err(error) => Err(QuerySqlEditError::from(error).into()),
    }
}

fn unsupported(error: &SavedQuerySqlEditError) -> bool {
    matches!(
        error,
        SavedQuerySqlEditError::Unsupported
            | SavedQuerySqlEditError::Roundtrip
            | SavedQuerySqlEditError::Metadata(SavedReadError::Unsupported)
            | SavedQuerySqlEditError::Native(InspectError::Unsupported)
            | SavedQuerySqlEditError::Intent(QueryExpressionEditsIntentError::Expression(
                QueryExpressionEditsError::Source
                    | QueryExpressionEditsError::Definition
                    | QueryExpressionEditsError::Inspect(InspectError::Unsupported)
            ))
            | SavedQuerySqlEditError::Intent(QueryExpressionEditsIntentError::Inspect(
                InspectError::Unsupported
            ))
    )
}

#[cfg(feature = "ace16-create")]
fn unsupported_select(error: &SavedSelectQueryReplacementError) -> bool {
    matches!(
        error,
        SavedSelectQueryReplacementError::Declaration(
            SavedSelectQueryDeclarationError::Unsupported
                | SavedSelectQueryDeclarationError::Roundtrip
        ) | SavedSelectQueryReplacementError::Native(InspectError::Unsupported)
            | SavedSelectQueryReplacementError::Metadata(SavedReadError::Unsupported)
            | SavedSelectQueryReplacementError::Intent(
                SelectQueryReplacementIntentError::UnsupportedSource
                    | SelectQueryReplacementIntentError::Native(
                        QueryReplacementError::Source
                            | QueryReplacementError::Definition
                            | QueryReplacementError::Inspect(InspectError::Unsupported)
                    )
            )
    )
}

#[cfg(feature = "ace16-create")]
fn unsupported_definition(error: &SavedQueryDefinitionReplacementError) -> bool {
    matches!(
        error,
        SavedQueryDefinitionReplacementError::Unsupported
            | SavedQueryDefinitionReplacementError::Roundtrip
            | SavedQueryDefinitionReplacementError::Native(InspectError::Unsupported)
            | SavedQueryDefinitionReplacementError::Metadata(SavedReadError::Unsupported)
            | SavedQueryDefinitionReplacementError::Construction(
                QueryDefinitionReplacementError::Source
                    | QueryDefinitionReplacementError::Definition
                    | QueryDefinitionReplacementError::Inspect(InspectError::Unsupported)
            )
            | SavedQueryDefinitionReplacementError::Intent(
                QueryDefinitionReplacementIntentError::UnsupportedSource
            )
    )
}
