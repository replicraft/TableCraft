//! Positive family choice is separate from retrieval and never retries decoding.
use super::{SavedQueryInspection, reconstruct_saved_query_inspection};
use crate::{NativeSavedReadError, NativeSource, SavedReadError};
use std::{cell::Cell, io::Cursor};
use tablecraft_ace::read_saved_query_definition;
use tablecraft_core::limits::ResourceBudget;
use tablecraft_model::CatalogScope;
use tablecraft_sql::ParseLimits;
use tablecraft_testkit::fixtures::access::saved_queries::{
    Fragment, QUERY_ID, database_with_query_flags,
};

fn budget() -> ResourceBudget {
    ResourceBudget::new(64 * 1024 * 1024, 16_384, 1_000_000)
}

fn bytes(family: u32, kind: i16) -> Vec<u8> {
    let row = |attribute| Fragment {
        object: Some(QUERY_ID),
        attribute: Some(attribute),
        order: Some(&[0, 0, 0, 1]),
        ..Fragment::default()
    };
    database_with_query_flags(
        &[
            Fragment {
                flag: Some(kind),
                ..row(1)
            },
            Fragment {
                flag: Some(0),
                ..row(3)
            },
            Fragment {
                name1: Some("Items"),
                ..row(5)
            },
            Fragment {
                flag: Some(0),
                name2: Some("[Table2].[col1]"),
                expression: Some("[Prompt?]"),
                ..row(6)
            },
            Fragment {
                flag: Some(4),
                name1: Some("Prompt?"),
                ..row(2)
            },
        ],
        family,
    )
}

#[test]
fn explicit_inspection_retains_action_owner_while_retrieval_remains_closed() {
    let bytes = bytes(0x30, 4);
    let cancelled = Cell::new(false);
    let cancel = || cancelled.get();
    let mut source = NativeSource::new(
        Cursor::new(&bytes),
        CatalogScope::new(61500),
        budget(),
        &cancel,
    )
    .unwrap();
    let saved = source
        .inspect_saved_query("Saved", ParseLimits::default())
        .unwrap();
    assert!(matches!(saved, SavedQueryInspection::Update(_)));
    assert_eq!(saved.definition().origin().flags(), 0x30);
    assert_eq!(saved.query().parameters[0].name.as_str(), "Prompt?");
    assert!(matches!(
        source.read_saved_query("Saved", ParseLimits::default()),
        Err(NativeSavedReadError::Reconstruction(
            SavedReadError::Unsupported
        ))
    ));
    cancelled.set(true);
    assert!(
        source
            .inspect_saved_query("Saved", ParseLimits::default())
            .is_err()
    );
}

#[test]
fn actual_catalog_family_refuses_incompatible_type_and_unknown_actions_without_retry() {
    for (family, kind) in [(0, 4), (0x30, 1), (0x20, 4)] {
        let bytes = bytes(family, kind);
        let definition = read_saved_query_definition(
            &mut Cursor::new(&bytes),
            CatalogScope::new(61501),
            "Saved",
            &mut budget(),
            &|| false,
        )
        .unwrap();
        assert!(
            reconstruct_saved_query_inspection(
                definition,
                ParseLimits::default(),
                &mut budget(),
                &|| false
            )
            .is_err()
        );
    }
}
