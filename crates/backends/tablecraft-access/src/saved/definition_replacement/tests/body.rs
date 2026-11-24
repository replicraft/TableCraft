//! Owned SQL models use real four-body candidates and independent complete images.
mod normal;
use super::super::{
    inspect_saved_query_body_replacement_source, inspect_saved_query_definition_replacement_source,
    prepare_saved_query_body_replacement_candidate, prepare_saved_query_definition_replacement,
    prepare_saved_query_definition_replacement_candidate, verify,
};
use super::{Error, budget, date, equal_image, image, parsed};
use crate::SavedReadError;
use tablecraft_ace::{InspectError, NativeQueryBodyReplacementCandidate};
use tablecraft_core::{limits::ResourceBudget, values::LegacyDateTime};
use tablecraft_model::CatalogScope;
use tablecraft_sql::{ParseLimits, ParsedQuery};
use tablecraft_testkit::fixtures::access::saved_queries::creation::{
    self as creation, delete, local_select::Case, replacement::definition as raw, select, update,
};

const PROJECTIONS: &[select::Projection<'_>] = &[select::Projection {
    expression: "[Id]",
    alias: Some("Alias"),
}];
const ASSIGNMENTS: &[update::Assignment<'_>] = &[update::Assignment {
    target: "[Score]",
    expression: "NeverRunMe([Score])",
}];
const TARGETS: &[&str] = &["[Items].*"];

fn body(kind: usize) -> raw::Body<'static> {
    match kind {
        0 => raw::Body::Constant {
            destination: "Target",
            alias: "Answer",
            value: -17,
            captured_at: date(-2.5),
        },
        1 => raw::Body::Select(select::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            flags: 0,
            top: None,
            parameters: &[],
            projections: PROJECTIONS,
            selection: None,
            group_by: &[],
            having: None,
            order_by: &[],
            captured_at: date(-2.5),
        }),
        2 => raw::Body::Update(update::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            assignments: ASSIGNMENTS,
            selection: None,
            captured_at: date(-2.5),
        }),
        3 => raw::Body::Delete(delete::Request {
            destination: "Target",
            table: "Items",
            source_alias: None,
            parameters: &[],
            targets: Some(TARGETS),
            distinct_row: false,
            selection: None,
            captured_at: date(-2.5),
        }),
        _ => unreachable!(),
    }
}

fn sql(kind: usize) -> &'static str {
    match kind {
        0 => "SELECT -17 AS [Answer]",
        1 => "SELECT [Id] AS [Alias] FROM [Items]",
        2 => "UPDATE [Items] SET [Score] = NeverRunMe([Score])",
        3 => "DELETE [Items].* FROM [Items]",
        _ => unreachable!(),
    }
}

fn candidate(
    before: &[u8],
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    updated: LegacyDateTime,
) -> Result<NativeQueryBodyReplacementCandidate, Error> {
    prepare_saved_query_body_replacement_candidate(
        image(before),
        "Target",
        original,
        proposed,
        updated,
        ParseLimits::default(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
}

fn check(
    before: &[u8],
    expected: &[u8],
    native_id: i32,
    original: &ParsedQuery,
    proposed: &ParsedQuery,
    updated: LegacyDateTime,
) -> NativeQueryBodyReplacementCandidate {
    let source = image(before);
    assert_eq!(
        inspect_saved_query_body_replacement_source(
            &source,
            "Target",
            original.query(),
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| false,
        )
        .unwrap(),
        native_id,
    );
    let candidate = candidate(before, original, proposed, updated).unwrap();
    assert_eq!(candidate.native_query_id(), native_id);
    equal_image(candidate.before_bytes(), before);
    equal_image(candidate.candidate_bytes(), expected);
    verify(
        candidate.candidate_bytes(),
        native_id,
        CatalogScope::new(62049),
        "Target",
        proposed,
        ParseLimits::default(),
        &mut budget(),
        &mut budget(),
        &|| false,
    )
    .unwrap();
    candidate
}

#[test]
fn all_sixteen_owned_body_transitions_retain_native_identity_and_complete_images() {
    for case in [Case::Ordinary, Case::Empty, Case::MissingStorage] {
        for previous in 0..4 {
            for proposed in 0..4 {
                let updated = date(45010.5);
                let source = raw::source(case, body(previous), body(proposed), updated);
                let candidate = check(
                    &source.before,
                    &source.expected,
                    source.native_query_id,
                    &parsed(sql(previous)),
                    &parsed(sql(proposed)),
                    updated,
                );
                assert_eq!(candidate.source_native_id(), (proposed != 0).then_some(7));
                assert_eq!(
                    candidate.source_definition_page(),
                    (proposed != 0).then_some(7)
                );
                equal_image(image(&source.before).as_bytes(), &source.before);
            }
        }
    }
}

#[test]
fn genuine_source_free_original_has_no_table_identity_and_cannot_invent_local_sources() {
    let source = creation::source("Target", "Before", 42, date(-2.5));
    let original = parsed("SELECT 42 AS [Before]");
    let proposed = parsed(sql(0));
    let updated = date(45011.5);
    let expected = raw::after(&source.expected, source.native_query_id, body(0), updated);
    let checked = check(
        &source.expected,
        &expected,
        source.native_query_id,
        &original,
        &proposed,
        updated,
    );
    assert_eq!(checked.source_native_id(), None);
    assert_eq!(checked.source_definition_page(), None);
    assert!(checked.projected_native_numbers().is_empty());
    for local in [1, 2, 3] {
        assert!(candidate(&source.expected, &original, &parsed(sql(local)), updated).is_err());
    }
    equal_image(image(&source.expected).as_bytes(), &source.expected);
}

#[test]
fn legacy_access_observer_candidate_and_normal_plan_keep_their_closed_language() {
    let source = raw::source(Case::Ordinary, body(1), body(1), date(45012.5));
    let original = parsed(sql(1));
    for kind in [0, 3] {
        let proposed = parsed(sql(kind));
        assert!(matches!(
            prepare_saved_query_definition_replacement_candidate(
                image(&source.before),
                "Target",
                &original,
                &proposed,
                date(45012.5),
                ParseLimits::default(),
                &mut budget(),
                &mut budget(),
                &|| false,
            ),
            Err(Error::Unsupported)
        ));
        assert!(matches!(
            prepare_saved_query_definition_replacement(
                image(&source.before),
                "Target",
                &original,
                &proposed,
                date(45012.5),
                ParseLimits::default(),
                &mut budget(),
                &mut budget(),
                &|| false,
            ),
            Err(Error::Unsupported)
        ));
        let source = raw::source(Case::Ordinary, body(kind), body(1), date(45012.5));
        assert!(matches!(
            inspect_saved_query_definition_replacement_source(
                &image(&source.before),
                "Target",
                parsed(sql(kind)).query(),
                ParseLimits::default(),
                &mut budget(),
                &mut budget(),
                &|| false,
            ),
            Err(Error::Unsupported)
        ));
    }
    equal_image(image(&source.before).as_bytes(), &source.before);
}

#[test]
fn changed_original_and_readback_identity_model_or_cancellation_never_publish() {
    let updated = date(45013.5);
    let source = raw::source(Case::Ordinary, body(1), body(3), updated);
    let original = parsed(sql(1));
    let proposed = parsed(sql(3));
    assert!(matches!(
        candidate(
            &source.before,
            &parsed("SELECT 99 AS [Changed]"),
            &proposed,
            updated
        ),
        Err(Error::OriginalChanged)
    ));
    for (native_id, expected) in [
        (source.native_query_id + 1, &proposed),
        (source.native_query_id, &original),
    ] {
        assert!(matches!(
            verify(
                &source.expected,
                native_id,
                CatalogScope::new(62049),
                "Target",
                expected,
                ParseLimits::default(),
                &mut budget(),
                &mut budget(),
                &|| false,
            ),
            Err(Error::Roundtrip)
        ));
    }
    assert!(matches!(
        verify(
            &source.expected,
            source.native_query_id,
            CatalogScope::new(62049),
            "Target",
            &proposed,
            ParseLimits::default(),
            &mut budget(),
            &mut budget(),
            &|| true,
        ),
        Err(Error::Native(InspectError::Cancelled))
    ));
    equal_image(image(&source.before).as_bytes(), &source.before);
}

#[test]
fn unsupported_constants_local_sources_and_independent_pools_refuse_without_effects() {
    let source = raw::source(Case::Ordinary, body(1), body(3), date(45014.5));
    let original = parsed(sql(1));
    for sql in [
        "SELECT 1 + 2 AS [Answer]",
        "SELECT 2147483648 AS [Answer]",
        "SELECT 1",
        "SELECT 1 AS [One], 2 AS [Two]",
        "PARAMETERS P LONG; SELECT P AS [Answer]",
        "DELETE [i].* FROM [Items] AS [i] INNER JOIN [Other] AS [o] ON [i].[Id] = [o].[Id]",
    ] {
        assert!(matches!(
            candidate(&source.before, &original, &parsed(sql), date(45014.5)),
            Err(Error::Unsupported)
        ));
    }
    let proposed = parsed(sql(3));
    for (native_empty, syntax_empty, cancelled) in [
        (true, false, false),
        (false, true, false),
        (false, false, true),
    ] {
        let mut native = if native_empty {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let mut syntax = if syntax_empty {
            ResourceBudget::new(0, 0, 0)
        } else {
            budget()
        };
        let result = prepare_saved_query_body_replacement_candidate(
            image(&source.before),
            "Target",
            &original,
            &proposed,
            date(45014.5),
            ParseLimits::default(),
            &mut native,
            &mut syntax,
            &|| cancelled,
        );
        if syntax_empty {
            assert!(matches!(
                result,
                Err(Error::Metadata(SavedReadError::Limit(_)))
            ));
        } else {
            assert!(matches!(result, Err(Error::Native(_))));
        }
    }
    equal_image(image(&source.before).as_bytes(), &source.before);
}

#[test]
fn unrepresentable_native_delete_field_list_cannot_be_replaced_using_a_wildcard_original() {
    let targets = ["[Items].[Id]"];
    let raw::Body::Delete(request) = body(3) else {
        unreachable!()
    };
    let source = delete::source(
        Case::Ordinary,
        delete::Request {
            targets: Some(&targets),
            ..request
        },
    );
    assert!(matches!(
        candidate(
            &source.expected,
            &parsed(sql(3)),
            &parsed(sql(0)),
            date(45015.5),
        ),
        Err(Error::Metadata(SavedReadError::Unsupported))
    ));
    equal_image(image(&source.expected).as_bytes(), &source.expected);
}
